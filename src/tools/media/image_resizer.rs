use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use crate::util;
use leptos::prelude::*;
use leptos_icons::Icon;
use std::io::Cursor;
use std::sync::Arc;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "image-resizer",
	name: "Image Resizer",
	description: "Resize and scale images with multiple resampling methods",
	icon: icondata::LuScaling,
	category: Category::Media,
	keywords: &[
		"image",
		"resize",
		"scale",
		"dimensions",
		"width",
		"height",
		"resample",
		"downscale",
		"upscale",
		"crop",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────────────────

pub fn resize_image(
	input: &[u8],
	width: u32,
	height: u32,
	mode: &str,
	filter: &str,
) -> Result<Vec<u8>, String> {
	let img = image::load_from_memory(input).map_err(|e| format!("Failed to decode image: {e}"))?;

	let f = match filter {
		"nearest" => image::imageops::FilterType::Nearest,
		"triangle" => image::imageops::FilterType::Triangle,
		"catmullrom" => image::imageops::FilterType::CatmullRom,
		"gaussian" => image::imageops::FilterType::Gaussian,
		_ => image::imageops::FilterType::Lanczos3,
	};

	let resized = match mode {
		"exact" => img.resize_exact(width, height, f),
		"fill" => img.resize_to_fill(width, height, f),
		_ => img.resize(width, height, f),
	};

	let mut buf = Cursor::new(Vec::new());
	resized
		.write_to(&mut buf, image::ImageFormat::Png)
		.map_err(|e| format!("Failed to encode: {e}"))?;

	Ok(buf.into_inner())
}

// ── Presets ────────────────────────────────────────────────────────

const PRESETS: &[(&str, u32, u32)] = &[
	("HD", 1280, 720),
	("FHD", 1920, 1080),
	("2K", 2560, 1440),
	("4K", 3840, 2160),
	("1:1", 1024, 1024),
	("Favicon", 32, 32),
	("Icon", 512, 512),
];

// ── Component ──────────────────────────────────────────────────────

#[component]
pub fn ImageResizer() -> impl IntoView {
	let (file_data, set_file_data) = signal(Option::<(String, Arc<Vec<u8>>)>::None);
	let (lock_ratio, set_lock_ratio) = signal(true);
	let (width, set_width) = signal(0u32);
	let (height, set_height) = signal(0u32);
	let (orig_w, set_orig_w) = signal(0u32);
	let (orig_h, set_orig_h) = signal(0u32);
	let (mode, set_mode) = use_tool_state("img_rsz_mode", "fit".to_string());
	let (filter, set_filter) = use_tool_state("img_rsz_filter", "lanczos3".to_string());
	let (output, set_output) = signal(Option::<Vec<u8>>::None);
	let (error_msg, set_error_msg) = signal(String::new());

	let input_preview = Signal::derive(move || {
		file_data
			.get()
			.and_then(|(n, b)| util::blob_url(&b, util::guess_mime(&n)).ok())
	});
	let output_preview = Signal::derive(move || {
		output
			.get()
			.and_then(|b| util::blob_url(&b, "image/png").ok())
	});

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_error_msg.set(String::new());
		set_output.set(None);
		if let Some((w, h)) = util::image_dimensions(&bytes) {
			set_orig_w.set(w);
			set_orig_h.set(h);
			set_width.set(w);
			set_height.set(h);
		}
		set_file_data.set(Some((name, Arc::new(bytes))));
	});

	let update_width = move |w: u32| {
		set_width.set(w);
		if lock_ratio.get() && orig_w.get() > 0 {
			let r = orig_h.get() as f64 / orig_w.get() as f64;
			set_height.set((w as f64 * r).round() as u32);
		}
	};

	let update_height = move |h: u32| {
		set_height.set(h);
		if lock_ratio.get() && orig_h.get() > 0 {
			let r = orig_w.get() as f64 / orig_h.get() as f64;
			set_width.set((h as f64 * r).round() as u32);
		}
	};

	let on_w = move |ev: leptos::ev::Event| {
		if let Ok(v) = event_target_value(&ev).parse::<u32>() {
			update_width(v);
		}
	};

	let on_h = move |ev: leptos::ev::Event| {
		if let Ok(v) = event_target_value(&ev).parse::<u32>() {
			update_height(v);
		}
	};

	let do_resize = move |_| {
		let Some((_, bytes)) = file_data.get() else {
			return;
		};
		set_error_msg.set(String::new());
		set_output.set(None);

		let (w, h) = (width.get(), height.get());
		if w == 0 || h == 0 {
			set_error_msg.set("Width and height must be greater than 0".into());
			return;
		}

		match resize_image(&bytes, w, h, &mode.get(), &filter.get()) {
			Ok(out) => set_output.set(Some(out)),
			Err(e) => set_error_msg.set(e),
		}
	};

	let do_download = move |_| {
		let Some(ref bytes) = output.get() else {
			return;
		};
		let Some((ref name, _)) = file_data.get() else {
			return;
		};
		let base = name.rsplit_once('.').map(|(n, _)| n).unwrap_or(name);
		let filename = format!("{base}_{}x{}.png", width.get(), height.get());
		util::trigger_download(bytes, &filename, "image/png");
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4 lg:grid lg:grid-cols-2 lg:gap-4">
				<div class="panel">
					<div class="panel-header"><span>"Input"</span></div>
					<div class="p-3 flex flex-col gap-3">
						<FileDropZone
							on_file=on_file
							accept="image/*".to_string()
							label="Drop an image or click to upload".to_string()
						/>

						<Show when=move || file_data.get().is_some()>
							<div class="text-xs" style="color: var(--fg-muted);">
								"Original: " {move || format!("{}×{}", orig_w.get(), orig_h.get())}
								" · " {move || file_data.get().map(|(_, b)| util::format_bytes(b.len())).unwrap_or_default()}
							</div>

							<ImagePreview src=input_preview label="Original"/>

							// Dimensions
							<div class="flex items-end gap-2">
								<div class="flex-1">
									<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">"Width"</label>
									<input
										type="number"
										class="input-primer"
										min="1"
										prop:value=move || width.get().to_string()
										on:input=on_w
									/>
								</div>
								<button
									class="btn-base btn-invisible mb-0.5"
									title=move || if lock_ratio.get() { "Unlock aspect ratio" } else { "Lock aspect ratio" }
									on:click=move |_| set_lock_ratio.set(!lock_ratio.get())
									style=move || if lock_ratio.get() {
										"color: var(--accent-fg);"
									} else {
										"color: var(--fg-muted);"
									}
								>
									{move || if lock_ratio.get() {
										view! { <Icon icon=icondata::LuLink width="16" height="16"/> }.into_any()
									} else {
										view! { <Icon icon=icondata::LuUnlink width="16" height="16"/> }.into_any()
									}}
								</button>
								<div class="flex-1">
									<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">"Height"</label>
									<input
										type="number"
										class="input-primer"
										min="1"
										prop:value=move || height.get().to_string()
										on:input=on_h
									/>
								</div>
							</div>

							// Presets
							<div class="flex flex-wrap gap-1.5">
								{PRESETS.iter().map(|&(label, w, h)| view! {
									<button
										class="btn-base btn-default btn-sm"
										on:click=move |_| {
											update_width(w);
											// Override height directly for presets (don't lock)
											set_height.set(h);
										}
									>
										{label}
									</button>
								}).collect::<Vec<_>>()}
							</div>

							// Mode
							<div class="flex flex-col gap-1.5">
								<label class="text-sm font-medium" style="color: var(--fg-muted);">"Mode"</label>
								<SegmentedControl
									options=vec![("fit", "Fit"), ("fill", "Fill"), ("exact", "Stretch")]
									value=mode
									set_value=set_mode
								/>
								<p class="text-xs" style="color: var(--fg-muted);">
									{move || match mode.get().as_str() {
										"fit" => "Scales within bounds, preserving aspect ratio",
										"fill" => "Fills bounds, cropping excess",
										"exact" => "Stretches to exact size (may distort)",
										_ => "",
									}}
								</p>
							</div>

							// Filter
							<div class="flex flex-col gap-1.5">
								<label class="text-sm font-medium" style="color: var(--fg-muted);">"Resampling"</label>
								<SegmentedControl
									options=vec![
										("nearest", "Nearest"),
										("triangle", "Bilinear"),
										("catmullrom", "Bicubic"),
										("lanczos3", "Lanczos3"),
									]
									value=filter
									set_value=set_filter
								/>
							</div>

							<button
								class="btn-base btn-primary w-full justify-center"
								disabled=move || width.get() == 0 || height.get() == 0
								on:click=do_resize
							>
								"Resize"
							</button>

							{move || {
								let err = error_msg.get();
								if err.is_empty() { None } else {
									Some(view! {
										<div class="flex items-center gap-1 text-sm" style="color: var(--fg-danger);">
											<Icon icon=icondata::OcAlertSm width="16" height="16"/>
											{err}
										</div>
									})
								}
							}}
						</Show>
					</div>
				</div>

				<div class="panel">
					<div class="panel-header"><span>"Output"</span></div>
					<div class="p-3 flex flex-col gap-3">
						<Show
							when=move || output.get().is_some()
							fallback=|| view! {
								<div class="flex items-center justify-center text-sm"
									 style="height: 16rem; color: var(--fg-muted);">
									"Resized image will appear here"
								</div>
							}
						>
							<ImagePreview src=output_preview label="Resized"/>

							{move || output.get().map(|bytes| {
								let dims = util::image_dimensions(&bytes);
								let dim_str = dims.map(|(w, h)| format!("{w}×{h}")).unwrap_or_default();
								view! {
									<div class="flex items-center justify-between text-xs px-3 py-2 rounded"
										 style="background: var(--page-bg-subtle); border: 1px solid var(--border-default);">
										<span style="color: var(--fg-muted);">
											{dim_str} " · " {util::format_bytes(bytes.len())}
										</span>
									</div>
								}
							})}

							<button
								class="btn-base btn-primary w-full justify-center"
								on:click=do_download
							>
								<Icon icon=icondata::LuDownload width="16" height="16"/>
								"Download PNG"
							</button>
						</Show>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
