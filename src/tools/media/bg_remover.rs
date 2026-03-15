use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;
use leptos_icons::Icon;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "bg-remover",
	name: "Background Remover",
	description: "Remove backgrounds from photos using AI — runs entirely in your browser",
	icon: icondata::LuScissors,
	category: Category::Media,
	keywords: &[
		"background",
		"remover",
		"portrait",
		"transparent",
		"cutout",
		"alpha",
		"mask",
		"ai",
		"remove",
	],
};

// ── JS bridge ──────────────────────────────────────────────────────

#[wasm_bindgen(inline_js = r#"
export function detect_device() {
    try { if (navigator.gpu) return "WebGPU"; } catch(e) {}
    return "CPU";
}

export async function bg_remove(blob, model, progressCb) {
    for (let i = 0; i < 100 && !window.__bgRemoval; i++) {
        await new Promise(r => setTimeout(r, 100));
    }
    if (!window.__bgRemoval) {
        throw new Error("Background removal library failed to load. Check your connection and refresh.");
    }
    return await window.__bgRemoval(blob, model, progressCb);
}
"#)]
extern "C" {
	fn detect_device() -> String;

	#[wasm_bindgen(catch)]
	async fn bg_remove(
		blob: &web_sys::Blob,
		model: &str,
		progress_cb: &js_sys::Function,
	) -> Result<JsValue, JsValue>;
}

// ── Helpers ────────────────────────────────────────────────────────

fn guess_mime(filename: &str) -> String {
	match filename
		.rsplit('.')
		.next()
		.map(|e| e.to_lowercase())
		.as_deref()
	{
		Some("png") => "image/png",
		Some("jpg" | "jpeg") => "image/jpeg",
		Some("webp") => "image/webp",
		Some("bmp") => "image/bmp",
		Some("gif") => "image/gif",
		_ => "image/png",
	}
	.to_string()
}

fn bytes_to_blob(bytes: &[u8], mime: &str) -> Result<web_sys::Blob, String> {
	let arr = js_sys::Uint8Array::new_with_length(bytes.len() as u32);
	arr.copy_from(bytes);

	let parts = js_sys::Array::new();
	parts.push(&arr.buffer());

	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type(mime);

	web_sys::Blob::new_with_buffer_source_sequence_and_options(&parts, &opts)
		.map_err(|e| format!("{e:?}"))
}

fn blob_url(bytes: &[u8], mime: &str) -> Result<String, String> {
	let blob = bytes_to_blob(bytes, mime)?;
	web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| format!("{e:?}"))
}

// ── State ──────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum Status {
	Idle,
	Downloading { progress: f64, label: String },
	Processing,
	Done { elapsed: f64, device: String },
	Error(String),
}

// ── Component ──────────────────────────────────────────────────────

