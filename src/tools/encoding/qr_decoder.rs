use leptos::prelude::*;
use leptos_icons::Icon;
use rxing::common::HybridBinarizer;
use rxing::{BinaryBitmap, Luma8LuminanceSource, MultiFormatReader, Reader};

use crate::components::*;
use crate::registry::*;
use crate::util;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "qr-decoder",
	name: "QR & Barcode Decoder",
	description: "Decode QR codes and barcodes from uploaded images",
	icon: icondata::LuScanLine,
	category: Category::Encoding,
	connectivity: Connectivity::Offline,
	keywords: &[
		"qr",
		"decode",
		"scan",
		"barcode",
		"reader",
		"image",
		"ean",
		"upc",
		"code128",
		"datamatrix",
		"aztec",
	],
};

// ── Types ──────────────────────────────────────────────

#[derive(Clone)]
struct DecodeResult {
	text: String,
	format: String,
	kind: ContentKind,
}

#[derive(Clone)]
enum ContentKind {
	Url(String),
	Wifi(WifiInfo),
	Totp {
		label: String,
		issuer: String,
		uri: String,
	},
	Text,
}

#[derive(Clone)]
struct WifiInfo {
	ssid: String,
	password: String,
	security: String,
	hidden: bool,
}

// ── Decode logic ───────────────────────────────────────

fn decode_image(bytes: &[u8]) -> Result<Vec<DecodeResult>, String> {
	let img = image::load_from_memory(bytes).map_err(|e| format!("Failed to load image: {e}"))?;
	let luma = img.to_luma8();
	let (w, h) = luma.dimensions();

	let source = Luma8LuminanceSource::new(luma.into_raw(), w, h);
	let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

	let hints = rxing::DecodeHints::default();

	let mut reader = MultiFormatReader::default();
	match reader.decode_with_hints(&mut bitmap, &hints) {
		Ok(result) => {
			let text = result.getText().to_string();
			let format = result.getBarcodeFormat().to_string();
			let kind = detect_content(&text);
			Ok(vec![DecodeResult { text, format, kind }])
		}
		Err(_) => Err("No QR code or barcode found in the image".into()),
	}
}

// ── Content detection ──────────────────────────────────

fn detect_content(text: &str) -> ContentKind {
	let t = text.trim();

	if t.starts_with("WIFI:") {
		if let Some(info) = parse_wifi(t) {
			return ContentKind::Wifi(info);
		}
	}
	if t.starts_with("otpauth://totp/") {
		let (label, issuer) = parse_otpauth_label(t);
		return ContentKind::Totp {
			label,
			issuer,
			uri: t.to_string(),
		};
	}
	if t.starts_with("http://")
		|| t.starts_with("https://")
		|| t.starts_with("mailto:")
		|| t.starts_with("tel:")
		|| t.starts_with("sms:")
	{
		return ContentKind::Url(t.to_string());
	}
	ContentKind::Text
}

// ── WiFi parser ────────────────────────────────────────

fn wifi_unescape(s: &str) -> String {
	let mut out = String::new();
	let mut chars = s.chars();
	while let Some(c) = chars.next() {
		if c == '\\' {
			if let Some(next) = chars.next() {
				out.push(next);
			}
		} else {
			out.push(c);
		}
	}
	out
}

fn parse_wifi(s: &str) -> Option<WifiInfo> {
	let s = s.strip_prefix("WIFI:")?;
	let mut ssid = String::new();
	let mut password = String::new();
	let mut security = String::new();
	let mut hidden = false;

	for part in s.split(';') {
		if let Some(val) = part.strip_prefix("S:") {
			ssid = wifi_unescape(val);
		} else if let Some(val) = part.strip_prefix("P:") {
			password = wifi_unescape(val);
		} else if let Some(val) = part.strip_prefix("T:") {
			security = val.to_string();
		} else if let Some(val) = part.strip_prefix("H:") {
			hidden = val.eq_ignore_ascii_case("true");
		}
	}

	if ssid.is_empty() {
		return None;
	}

	Some(WifiInfo {
		ssid,
		password,
		security,
		hidden,
	})
}

// ── OTPAuth label parser ───────────────────────────────

