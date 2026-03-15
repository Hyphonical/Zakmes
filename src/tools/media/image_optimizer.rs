use std::io::Cursor;
use std::sync::Arc;

use image::ImageEncoder;
use leptos::prelude::*;
use leptos_icons::Icon;
use wasm_bindgen::JsCast;

use crate::components::*;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "image-optimizer",
	name: "Image Optimizer",
	description: "Compress and optimize images with adjustable quality settings",
	icon: icondata::OcImageSm,
	category: Category::Media,
	keywords: &[
		"image", "compress", "optimize", "jpeg", "png", "webp", "quality", "size", "reduce",
		"photo",
	],
};

// ── Image processing logic ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResolvedFormat {
	Jpeg,
	Png,
	WebP,
}

impl ResolvedFormat {
	pub fn from_key(k: &str) -> Option<Self> {
		match k {
			"jpeg" | "jpg" => Some(Self::Jpeg),
			"png" => Some(Self::Png),
			"webp" => Some(Self::WebP),
			_ => None,
		}
	}

	pub fn mime(&self) -> &'static str {
		match self {
			Self::Jpeg => "image/jpeg",
			Self::Png => "image/png",
			Self::WebP => "image/webp",
		}
	}

	pub fn ext(&self) -> &'static str {
		match self {
			Self::Jpeg => "jpg",
			Self::Png => "png",
			Self::WebP => "webp",
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PngCompLevel {
	Fast,
	Default,
	Best,
}

impl PngCompLevel {
	pub fn from_key(k: &str) -> Self {
		match k {
			"fast" => Self::Fast,
			"default" => Self::Default,
			_ => Self::Best,
		}
	}

	fn to_image(self) -> image::codecs::png::CompressionType {
		match self {
			Self::Fast => image::codecs::png::CompressionType::Fast,
			Self::Default => image::codecs::png::CompressionType::Default,
			Self::Best => image::codecs::png::CompressionType::Best,
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PngFilter {
	NoFilter,
	Sub,
	Up,
	Average,
	Paeth,
}

impl PngFilter {
	pub fn from_key(k: &str) -> Self {
		match k {
			"none" => Self::NoFilter,
			"sub" => Self::Sub,
			"up" => Self::Up,
			"avg" => Self::Average,
			_ => Self::Paeth,
		}
	}

	fn to_image(self) -> image::codecs::png::FilterType {
		match self {
			Self::NoFilter => image::codecs::png::FilterType::NoFilter,
			Self::Sub => image::codecs::png::FilterType::Sub,
			Self::Up => image::codecs::png::FilterType::Up,
			Self::Average => image::codecs::png::FilterType::Avg,
			Self::Paeth => image::codecs::png::FilterType::Paeth,
		}
	}
}

pub fn detect_format(input: &[u8]) -> Result<ResolvedFormat, String> {
	let fmt = image::guess_format(input).map_err(|e| format!("Unknown image format: {e}"))?;
	match fmt {
		image::ImageFormat::Jpeg => Ok(ResolvedFormat::Jpeg),
		image::ImageFormat::Png => Ok(ResolvedFormat::Png),
		image::ImageFormat::WebP => Ok(ResolvedFormat::WebP),
		// Sensible fallback: BMP/ICO input defaults to PNG output
		image::ImageFormat::Bmp | image::ImageFormat::Ico => Ok(ResolvedFormat::Png),
		other => Err(format!("Unsupported format: {other:?}")),
	}
}

pub fn decode(input: &[u8]) -> Result<image::DynamicImage, String> {
	image::load_from_memory(input).map_err(|e| format!("Failed to decode image: {e}"))
}

pub fn encode(
	img: &image::DynamicImage,
	format: ResolvedFormat,
	jpeg_quality: u8,
	png_comp: PngCompLevel,
	png_filter: PngFilter,
) -> Result<Vec<u8>, String> {
	match format {
		ResolvedFormat::Jpeg => encode_jpeg(img, jpeg_quality),
		ResolvedFormat::Png => encode_png(img, png_comp, png_filter),
		ResolvedFormat::WebP => encode_webp(img),
	}
}

fn encode_jpeg(img: &image::DynamicImage, quality: u8) -> Result<Vec<u8>, String> {
	let rgb = img.to_rgb8();
	let (w, h) = rgb.dimensions();
	let mut buf = Vec::new();
	image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality)
		.write_image(rgb.as_raw(), w, h, image::ExtendedColorType::Rgb8)
		.map_err(|e| format!("JPEG encoding failed: {e}"))?;
	Ok(buf)
}

fn encode_png(
	img: &image::DynamicImage,
	comp: PngCompLevel,
	filter: PngFilter,
) -> Result<Vec<u8>, String> {
	// Automatically use RGB if the image has no transparency (saves \~25%)
	let has_alpha = img.to_rgba8().pixels().any(|p| p[3] < 255);
	let mut buf = Vec::new();

	if has_alpha {
		let rgba = img.to_rgba8();
		let (w, h) = rgba.dimensions();
		image::codecs::png::PngEncoder::new_with_quality(
			&mut buf,
			comp.to_image(),
			filter.to_image(),
		)
		.write_image(rgba.as_raw(), w, h, image::ExtendedColorType::Rgba8)
		.map_err(|e| format!("PNG encoding failed: {e}"))?;
	} else {
		let rgb = img.to_rgb8();
		let (w, h) = rgb.dimensions();
		image::codecs::png::PngEncoder::new_with_quality(
			&mut buf,
			comp.to_image(),
			filter.to_image(),
		)
		.write_image(rgb.as_raw(), w, h, image::ExtendedColorType::Rgb8)
		.map_err(|e| format!("PNG encoding failed: {e}"))?;
	}

	Ok(buf)
}

fn encode_webp(img: &image::DynamicImage) -> Result<Vec<u8>, String> {
	let mut cursor = Cursor::new(Vec::new());
	img.write_to(&mut cursor, image::ImageFormat::WebP)
		.map_err(|e| format!("WebP encoding failed: {e}"))?;
	Ok(cursor.into_inner())
}

pub fn format_bytes(n: usize) -> String {
	const KB: f64 = 1024.0;
	const MB: f64 = 1024.0 * 1024.0;

	let n = n as f64;
	if n >= MB {
		format!("{:.2} MB", n / MB)
	} else if n >= KB {
		format!("{:.1} KB", n / KB)
	} else {
		format!("{n:.0} B")
	}
}

// ── Utility functions ───────────────────────────────────

fn create_blob_url(bytes: &[u8], mime: &str) -> Option<String> {
	let uint8 = js_sys::Uint8Array::from(bytes);
	let parts = js_sys::Array::new();
	parts.push(&uint8);
	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type(mime);
	let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).ok()?;
	web_sys::Url::create_object_url_with_blob(&blob).ok()
}

fn trigger_download(bytes: &[u8], mime: &str, filename: &str) {
	let Some(window) = web_sys::window() else {
		return;
	};
	let Some(document) = window.document() else {
		return;
	};
	let Some(url) = create_blob_url(bytes, mime) else {
		return;
	};

	if let Ok(a) = document.create_element("a") {
		let _ = a.set_attribute("href", &url);
		let _ = a.set_attribute("download", filename);
		if let Ok(el) = a.dyn_into::<web_sys::HtmlElement>() {
			el.click();
		}
	}
	let _ = web_sys::Url::revoke_object_url(&url);
}

// ── UI Component ─────────────────────────────────────

const FORMAT_OPTIONS: &[(&str, &str)] = &[
	("original", "Original"),
	("jpeg", "JPEG"),
	("png", "PNG"),
	("webp", "WebP"),
];

const PNG_COMP_OPTIONS: &[(&str, &str)] =
	&[("fast", "Fast"), ("default", "Default"), ("best", "Best")];

const PNG_FILTER_OPTIONS: &[(&str, &str)] = &[
	("none", "None"),
	("sub", "Sub"),
	("up", "Up"),
	("avg", "Average"),
	("paeth", "Paeth"),
];

#[component]
pub fn ImageOptimizer() -> impl IntoView {
	// ── Input state ──
	let (decoded, set_decoded) = signal(None::<Arc<image::DynamicImage>>);
	let (orig_size, set_orig_size) = signal(0usize);
	let (orig_url, set_orig_url) = signal(String::new());
	let (orig_fmt_key, set_orig_fmt_key) = signal(String::new());
	let (input_name, set_input_name) = signal(String::new());

	// ── Config state (not persisted — image data is ephemeral) ──
	let (format_key, set_format_key) = signal("original".to_string());
	let (jpeg_quality, set_jpeg_quality) = signal(85usize);
	let (png_comp, set_png_comp) = signal("best".to_string());
	let (png_filter, set_png_filter) = signal("paeth".to_string());

	// ── Output state ──
	let (out_url, set_out_url) = signal(String::new());
	let (out_size, set_out_size) = signal(0usize);
	let (out_bytes, set_out_bytes) = signal(Vec::<u8>::new());
	let (out_mime, set_out_mime) = signal(String::new());
	let (out_ext, set_out_ext) = signal(String::new());
	let (error, set_error) = signal(String::new());

	// ── Derived ──
	let resolved_fmt = move || {
		let key = format_key.get();
		if key == "original" {
			ResolvedFormat::from_key(&orig_fmt_key.get()).unwrap_or(ResolvedFormat::Png)
		} else {
			ResolvedFormat::from_key(&key).unwrap_or(ResolvedFormat::Jpeg)
		}
	};

	let has_image = move || decoded.get().is_some();

	// ── File handler ──
	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_orig_size.set(bytes.len());
		set_input_name.set(name);

		let fmt = detect_format(&bytes).unwrap_or(ResolvedFormat::Png);
		set_orig_fmt_key.set(fmt.ext().to_string());

		if let Some(url) = create_blob_url(&bytes, fmt.mime()) {
			// Revoke previous original URL
			let old = orig_url.get_untracked();
			if !old.is_empty() {
				let _ = web_sys::Url::revoke_object_url(&old);
			}
			set_orig_url.set(url);
		}

		match decode(&bytes) {
			Ok(img) => {
				set_decoded.set(Some(Arc::new(img)));
				set_error.set(String::new());
			}
			Err(e) => {
				set_error.set(e);
				set_decoded.set(None);
			}
		}
	});

	// ── Effect: re-encode when image or config changes ──
	Effect::new(move |_| {
		let Some(img) = decoded.get() else {
			set_out_url.set(String::new());
			set_out_size.set(0);
			return;
		};

		let fmt = resolved_fmt();
		let result = encode(
			&img,
			fmt,
			jpeg_quality.get() as u8,
			PngCompLevel::from_key(&png_comp.get()),
			PngFilter::from_key(&png_filter.get()),
		);

		match result {
			Ok(bytes) => {
				let size = bytes.len();
				let mime = fmt.mime().to_string();
				let ext = fmt.ext().to_string();

				// Revoke old output URL
				let old = out_url.get_untracked();
				if !old.is_empty() {
					let _ = web_sys::Url::revoke_object_url(&old);
				}

				if let Some(url) = create_blob_url(&bytes, &mime) {
					set_out_url.set(url);
				}

				set_out_size.set(size);
				set_out_mime.set(mime);
				set_out_ext.set(ext);
				set_out_bytes.set(bytes);
				set_error.set(String::new());
			}
			Err(e) => {
				set_error.set(e);
				set_out_url.set(String::new());
				set_out_size.set(0);
			}
		}
	});

	// ── Download handler ──
	let on_download = move |_| {
		let bytes = out_bytes.get();
		let mime = out_mime.get();
		let ext = out_ext.get();
		let name = input_name.get();
		let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name);
		let filename = format!("{stem}_optimized.{ext}");
		trigger_download(&bytes, &mime, &filename);
	};

	// ── Savings ──
	let savings_text = move || {
		let orig = orig_size.get();
		let out = out_size.get();
		if orig == 0 || out == 0 {
			return String::new();
		}
		if out < orig {
			let pct = (1.0 - out as f64 / orig as f64) * 100.0;
			format!("{:.1}% smaller", pct)
		} else if out > orig {
			let pct = (out as f64 / orig as f64 - 1.0) * 100.0;
			format!("{:.1}% larger", pct)
		} else {
			"Same size".into()
		}
	};

	let savings_color = move || {
		let orig = orig_size.get();
		let out = out_size.get();
		if out < orig {
			"color: var(--success-fg);"
		} else if out > orig {
			"color: var(--danger-fg);"
		} else {
			"color: var(--fg-muted);"
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── File drop ──
				<FileDropZone
					on_file=on_file
					accept="image/*".to_string()
					label="Drop an image here (PNG, JPEG, WebP, BMP)"
						.to_string()
				/>

				// ── Error ──
				{move || {
					let e = error.get();
					if !e.is_empty() {
						view! {
							<div
								class="p-3 rounded text-sm"
								style="background: var(--danger-subtle); color: var(--danger-fg);"
							>
								{e}
							</div>
						}
						.into_any()
					} else {
						view! { <span /> }.into_any()
					}
				}}

				// ── Everything below only when image is loaded ──
				{move || {
					if !has_image() {
						return view! { <span /> }.into_any();
					}

					view! {
						<div class="flex flex-col gap-4">

							// Format selector
							<div class="panel">
								<div class="panel-header">
									<span>"Output Format"</span>
								</div>
								<div class="p-4">
									<SegmentedControl
										options=FORMAT_OPTIONS.to_vec()
										value=format_key
										set_value=set_format_key
									/>
								</div>
							</div>

							// JPEG controls
							{move || {
								if resolved_fmt() == ResolvedFormat::Jpeg {
									view! {
										<div class="panel">
											<div class="panel-header">
												<span>"JPEG Quality"</span>
											</div>
											<div class="p-4">
												<Slider
													label="Quality"
													min=1
													max=100
													value=jpeg_quality
													set_value=set_jpeg_quality
												/>
											</div>
										</div>
									}
									.into_any()
								} else {
									view! { <span /> }.into_any()
								}
							}}

							// PNG controls
							{move || {
								if resolved_fmt() == ResolvedFormat::Png {
									view! {
										<div class="panel">
											<div class="panel-header">
												<span>"PNG Settings"</span>
											</div>
											<div class="p-4 flex flex-col gap-4">
												<div class="flex flex-col gap-1">
													<span
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Compression"
													</span>
													<SegmentedControl
														options=PNG_COMP_OPTIONS.to_vec()
														value=png_comp
														set_value=set_png_comp
													/>
												</div>
												<div class="flex flex-col gap-1">
													<span
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Filter"
													</span>
													<SegmentedControl
														options=PNG_FILTER_OPTIONS.to_vec()
														value=png_filter
														set_value=set_png_filter
													/>
												</div>
											</div>
										</div>
									}
									.into_any()
								} else {
									view! { <span /> }.into_any()
								}
							}}

							// Before / After preview
							<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
								<div class="panel">
									<div class="panel-header">
										<span>"Original"</span>
										<span
											class="text-xs font-mono"
											style="color: var(--fg-muted);"
										>
											{move || format_bytes(orig_size.get())}
										</span>
									</div>
									<div
										class="p-4 flex justify-center"
										style="background: var(--page-bg); min-height: 160px;"
									>
										<img
											src=move || orig_url.get()
											class="max-w-full max-h-64 object-contain"
											alt="Original"
										/>
									</div>
								</div>

								<div class="panel">
									<div class="panel-header">
										<span>"Optimized"</span>
										<span
											class="text-xs font-mono"
											style="color: var(--fg-muted);"
										>
											{move || {
												let s = out_size.get();
												if s > 0 {
													format_bytes(s)
												} else {
													String::new()
												}
											}}
										</span>
									</div>
									<div
										class="p-4 flex justify-center"
										style="background: var(--page-bg); min-height: 160px;"
									>
										{move || {
											let url = out_url.get();
											if url.is_empty() {
												view! {
													<span
														class="text-sm"
														style="color: var(--fg-muted);"
													>
														"Processing..."
													</span>
												}
												.into_any()
											} else {
												view! {
													<img
														src=url
														class="max-w-full max-h-64 object-contain"
														alt="Optimized"
													/>
												}
												.into_any()
											}
										}}
									</div>
								</div>
							</div>

							// Stats + Download
							<div class="panel">
								<div class="panel-header">
									<span>"Result"</span>
								</div>
								<div class="p-4 flex items-center justify-between">
									<div class="flex flex-col gap-1">
										<span
											class="text-sm font-mono"
											style="color: var(--fg-default);"
										>
											{move || {
												format!(
													"{} \u{2192} {}",
													format_bytes(orig_size.get()),
													format_bytes(out_size.get()),
												)
											}}
										</span>
										<span
											class="text-xs font-semibold"
											style=savings_color
										>
											{savings_text}
										</span>
									</div>
									<button
										class="btn-base btn-primary btn-sm"
										on:click=on_download
										disabled=move || out_size.get() == 0
									>
										<Icon icon=icondata::OcDownloadSm />
										"Download"
									</button>
								</div>
							</div>
						</div>
					}
					.into_any()
				}}
			</div>
		</ToolLayout>
	}
}
