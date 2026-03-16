use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use crate::toast::use_toast;
use crate::util;
use leptos::prelude::*;
use leptos_icons::Icon;
use std::io::Cursor;
use std::sync::Arc;

// ── Metadata ───────────────────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "image-converter",
	name: "Image Converter",
	description: "Convert images between PNG, JPEG, WebP, BMP, ICO, and GIF",
	icon: icondata::OcImageSm,
	category: Category::Media,
	keywords: &[
		"image", "convert", "png", "jpg", "jpeg", "webp", "bmp", "ico", "gif", "format", "export",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────────────────

const FORMATS: &[(&str, &str, &str)] = &[
	("png", "PNG", "image/png"),
	("jpg", "JPEG", "image/jpeg"),
	("webp", "WebP", "image/webp"),
	("bmp", "BMP", "image/bmp"),
	("ico", "ICO", "image/x-icon"),
	("gif", "GIF", "image/gif"),
];

fn to_image_format(key: &str) -> image::ImageFormat {
	match key {
		"jpg" | "jpeg" => image::ImageFormat::Jpeg,
		"webp" => image::ImageFormat::WebP,
		"bmp" => image::ImageFormat::Bmp,
		"ico" => image::ImageFormat::Ico,
		"gif" => image::ImageFormat::Gif,
		_ => image::ImageFormat::Png,
	}
}

fn mime_for(key: &str) -> &'static str {
	FORMATS
		.iter()
		.find(|(k, _, _)| *k == key)
		.map(|(_, _, m)| *m)
		.unwrap_or("image/png")
}

pub fn convert_image(input: &[u8], target: &str) -> Result<Vec<u8>, String> {
	let img = image::load_from_memory(input).map_err(|e| format!("Failed to decode image: {e}"))?;

	let format = to_image_format(target);
	let mut buf = Cursor::new(Vec::new());

	match format {
		image::ImageFormat::Ico => {
			// ICO needs ≤256px
			let resized = if img.width() > 256 || img.height() > 256 {
				img.resize(256, 256, image::imageops::FilterType::Lanczos3)
			} else {
				img.clone()
			};
			resized
				.write_to(&mut buf, format)
				.map_err(|e| format!("ICO encode failed: {e}"))?;
		}
		_ => {
			img.write_to(&mut buf, format)
				.map_err(|e| format!("Encode failed: {e}"))?;
		}
	}

	Ok(buf.into_inner())
}

fn detect_input_format(bytes: &[u8]) -> &'static str {
	match image::guess_format(bytes) {
		Ok(image::ImageFormat::Jpeg) => "jpg",
		Ok(image::ImageFormat::Png) => "png",
		Ok(image::ImageFormat::WebP) => "webp",
		Ok(image::ImageFormat::Bmp) => "bmp",
		Ok(image::ImageFormat::Gif) => "gif",
		Ok(image::ImageFormat::Ico) => "ico",
		_ => "unknown",
	}
}

// ── Component ──────────────────────────────────────────────────────