fn parse_otpauth_label(uri: &str) -> (String, String) {
	let rest = uri.strip_prefix("otpauth://totp/").unwrap_or("");
	let (label_part, query) = rest.split_once('?').unwrap_or((rest, ""));

	let label_full = js_sys::decode_uri_component(label_part)
		.ok()
		.and_then(|v| v.as_string())
		.unwrap_or_else(|| label_part.to_string());

	let mut issuer = None;
	for param in query.split('&') {
		if let Some(v) = param.strip_prefix("issuer=") {
			issuer = js_sys::decode_uri_component(v)
				.ok()
				.and_then(|val| val.as_string());
		}
	}

	if let Some(iss) = issuer {
		let lbl = label_full
			.strip_prefix(&format!("{iss}:"))
			.or_else(|| label_full.strip_prefix(&format!("{iss}: ")))
			.unwrap_or(&label_full)
			.trim()
			.to_string();
		(if lbl.is_empty() { label_full } else { lbl }, iss)
	} else if let Some((iss, lbl)) = label_full.split_once(':') {
		(lbl.trim().to_string(), iss.trim().to_string())
	} else {
		(label_full, String::new())
	}
}

// ── Format display ─────────────────────────────────────

fn format_barcode_type(s: &str) -> &str {
	match s {
		"QR_CODE" => "QR Code",
		"DATA_MATRIX" => "Data Matrix",
		"AZTEC" => "Aztec",
		"PDF_417" => "PDF 417",
		"EAN_8" => "EAN-8",
		"EAN_13" => "EAN-13",
		"UPC_A" => "UPC-A",
		"UPC_E" => "UPC-E",
		"CODE_39" => "Code 39",
		"CODE_93" => "Code 93",
		"CODE_128" => "Code 128",
		"ITF" => "ITF",
		"CODABAR" => "Codabar",
		"RSS_14" => "RSS-14",
		"RSS_EXPANDED" => "RSS Expanded",
		"MAXICODE" => "MaxiCode",
		other => other,
	}
}

// ── UI Component ───────────────────────────────────────

#[component]
pub fn QrDecoder() -> impl IntoView {
	let (results, set_results) = signal(Vec::<DecodeResult>::new());
	let (error, set_error) = signal(String::new());
	let (preview_url, set_preview_url) = signal(String::new());
	let (file_name, set_file_name) = signal(String::new());

	let has_file = move || !preview_url.get().is_empty();

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_file_name.set(name);
		set_error.set(String::new());
		set_results.set(Vec::new());

		let old = preview_url.get_untracked();
		if !old.is_empty() {
			let _ = web_sys::Url::revoke_object_url(&old);
		}

		let mime = if bytes.starts_with(&[0xFF, 0xD8]) {
			"image/jpeg"
		} else if bytes.starts_with(b"\x89PNG") {
			"image/png"
		} else if bytes.len() > 11 && &bytes[8..12] == b"WEBP" {
			"image/webp"
		} else {
			"image/png"
		};

		if let Ok(url) = util::blob_url(&bytes, mime) {
			set_preview_url.set(url);
		}

		match decode_image(&bytes) {
			Ok(items) => set_results.set(items),
			Err(e) => set_error.set(e),
		}
	});

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				<FileDropZone
					on_file=on_file
					accept="image/*".to_string()
					label="Drop an image containing a QR code or barcode".to_string()
				/>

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

				{move || {
					if !has_file() {
						return view! { <span /> }.into_any();
					}

					view! {
						<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">

							<div class="panel">
								<div class="panel-header">
									<span>"Image"</span>
									<span class="text-xs" style="color: var(--fg-muted);">
										{move || file_name.get()}
									</span>
								</div>
								<div
									class="p-4 flex justify-center"
									style="background: var(--page-bg); min-height: 120px;"
								>
									<img
										src=move || preview_url.get()
										class="max-w-full max-h-64 object-contain"
										alt="Uploaded image"
									/>
								</div>
							</div>

							<div class="flex flex-col gap-3">
								{move || {
									let items = results.get();

									if items.is_empty() {
										return view! { <span /> }.into_any();
									}

									items
										.into_iter()
										.enumerate()
										.map(|(i, result)| {
											let count = results.get().len();
											let text = result.text.clone();
											let format_label = format_barcode_type(&result.format).to_string();
											let text_copy = Signal::derive({
												let t = text.clone();
												move || t.clone()
											});

											view! {
												<div class="panel">
													<div class="panel-header">
														<div class="flex items-center gap-2">
															<span
																class="text-[10px] px-1.5 py-0.5 rounded font-mono uppercase"
																style="background: var(--accent-subtle); color: var(--accent-fg);"
															>
																{format_label}
															</span>
															{(count > 1).then(|| view! {
																<span class="text-xs" style="color: var(--fg-muted);">
																	{format!("#{}", i + 1)}
																</span>
															})}
														</div>
														<CopyButton value=text_copy />
													</div>
													<div class="p-4">
														{render_content_view(result)}
													</div>
												</div>
											}
										})
										.collect::<Vec<_>>()
										.into_any()
								}}
							</div>
						</div>
					}
					.into_any()
				}}
			</div>
		</ToolLayout>
	}
}

