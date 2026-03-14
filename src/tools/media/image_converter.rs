use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;
use leptos_icons::Icon;
use std::io::Cursor;
use wasm_bindgen::JsCast;

pub static META: ToolMeta = ToolMeta {
	id: "image-converter",
	name: "Image Converter",
	description: "Convert images locally between PNG, JPG, WEBP, and BMP",
	icon: icondata::OcImageSm,
	category: Category::Media, // Note: We will add this category to registry.rs!
	keywords: &[
		"image", "picture", "convert", "png", "jpg", "jpeg", "webp", "bmp",
	],
};

// ── Pure logic ────────────────────────────────────────

fn convert_image(input_bytes: &[u8], format: image::ImageFormat) -> Result<Vec<u8>, String> {
	// 1. Decode the input image from memory
	let img = image::load_from_memory(input_bytes)
		.map_err(|e| format!("Failed to decode image: {}", e))?;

	// 2. Encode to the target format into a memory buffer
	let mut out_buffer = Cursor::new(Vec::new());
	img.write_to(&mut out_buffer, format)
		.map_err(|e| format!("Failed to encode image: {}", e))?;

	Ok(out_buffer.into_inner())
}

// ── UI ────────────────────────────────────────────────

// Helper to trigger browser download
fn trigger_download(bytes: &[u8], filename: &str, mime_type: &str) {
	let window = web_sys::window().unwrap();
	let document = window.document().unwrap();

	// Create Blob
	let array = js_sys::Uint8Array::from(bytes);
	let array_sequence = js_sys::Array::of1(&array);
	let blob_props = web_sys::BlobPropertyBag::new();
	blob_props.set_type(mime_type); // Fixed deprecation warning

	if let Ok(blob) =
		web_sys::Blob::new_with_u8_array_sequence_and_options(&array_sequence, &blob_props)
	{
		if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
			// Create hidden <a> tag and click it
			if let Ok(a) = document.create_element("a") {
				let _ = a.set_attribute("href", &url);
				let _ = a.set_attribute("download", filename);
				// Requires the JsCast import we just added
				let html_a = a.unchecked_into::<web_sys::HtmlElement>();
				html_a.click();
				let _ = web_sys::Url::revoke_object_url(&url);
			}
		}
	}
}

#[component]
pub fn ImageConverter() -> impl IntoView {
	let (file_data, set_file_data) = signal::<Option<(String, Vec<u8>)>>(None);
	let (target_fmt, set_target_fmt) = use_tool_state("image_target_fmt", "png".to_string());
	let (error_msg, set_error_msg) = use_tool_state("image_error_msg", String::new());
	let (is_converting, set_is_converting) = use_tool_state("image_is_converting", false);

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_error_msg.set(String::new());
		set_file_data.set(Some((name, bytes)));
	});

	let do_convert = move |_| {
		if let Some((original_name, bytes)) = file_data.get() {
			set_is_converting.set(true);
			set_error_msg.set(String::new());

			let fmt_str = target_fmt.get();
			let (format, mime) = match fmt_str.as_str() {
				"jpg" => (image::ImageFormat::Jpeg, "image/jpeg"),
				"webp" => (image::ImageFormat::WebP, "image/webp"),
				"bmp" => (image::ImageFormat::Bmp, "image/bmp"),
				_ => (image::ImageFormat::Png, "image/png"),
			};

			// Calculate new filename (strip old extension, add new)
			let base_name = original_name
				.rsplit_once('.')
				.map(|(n, _)| n)
				.unwrap_or(&original_name);
			let new_filename = format!("{}.{}", base_name, fmt_str);

			// Execute conversion.
			// Note: In a production app, heavy image processing should go in a WebWorker.
			// For v0.1, we run it synchronously. It will freeze the UI for a fraction of a second.
			match convert_image(&bytes, format) {
				Ok(out_bytes) => trigger_download(&out_bytes, &new_filename, mime),
				Err(e) => set_error_msg.set(e),
			}

			set_is_converting.set(false);
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-6 max-w-2xl mx-auto">
				<FileDropZone
					on_file=on_file
					accept="image/*".to_string()
					label="Drag & drop an image here, or click to browse".to_string()
				/>

				{move || {
					if let Some((name, bytes)) = file_data.get() {
						let size_kb = bytes.len() / 1024;
						Some(view! {
							<div class="panel p-4 flex flex-col gap-4">
								<div class="flex items-center gap-3 pb-4" style="border-bottom: 1px solid var(--border-default);">
									<Icon icon=icondata::OcFileSm />
									<div class="flex-1 overflow-hidden">
										<div class="text-sm font-semibold truncate" style="color: var(--fg-default);">{name}</div>
										<div class="text-xs" style="color: var(--fg-muted);">{size_kb.to_string()} " KB"</div>
									</div>
								</div>

								<div class="flex items-end gap-4">
									<div class="flex-1">
										<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">
											"Convert to"
										</label>
										<SegmentedControl
											options=vec![("png", "PNG"), ("jpg", "JPG"), ("webp", "WEBP"), ("bmp", "BMP")]
											value=target_fmt
											set_value=set_target_fmt
										/>
									</div>
									<button
										class="btn-base btn-default"
										on:click=do_convert
										disabled=move || is_converting.get()
									>
										{move || if is_converting.get() { "Converting..." } else { "Download" }}
									</button>
								</div>
							</div>
						})
					} else {
						None
					}
				}}

				{move || {
					let err = error_msg.get();
					if err.is_empty() {
						None
					} else {
						Some(view! {
							<div class="text-sm px-3 py-2 rounded-md" style="color: var(--danger-fg); background: var(--danger-subtle);">
								{err}
							</div>
						})
					}
				}}
			</div>
		</ToolLayout>
	}
}
