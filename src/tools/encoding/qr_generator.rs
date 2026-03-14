use leptos::prelude::*;
use leptos_icons::Icon;
use wasm_bindgen::JsCast;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "qr-generator",
	name: "QR Code Generator",
	description: "Generate QR codes from text or URLs",
	icon: icondata::LuQrCode,
	category: Category::Encoding,
	keywords: &["qr", "qrcode", "barcode", "scan", "encode", "url", "link"],
};

// ── Pure logic ─────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EcLevel {
	Low,
	Medium,
	Quartile,
	High,
}

impl EcLevel {
	pub fn from_key(key: &str) -> Self {
		match key {
			"m" => Self::Medium,
			"q" => Self::Quartile,
			"h" => Self::High,
			_ => Self::Low,
		}
	}

	fn to_qr(self) -> qrcode::EcLevel {
		match self {
			Self::Low => qrcode::EcLevel::L,
			Self::Medium => qrcode::EcLevel::M,
			Self::Quartile => qrcode::EcLevel::Q,
			Self::High => qrcode::EcLevel::H,
		}
	}
}

/// Generate a QR code as a standalone SVG string.
/// Uses a single `<path>` element for all dark modules (smaller output than rects).
/// `shape-rendering="crispEdges"` ensures pixel-perfect modules without antialiasing.
pub fn generate_qr_svg(data: &str, ec: EcLevel) -> Result<String, String> {
	if data.is_empty() {
		return Ok(String::new());
	}

	let code = qrcode::QrCode::with_error_correction_level(data.as_bytes(), ec.to_qr())
		.map_err(|e| format!("QR generation failed: {e}"))?;

	let w = code.width();
	let quiet = 4; // standard quiet zone (modules)
	let size = w + quiet * 2;

	// Build a single SVG path for all dark modules
	let mut path = String::with_capacity(w * w * 16);
	for y in 0..w {
		for x in 0..w {
			if code[(x, y)] == qrcode::Color::Dark {
				let px = x + quiet;
				let py = y + quiet;
				// M = moveto, h = horizontal line, v = vertical line, z = close
				path.push_str(&format!("M{px},{py}h1v1h-1z"));
			}
		}
	}

	Ok(format!(
		r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" shape-rendering="crispEdges"><rect width="{size}" height="{size}" fill="#fff"/><path d="{path}" fill="#000"/></svg>"##
	))
}

// ── UI ─────────────────────────────────────────────────

const EC_OPTIONS: &[(&str, &str)] = &[
	("l", "Low"),
	("m", "Medium"),
	("q", "Quartile"),
	("h", "High"),
];

/// Trigger a browser download of an SVG string as a `.svg` file.
fn download_svg(svg: &str) {
	let Some(window) = web_sys::window() else {
		return;
	};
	let Some(document) = window.document() else {
		return;
	};

	let parts = js_sys::Array::new();
	parts.push(&wasm_bindgen::JsValue::from_str(svg));

	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type("image/svg+xml");

	let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
		return;
	};
	let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
		return;
	};

	if let Ok(a) = document.create_element("a") {
		let _ = a.set_attribute("href", &url);
		let _ = a.set_attribute("download", "qrcode.svg");
		if let Ok(el) = a.dyn_into::<web_sys::HtmlElement>() {
			el.click();
		}
	}

	let _ = web_sys::Url::revoke_object_url(&url);
}

#[component]
pub fn QrGenerator() -> impl IntoView {
	// Input text: not persisted (could be a long URL)
	let (input, set_input) = signal(String::new());
	// EC level: persisted (tiny string)
	let (ec, set_ec) = use_tool_state("qr_ec", "m".to_string());

	let svg_result =
		Memo::new(move |_| generate_qr_svg(&input.get(), EcLevel::from_key(&ec.get())));

	let has_svg = move || matches!(svg_result.get(), Ok(ref s) if !s.is_empty());
	let svg_string = move || svg_result.get().unwrap_or_default();

	let svg_for_copy = Signal::derive(svg_string);

	let on_download = move |_| {
		if let Ok(svg) = svg_result.get() {
			download_svg(&svg);
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── Error correction selector ──
				<div class="flex flex-col gap-1">
					<span class="text-xs font-medium" style="color: var(--fg-muted);">
						"Error Correction"
					</span>
					<SegmentedControl
						options=EC_OPTIONS.to_vec()
						value=ec
						set_value=set_ec
					/>
				</div>

				// ── Input + Preview ──
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
					<InputPanel
						label="Input"
						placeholder="Enter text or URL..."
						value=input
						set_value=set_input
					/>

					<div class="panel">
						<div class="panel-header">
							<span>"QR Code"</span>
							<div class="flex gap-1">
								<CopyButton value=svg_for_copy />
								<button
									class="btn-base btn-default btn-sm"
									on:click=on_download
									disabled=move || !has_svg()
									title="Download SVG"
								>
									<Icon icon=icondata::OcDownloadSm />
									"SVG"
								</button>
							</div>
						</div>
						<div
							class="flex items-center justify-center p-8"
							style="background: var(--page-bg); min-height: 200px;"
						>
							{move || {
								if has_svg() {
									view! {
										<div
											class="w-full max-w-[256px]"
											inner_html=svg_string()
										/>
									}.into_any()
								} else if input.get().is_empty() {
									view! {
										<span class="text-sm" style="color: var(--fg-muted);">
											"Enter text to generate a QR code"
										</span>
									}.into_any()
								} else {
									view! {
										<span class="text-sm" style="color: var(--danger-fg);">
											{move || svg_result.get().unwrap_err()}
										</span>
									}.into_any()
								}
							}}
						</div>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