fn render_content_view(result: DecodeResult) -> impl IntoView {
	match result.kind {
		ContentKind::Url(ref url) => {
			let href = url.clone();
			let display = result.text.clone();
			view! {
				<a
					href=href
					target="_blank"
					rel="noopener noreferrer"
					class="text-sm font-mono break-all hover:underline"
					style="color: var(--accent-fg);"
				>
					{display}
				</a>
			}
			.into_any()
		}

		ContentKind::Wifi(ref info) => {
			let ssid = info.ssid.clone();
			let password = info.password.clone();
			let security = match info.security.as_str() {
				"WPA" => "WPA / WPA2",
				"WEP" => "WEP",
				"nopass" => "None",
				other => other,
			};
			let hidden = if info.hidden { "Yes" } else { "No" };
			let pw_copy = Signal::derive({
				let p = password.clone();
				move || p.clone()
			});
			let has_password = !password.is_empty();

			view! {
				<div class="flex flex-col gap-0">
					<div
						class="flex items-center justify-between px-3 py-2"
						style="border-bottom: 1px solid var(--border-default);"
					>
						<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
							"SSID"
						</span>
						<span
							class="font-mono text-sm flex-1 text-right"
							style="color: var(--fg-default);"
						>
							{ssid}
						</span>
					</div>
					{has_password.then(|| {
						let pw = password.clone();
						view! {
							<div
								class="flex items-center justify-between px-3 py-2"
								style="border-bottom: 1px solid var(--border-default);"
							>
								<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
									"Password"
								</span>
								<div class="flex items-center gap-2">
									<span
										class="font-mono text-sm select-all"
										style="color: var(--fg-default);"
									>
										{pw}
									</span>
									<CopyButton value=pw_copy />
								</div>
							</div>
						}
					})}
					<div
						class="flex items-center justify-between px-3 py-2"
						style="border-bottom: 1px solid var(--border-default);"
					>
						<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
							"Security"
						</span>
						<span class="text-sm" style="color: var(--fg-default);">
							{security.to_string()}
						</span>
					</div>
					{info.hidden.then(|| view! {
						<div
							class="flex items-center justify-between px-3 py-2"
						>
							<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
								"Hidden"
							</span>
							<span class="text-sm" style="color: var(--fg-default);">
								{hidden.to_string()}
							</span>
						</div>
					})}
				</div>
			}
			.into_any()
		}

		ContentKind::Totp {
			ref label,
			ref issuer,
			ref uri,
		} => {
			let label = label.clone();
			let issuer = issuer.clone();
			let uri_copy = Signal::derive({
				let u = uri.clone();
				move || u.clone()
			});

			view! {
				<div class="flex flex-col gap-3">
					<div class="flex flex-col gap-0">
						{(!issuer.is_empty()).then(|| {
							let iss = issuer.clone();
							view! {
								<div
									class="flex items-center justify-between px-3 py-2"
									style="border-bottom: 1px solid var(--border-default);"
								>
									<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
										"Issuer"
									</span>
									<span class="text-sm font-medium" style="color: var(--fg-default);">
										{iss}
									</span>
								</div>
							}
						})}
						<div
							class="flex items-center justify-between px-3 py-2"
							style="border-bottom: 1px solid var(--border-default);"
						>
							<span class="text-xs font-medium" style="color: var(--fg-muted); width: 80px;">
								"Account"
							</span>
							<span class="text-sm" style="color: var(--fg-default);">
								{label}
							</span>
						</div>
					</div>
					<div class="flex gap-2">
						<a
							href="/security/totp-authenticator"
							class="btn-base btn-primary btn-sm inline-flex items-center gap-1.5"
						>
							<Icon icon=icondata::OcShieldSm />
							"Open Authenticator"
						</a>
						<CopyButton value=uri_copy />
					</div>
				</div>
			}
			.into_any()
		}

		ContentKind::Text => {
			let text = result.text;
			view! {
				<pre
					class="font-mono text-sm whitespace-pre-wrap break-all select-all"
					style="color: var(--fg-default); margin: 0;"
				>
					{text}
				</pre>
			}
			.into_any()
		}
	}
}
