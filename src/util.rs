use wasm_bindgen::JsCast;

pub fn blob_url(bytes: &[u8], mime: &str) -> Result<String, String> {
	let arr = js_sys::Uint8Array::from(bytes);
	let parts = js_sys::Array::new();
	parts.push(&arr);

	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type(mime);

	let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
		.map_err(|e| format!("{e:?}"))?;

	web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| format!("{e:?}"))
}

pub fn trigger_download(bytes: &[u8], filename: &str, mime: &str) {
	let Some(window) = web_sys::window() else {
		return;
	};
	let Some(document) = window.document() else {
		return;
	};

	let arr = js_sys::Uint8Array::from(bytes);
	let parts = js_sys::Array::of1(&arr);
	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type(mime);

	let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) else {
		return;
	};
	let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
		return;
	};

	if let Ok(a) = document.create_element("a") {
		let _ = a.set_attribute("href", &url);
		let _ = a.set_attribute("download", filename);
		a.unchecked_ref::<web_sys::HtmlElement>().click();
	}
	let _ = web_sys::Url::revoke_object_url(&url);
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

pub fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
	image::load_from_memory(bytes)
		.ok()
		.map(|img| (img.width(), img.height()))
}

pub fn guess_mime(filename: &str) -> &'static str {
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
		Some("ico") => "image/x-icon",
		Some("gif") => "image/gif",
		Some("svg") => "image/svg+xml",
		_ => "image/png",
	}
}