#[component]
pub fn ImageConverter() -> impl IntoView {
	let (file_data, set_file_data) = signal(Option::<(String, Arc<Vec<u8>>)>::None);
	let (target_fmt, set_target_fmt) = use_tool_state("img_cvt_fmt", "png".to_string());
	let (output, set_output) = signal(Option::<(Vec<u8>, String)>::None);
	let (error_msg, set_error_msg) = signal(String::new());
	let (is_converting, set_is_converting) = signal(false);

	let input_preview = Signal::derive(move || {
		file_data
			.get()
			.and_then(|(n, b)| util::blob_url(&b, util::guess_mime(&n)).ok())
	});
	let output_preview = Signal::derive(move || {
		output
			.get()
			.and_then(|(b, fmt)| util::blob_url(&b, mime_for(&fmt)).ok())
	});

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_error_msg.set(String::new());
		set_output.set(None);
		set_file_data.set(Some((name, Arc::new(bytes))));
	});

	let do_convert = move |_| {
		let toast = use_toast();
		let Some((_, bytes)) = file_data.get() else {
			return;
		};
		set_is_converting.set(true);
		set_error_msg.set(String::new());
		set_output.set(None);

		let fmt = target_fmt.get();
		match convert_image(&bytes, &fmt) {
			Ok(out) => {
				let size = util::format_bytes(out.len());
				set_output.set(Some((out, fmt.clone())));
				toast.success(format!("Converted to {} ({})", fmt.to_uppercase(), size));
			}
			Err(e) => {
				toast.error(format!("Conversion failed: {e}"));
				set_error_msg.set(e);
			}
		}
		set_is_converting.set(false);
	};

	let do_download = move |_| {
		let toast = use_toast();
		let Some((ref out_bytes, ref fmt)) = output.get() else {
			return;
		};
		let Some((ref name, _)) = file_data.get() else {
			return;
		};

		let base = name.rsplit_once('.').map(|(n, _)| n).unwrap_or(name);
		let filename = format!("{base}.{fmt}");
		util::trigger_download(out_bytes, &filename, mime_for(fmt));
		toast.info(format!("Downloading {filename}"));
	};

	let seg_options: Vec<(&str, &str)> = FORMATS.iter().map(|(k, l, _)| (*k, *l)).collect();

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

						// File info
						{move || file_data.get().map(|(name, bytes)| {
							let dims = util::image_dimensions(&bytes);
							let dim_str = dims.map(|(w, h)| format!("{w}×{h}")).unwrap_or_default();
							let detected = detect_input_format(&bytes).to_uppercase();
							view! {
								<div class="flex items-center gap-3 px-3 py-2 rounded"
									 style="background: var(--page-bg-subtle); border: 1px solid var(--border-default);">
									<Icon icon=icondata::OcFileSm />
									<div class="flex-1 min-w-0">
										<p class="text-sm font-medium truncate" style="color: var(--fg-default);">{name}</p>
										<p class="text-xs" style="color: var(--fg-muted);">
											{util::format_bytes(bytes.len())}
											" · " {dim_str}
											" · " {detected}
										</p>
									</div>
								</div>
							}
						})}

						<ImagePreview src=input_preview label="Original"/>

						<div class="flex flex-col gap-1.5">
							<label class="text-sm font-medium" style="color: var(--fg-muted);">"Convert to"</label>
							<SegmentedControl
								options=seg_options
								value=target_fmt
								set_value=set_target_fmt
							/>
						</div>

						<button
							class="btn-base btn-primary w-full justify-center"
							disabled=move || file_data.get().is_none() || is_converting.get()
							on:click=do_convert
						>
							{move || if is_converting.get() { "Converting…" } else { "Convert" }}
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
									"Converted image will appear here"
								</div>
							}
						>
							<ImagePreview src=output_preview label="Converted"/>

							// Size comparison
							{move || {
								let in_size = file_data.get().map(|(_, b)| b.len()).unwrap_or(0);
								let out_size = output.get().map(|(b, _)| b.len()).unwrap_or(0);
								if in_size == 0 || out_size == 0 { return None; }
								let pct = ((out_size as f64 / in_size as f64 - 1.0) * 100.0).round() as i32;
								let (color, prefix) = if pct <= 0 {
									("var(--success-fg)", "")
								} else {
									("var(--danger-fg)", "+")
								};
								Some(view! {
									<div class="flex items-center justify-between text-xs px-3 py-2 rounded"
										style="background: var(--page-bg-subtle); border: 1px solid var(--border-default);">
										<span style="color: var(--fg-muted);">
											{util::format_bytes(in_size)} " → " {util::format_bytes(out_size)}
										</span>
										<span style=format!("color: {color}; font-weight: 600;")>
											{format!("{prefix}{pct}%")}
										</span>
									</div>
								})
							}}

							<div class="flex gap-2">
								<button
									class="btn-base btn-primary flex-1 justify-center"
									on:click=do_download
								>
									<Icon icon=icondata::LuDownload width="16" height="16"/>
									"Download"
								</button>
							</div>
						</Show>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
