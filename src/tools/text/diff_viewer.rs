use leptos::prelude::*;
use leptos_icons::Icon;
use similar::{ChangeTag, TextDiff};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use crate::toast::use_toast;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "diff",
	name: "Diff Viewer",
	description: "Compare two texts or images and see the differences",
	icon: icondata::OcDiffSm,
	category: Category::Text,
	keywords: &[
		"diff",
		"compare",
		"difference",
		"text",
		"merge",
		"image",
		"before",
		"after",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

const FILE_ACCEPT: &str = ".txt,.json,.yaml,.yml,.toml,.xml,.csv,.md,.rs,.py,.js,.ts,.go,.html,.css,.cfg,.conf,.ini,.env,.sh,.bat,.log,.diff,.patch,.sql,.rb,.java,.c,.cpp,.h,.hpp,.swift,.kt";

struct DiffLine {
	tag: ChangeTag,
	text: String,
}

fn compute_diff(old: &str, new: &str) -> Vec<DiffLine> {
	let diff = TextDiff::from_lines(old, new);
	diff.iter_all_changes()
		.map(|change| DiffLine {
			tag: change.tag(),
			text: change.value().to_string(),
		})
		.collect()
}

fn diff_stats(lines: &[DiffLine]) -> (usize, usize, usize) {
	let (mut added, mut removed, mut unchanged) = (0, 0, 0);
	for line in lines {
		match line.tag {
			ChangeTag::Insert => added += 1,
			ChangeTag::Delete => removed += 1,
			ChangeTag::Equal => unchanged += 1,
		}
	}
	(added, removed, unchanged)
}

fn blob_url(bytes: &[u8], mime: &str) -> Result<String, String> {
	let arr = js_sys::Uint8Array::new_with_length(bytes.len() as u32);
	arr.copy_from(bytes);

	let parts = js_sys::Array::new();
	parts.push(&arr.buffer());

	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type(mime);

	let blob = web_sys::Blob::new_with_buffer_source_sequence_and_options(&parts, &opts)
		.map_err(|e| format!("{e:?}"))?;

	web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| format!("{e:?}"))
}

fn guess_mime(name: &str) -> &'static str {
	match name
		.rsplit('.')
		.next_back()
		.map(|e| e.to_lowercase())
		.as_deref()
	{
		Some("png") => "image/png",
		Some("jpg" | "jpeg") => "image/jpeg",
		Some("webp") => "image/webp",
		Some("bmp") => "image/bmp",
		Some("gif") => "image/gif",
		Some("svg") => "image/svg+xml",
		_ => "image/png",
	}
}