#[component]
pub fn BgRemover() -> impl IntoView {
	let (model, set_model) = use_tool_state("bg-model", "medium".to_string());
	let (status, set_status) = signal(Status::Idle);
	let (input_data, set_input_data) = signal(Option::<(Arc<Vec<u8>>, String)>::None);
	let (input_url, set_input_url) = signal(Option::<String>::None);
	let (output_url, set_output_url) = signal(Option::<String>::None);

	// ── Derived signals ────────────────────────────────────────────

	let is_processing = Signal::derive(move || {
		matches!(
			status.get(),
			Status::Downloading { .. } | Status::Processing
		)
	});
	let can_process = Signal::derive(move || input_data.get().is_some() && !is_processing.get());
	let progress_value = Signal::derive(move || match status.get() {
		Status::Downloading { progress, .. } => progress,
		Status::Processing => -1.0,
		_ => 0.0,
	});
	let progress_label = Signal::derive(move || match status.get() {
		Status::Downloading { label, .. } => label,
		Status::Processing => "Analyzing image…".to_string(),
		_ => String::new(),
	});

	let input_src = Signal::derive(move || input_url.get());
	let output_src = Signal::derive(move || output_url.get());
	let output_href = Signal::derive(move || output_url.get().unwrap_or_default());

	// ── File drop handler ──────────────────────────────────────────

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		let mime = guess_mime(&name);
		if let Ok(url) = blob_url(&bytes, &mime) {
			set_input_url.set(Some(url));
		}
		set_input_data.set(Some((Arc::new(bytes), mime)));
		set_output_url.set(None);
		set_status.set(Status::Idle);
	});

	// ── Remove background handler ──────────────────────────────────

	let on_remove = move |_| {
		let Some((bytes, mime)) = input_data.get() else {
			return;
		};
		let model_str = model.get();

		wasm_bindgen_futures::spawn_local(async move {
			set_status.set(Status::Downloading {
				progress: 0.0,
				label: "Preparing…".to_string(),
			});

			let start = js_sys::Date::now();

			// Progress callback — Closure stays alive via into_js_value
			let ss = set_status;
			let progress_closure = Closure::<dyn Fn(JsValue, JsValue, JsValue)>::new(
				move |key: JsValue, current: JsValue, total: JsValue| {
					let key_str = key.as_string().unwrap_or_default();
					let cur = current.as_f64().unwrap_or(0.0);
					let tot = total.as_f64().unwrap_or(1.0);

					if key_str.starts_with("compute:") {
						ss.set(Status::Processing);
					} else if key_str.starts_with("fetch:") && tot > 0.0 {
						let label = if key_str.contains("model") {
							"Downloading model…"
						} else if key_str.contains("onnx") {
							"Loading AI engine…"
						} else {
							"Downloading…"
						};
						ss.set(Status::Downloading {
							progress: cur / tot,
							label: label.to_string(),
						});
					}
				},
			);
			let progress_fn: js_sys::Function = progress_closure.into_js_value().unchecked_into();

			let blob = match bytes_to_blob(&bytes, &mime) {
				Ok(b) => b,
				Err(e) => {
					set_status.set(Status::Error(e));
					return;
				}
			};

			match bg_remove(&blob, &model_str, &progress_fn).await {
				Ok(val) => match val.as_string() {
					Some(url) => {
						let elapsed = (js_sys::Date::now() - start) / 1000.0;
						let elapsed = (elapsed * 10.0).round() / 10.0;
						set_output_url.set(Some(url));
						set_status.set(Status::Done {
							elapsed,
							device: detect_device(),
						});
					}
					None => {
						set_status.set(Status::Error(
							"Unexpected result from background removal".to_string(),
						));
					}
				},
				Err(e) => {
					let msg = e.as_string().unwrap_or_else(|| format!("{e:?}"));
					set_status.set(Status::Error(msg));
				}
			}
		});
	};

	// ── Status display ─────────────────────────────────────────────

	let status_view = move || match status.get() {
		Status::Idle => view! { <div/> }.into_any(),

		Status::Downloading { .. } | Status::Processing => view! {
			<ProgressBar value=progress_value label=progress_label/>
		}
		.into_any(),

		Status::Done { elapsed, device } => view! {
			<div class="flex items-center gap-2 text-sm flex-wrap">
				<span class="flex items-center gap-1" style="color: var(--fg-success);">
					<Icon icon=icondata::OcCheckSm width="16" height="16"/>
					{format!("Done in {elapsed:.1}s")}
				</span>
				<span
					class="text-xs px-1.5 py-0.5 rounded-full"
					style="background: var(--accent-subtle); color: var(--accent-fg);"
				>
					{device}
				</span>
			</div>
		}
		.into_any(),

		Status::Error(msg) => view! {
			<div class="flex items-center gap-1 text-sm" style="color: var(--fg-danger);">
				<Icon icon=icondata::OcAlertSm width="16" height="16"/>
				{msg}
			</div>
		}
		.into_any(),
	};

	// ── Button content ─────────────────────────────────────────────

	let button_content = move || {
		if is_processing.get() {
			view! {
				<span class="inline-flex items-center gap-2">
					<span class="animate-spin">
						<Icon icon=icondata::LuLoader width="16" height="16"/>
					</span>
					"Processing…"
				</span>
			}
			.into_any()
		} else {
			view! {
				<span class="inline-flex items-center gap-2">
					<Icon icon=icondata::LuSparkles width="16" height="16"/>
					"Remove Background"
				</span>
			}
			.into_any()
		}
	};

	// ── View ───────────────────────────────────────────────────────

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4 lg:grid lg:grid-cols-2 lg:gap-4">
				// ── Input panel ────────────────────────────────────
				<div class="panel">
					<div class="panel-header"><span>"Input"</span></div>
					<div class="p-3 flex flex-col gap-3">
						<FileDropZone
							on_file=on_file
							accept="image/*".to_string()
							label="Drop a photo or click to upload".to_string()
						/>

						<div class="flex flex-col gap-1.5">
							<label class="text-sm font-medium" style="color: var(--fg-muted);">
								"Model"
							</label>
							<SegmentedControl
								options=vec![
									("small", "Fast"),
									("medium", "Balanced"),
									("large", "Quality"),
								]
								value=model
								set_value=set_model
							/>
							<p class="text-xs" style="color: var(--fg-muted);">
								"Larger models produce better edges but take longer to download. Cached after first use."
							</p>
						</div>

						<button
							class="btn-base btn-primary w-full justify-center"
							disabled=move || !can_process.get()
							on:click=on_remove
						>
							{button_content}
						</button>

						{status_view}

						<ImagePreview src=input_src label="Original"/>
					</div>
				</div>

				// ── Output panel ───────────────────────────────────
				<div class="panel">
					<div class="panel-header"><span>"Result"</span></div>
					<div class="p-3 flex flex-col gap-3">
						<Show
							when=move || output_url.get().is_some()
							fallback=|| view! {
								<div
									class="flex items-center justify-center text-sm"
									style="height: 16rem; color: var(--fg-muted);"
								>
									"Result will appear here"
								</div>
							}
						>
							<ImagePreview src=output_src label="Transparent" transparent=true/>
							<DownloadButton
								href=output_href
								filename="background-removed.png"
								label="Download PNG".to_string()
							/>
						</Show>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