/// Read a File as UTF-8 text into a WriteSignal via FileReader.
fn read_text_file(file: &web_sys::File, setter: WriteSignal<String>, toast: crate::toast::Toaster) {
	let Ok(reader) = web_sys::FileReader::new() else {
		return;
	};
	let rc = reader.clone();

	let cb = Closure::wrap(Box::new(move |_: web_sys::Event| {
		if let Ok(result) = rc.result() {
			if let Some(text) = result.as_string() {
				setter.set(text);
				toast.success("File loaded");
			} else {
				toast.error("Could not read file as text");
			}
		}
	}) as Box<dyn FnMut(_)>);

	reader.set_onload(Some(cb.as_ref().unchecked_ref()));
	let _ = reader.read_as_text(file);
	cb.forget();
}

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn DiffViewer() -> impl IntoView {
	let toast = use_toast();
	let (mode, set_mode) = use_tool_state("diff_mode", "text".to_string());

	// ── Text mode state ──
	let (old_text, set_old_text) = signal(String::new());
	let (new_text, set_new_text) = signal(String::new());
	let old_file_ref = NodeRef::<leptos::html::Input>::new();
	let new_file_ref = NodeRef::<leptos::html::Input>::new();

	// ── Image mode state ──
	let (before_url, set_before_url) = signal(Option::<String>::None);
	let (after_url, set_after_url) = signal(Option::<String>::None);

	// ── Derived diff ──
	let diff_lines = move || {
		let old = old_text.get();
		let new = new_text.get();
		if old.is_empty() && new.is_empty() {
			return Vec::new();
		}
		compute_diff(&old, &new)
	};

	let stats = move || diff_stats(&diff_lines());

	// ── File handlers ──
	let on_old_file = move |_: web_sys::Event| {
		let Some(el) = old_file_ref.get() else { return };
		if let Some(file) = el.files().and_then(|f| f.get(0)) {
			read_text_file(&file, set_old_text, toast);
		}
		el.set_value("");
	};

	let on_new_file = move |_: web_sys::Event| {
		let Some(el) = new_file_ref.get() else { return };
		if let Some(file) = el.files().and_then(|f| f.get(0)) {
			read_text_file(&file, set_new_text, toast);
		}
		el.set_value("");
	};

	let on_before_image = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		let mime = guess_mime(&name);
		if let Ok(url) = blob_url(&bytes, mime) {
			set_before_url.set(Some(url));
			toast.success("Loaded before image");
		}
	});

	let on_after_image = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		let mime = guess_mime(&name);
		if let Ok(url) = blob_url(&bytes, mime) {
			set_after_url.set(Some(url));
			toast.success("Loaded after image");
		}
	});

	view! {
		<ToolLayout meta=&META>
			<div class="mb-4">
				<SegmentedControl
					options=vec![("text", "Text"), ("image", "Image")]
					value=mode
					set_value=set_mode
				/>
			</div>

			{move || {
				if mode.get() == "image" {
					view! {
						<ImageMode
							before_url after_url
							on_before_image on_after_image
						/>
					}.into_any()
				} else {
					view! { <div>
						// Hidden file inputs
						<input
							type="file"
							node_ref=old_file_ref
							accept=FILE_ACCEPT
							style="display: none;"
							on:change=on_old_file.clone()
						/>
						<input
							type="file"
							node_ref=new_file_ref
							accept=FILE_ACCEPT
							style="display: none;"
							on:change=on_new_file.clone()
						/>

						// ── Input panels ──
						<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
							<TextPanel
								label="Original"
								placeholder="Paste the original text..."
								value=old_text
								set_value=set_old_text
								file_ref=old_file_ref
							/>
							<TextPanel
								label="Modified"
								placeholder="Paste the modified text..."
								value=new_text
								set_value=set_new_text
								file_ref=new_file_ref
							/>
						</div>

						// ── Stats bar ──
						{move || {
							let (added, removed, unchanged) = stats();
							let total = added + removed + unchanged;
							(total > 0).then(|| view! {
								<div class="flex items-center gap-4 mb-4 text-sm">
									<span style="color: var(--diff-add-fg);">
										"+" {added.to_string()} " added"
									</span>
									<span style="color: var(--diff-del-fg);">
										"-" {removed.to_string()} " removed"
									</span>
									<span style="color: var(--fg-muted);">
										{unchanged.to_string()} " unchanged"
									</span>
								</div>
							})
						}}

						// ── Diff output ──
						<div class="panel">
							<div class="panel-header">
								<span>"Diff"</span>
							</div>
							<div
								class="font-mono text-[13px] leading-relaxed overflow-auto"
								style="flex: 1; min-height: 0; background: var(--page-bg);"
							>
								{move || {
									let lines = diff_lines();
									if lines.is_empty() {
										return view! {
											<div class="p-3" style="color: var(--fg-muted);">
												"Enter text in both panels to see the diff."
											</div>
										}.into_any();
									}

									let mut ln_old: usize = 0;
									let mut ln_new: usize = 0;

									let rendered = lines.into_iter().map(|line| {
										let (prefix, color, bg, col_old, col_new) = match line.tag {
											ChangeTag::Equal => {
												ln_old += 1;
												ln_new += 1;
												(" ", "var(--fg-default)", "transparent",
													ln_old.to_string(), ln_new.to_string())
											}
											ChangeTag::Insert => {
												ln_new += 1;
												("+", "var(--diff-add-fg)", "var(--diff-add-bg)",
													String::new(), ln_new.to_string())
											}
											ChangeTag::Delete => {
												ln_old += 1;
												("-", "var(--diff-del-fg)", "var(--diff-del-bg)",
													ln_old.to_string(), String::new())
											}
										};

										let text = line.text.strip_suffix('\n')
											.unwrap_or(&line.text)
											.to_string();

										view! {
											<div class="flex" style=format!("background: {};", bg)>
												<span
													class="select-none text-right shrink-0 px-2"
													style="width: 40px; color: var(--fg-muted); opacity: 0.5;"
												>{col_old}</span>
												<span
													class="select-none text-right shrink-0 px-2"
													style="width: 40px; color: var(--fg-muted); opacity: 0.5;"
												>{col_new}</span>
												<span
													class="select-none shrink-0 px-1"
													style=format!("width: 20px; color: {};", color)
												>{prefix}</span>
												<span
													class="flex-1 px-1 whitespace-pre-wrap break-all"
													style=format!("color: {};", color)
												>{if text.is_empty() { "\u{00a0}".to_string() } else { text }}</span>
											</div>
										}
									}).collect::<Vec<_>>();

									view! { <div>{rendered}</div> }.into_any()
								}}
							</div>
						</div>
					</div> }.into_any()
				}
			}}
		</ToolLayout>
	}
}

// ── Sub-components ─────────────────────────────────────

/// A panel with a header (label + upload button) and a textarea.
#[component]
fn TextPanel(
	label: &'static str,
	placeholder: &'static str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
	file_ref: NodeRef<leptos::html::Input>,
) -> impl IntoView {
	view! {
		<div class="panel">
			<div class="panel-header">
				<span>{label}</span>
				<button
					class="btn-base btn-sm btn-invisible"
					title="Upload text file"
					on:click=move |_| {
						if let Some(el) = file_ref.get() {
							el.click();
						}
					}
				>
					<span style="color: var(--fg-muted);">
						<Icon icon=icondata::OcUploadSm />
					</span>
				</button>
			</div>
			<textarea
				class="w-full font-mono text-[13px] p-3 resize-none outline-none"
				style="min-height: 200px; background: var(--page-bg); color: var(--fg-default); border: none;"
				placeholder=placeholder
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

#[component]
fn ImageMode(
	before_url: ReadSignal<Option<String>>,
	after_url: ReadSignal<Option<String>>,
	on_before_image: Callback<(String, Vec<u8>)>,
	on_after_image: Callback<(String, Vec<u8>)>,
) -> impl IntoView {
	view! {
		<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
			<div class="panel">
				<div class="panel-header"><span>"Before"</span></div>
				<div class="p-3 flex flex-col gap-3">
					<FileDropZone
						on_file=on_before_image
						accept="image/*".to_string()
						label="Drop the before image".to_string()
					/>
					<ImagePreview
						src=Signal::derive(move || before_url.get())
						label="Before"
					/>
				</div>
			</div>
			<div class="panel">
				<div class="panel-header"><span>"After"</span></div>
				<div class="p-3 flex flex-col gap-3">
					<FileDropZone
						on_file=on_after_image
						accept="image/*".to_string()
						label="Drop the after image".to_string()
					/>
					<ImagePreview
						src=Signal::derive(move || after_url.get())
						label="After"
					/>
				</div>
			</div>
		</div>

		{move || {
			let b = before_url.get();
			let a = after_url.get();
			if let (Some(_), Some(_)) = (&b, &a) {
				Some(view! {
					<ImageCompare
						before=Signal::derive(move || before_url.get().unwrap_or_default())
						after=Signal::derive(move || after_url.get().unwrap_or_default())
						before_label="Before"
						after_label="After"
					/>
				})
			} else {
				None
			}
		}}
	}
}
