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
	description: "Generate QR codes for text, URLs, WiFi, contacts, email, and more",
	icon: icondata::LuQrCode,
	category: Category::Encoding,
	keywords: &[
		"qr", "qrcode", "barcode", "scan", "encode", "url", "link", "wifi", "vcard", "contact",
		"email", "phone", "sms", "event",
	],
	connectivity: Connectivity::Offline,
};

// ── QR generation ──────────────────────────────────────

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

pub fn generate_qr_svg(data: &str, ec: EcLevel) -> Result<String, String> {
	if data.is_empty() {
		return Ok(String::new());
	}

	let code = qrcode::QrCode::with_error_correction_level(data.as_bytes(), ec.to_qr())
		.map_err(|e| format!("QR generation failed: {e}"))?;

	let w = code.width();
	let quiet = 4;
	let size = w + quiet * 2;

	let mut path = String::with_capacity(w * w * 16);
	for y in 0..w {
		for x in 0..w {
			if code[(x, y)] == qrcode::Color::Dark {
				let px = x + quiet;
				let py = y + quiet;
				path.push_str(&format!("M{px},{py}h1v1h-1z"));
			}
		}
	}

	Ok(format!(
		r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" shape-rendering="crispEdges"><rect width="{size}" height="{size}" fill="#fff"/><path d="{path}" fill="#000"/></svg>"##
	))
}

// ── Payload builders ───────────────────────────────────

fn wifi_escape(s: &str) -> String {
	let mut out = String::with_capacity(s.len());
	for c in s.chars() {
		match c {
			'\\' | '"' | ';' | ',' | ':' => {
				out.push('\\');
				out.push(c);
			}
			c => out.push(c),
		}
	}
	out
}

fn build_wifi(ssid: &str, password: &str, security: &str, hidden: bool) -> String {
	if ssid.is_empty() {
		return String::new();
	}
	let t = match security {
		"wep" => "WEP",
		"none" => "nopass",
		_ => "WPA",
	};
	let h = if hidden { "H:true;" } else { "" };
	let p = if t == "nopass" {
		String::new()
	} else {
		format!("P:{};", wifi_escape(password))
	};
	format!("WIFI:T:{t};S:{};{p}{h};", wifi_escape(ssid))
}

fn build_vcard(
	first: &str,
	last: &str,
	org: &str,
	title: &str,
	phone: &str,
	email: &str,
	url: &str,
	street: &str,
	city: &str,
	zip: &str,
	country: &str,
) -> String {
	if first.is_empty() && last.is_empty() && org.is_empty() {
		return String::new();
	}
	let mut v = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\n");
	if !last.is_empty() || !first.is_empty() {
		v.push_str(&format!("N:{last};{first};;;\r\n"));
		let fn_name = match (!first.is_empty(), !last.is_empty()) {
			(true, true) => format!("{first} {last}"),
			(true, false) => first.to_string(),
			(false, true) => last.to_string(),
			_ => String::new(),
		};
		if !fn_name.is_empty() {
			v.push_str(&format!("FN:{fn_name}\r\n"));
		}
	}
	if !org.is_empty() {
		v.push_str(&format!("ORG:{org}\r\n"));
	}
	if !title.is_empty() {
		v.push_str(&format!("TITLE:{title}\r\n"));
	}
	if !phone.is_empty() {
		v.push_str(&format!("TEL:{phone}\r\n"));
	}
	if !email.is_empty() {
		v.push_str(&format!("EMAIL:{email}\r\n"));
	}
	if !url.is_empty() {
		v.push_str(&format!("URL:{url}\r\n"));
	}
	if !street.is_empty() || !city.is_empty() || !zip.is_empty() || !country.is_empty() {
		v.push_str(&format!("ADR:;;{street};{city};;{zip};{country}\r\n"));
	}
	v.push_str("END:VCARD");
	v
}

fn build_email(to: &str, subject: &str, body: &str) -> String {
	if to.is_empty() {
		return String::new();
	}
	let mut params = Vec::new();
	if !subject.is_empty() {
		params.push(format!("subject={}", js_sys::encode_uri_component(subject)));
	}
	if !body.is_empty() {
		params.push(format!("body={}", js_sys::encode_uri_component(body)));
	}
	if params.is_empty() {
		format!("mailto:{to}")
	} else {
		format!("mailto:{to}?{}", params.join("&"))
	}
}

fn build_phone(number: &str) -> String {
	if number.is_empty() {
		return String::new();
	}
	format!("tel:{number}")
}

fn build_sms(number: &str, message: &str) -> String {
	if number.is_empty() {
		return String::new();
	}
	if message.is_empty() {
		format!("sms:{number}")
	} else {
		format!(
			"sms:{number}?body={}",
			js_sys::encode_uri_component(message)
		)
	}
}

fn build_event(summary: &str, location: &str, start: &str, end: &str, desc: &str) -> String {
	if summary.is_empty() {
		return String::new();
	}
	let fmt = |dt: &str| -> String { dt.replace(['-', ':'], "").replace("T", "T") };
	let mut v = String::from("BEGIN:VEVENT\r\n");
	v.push_str(&format!("SUMMARY:{summary}\r\n"));
	if !location.is_empty() {
		v.push_str(&format!("LOCATION:{location}\r\n"));
	}
	if !start.is_empty() {
		v.push_str(&format!("DTSTART:{}\r\n", fmt(start)));
	}
	if !end.is_empty() {
		v.push_str(&format!("DTEND:{}\r\n", fmt(end)));
	}
	if !desc.is_empty() {
		v.push_str(&format!("DESCRIPTION:{desc}\r\n"));
	}
	v.push_str("END:VEVENT");
	v
}

// ── Download helper ────────────────────────────────────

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

// ── UI ─────────────────────────────────────────────────

const EC_OPTIONS: &[(&str, &str)] = &[
	("l", "Low"),
	("m", "Medium"),
	("q", "Quartile"),
	("h", "High"),
];

const MODE_OPTIONS: &[(&str, &str)] = &[
	("text", "Text / URL"),
	("wifi", "WiFi"),
	("vcard", "Contact"),
	("email", "Email"),
	("phone", "Phone"),
	("sms", "SMS"),
	("event", "Event"),
];

const WIFI_SEC_OPTIONS: &[(&str, &str)] = &[("wpa", "WPA/WPA2"), ("wep", "WEP"), ("none", "None")];

fn text_field<'a>(
	label: &'a str,
	placeholder: &'a str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
	input_type: &'a str,
) -> impl IntoView + use<'a> {
	view! {
		<div class="flex flex-col gap-1">
			<label class="text-xs font-medium" style="color: var(--fg-muted);">
				{label}
			</label>
			<input
				type=input_type
				class="w-full text-sm p-2 rounded"
				style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
				placeholder=placeholder
				spellcheck="false"
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

#[component]
pub fn QrGenerator() -> impl IntoView {
	let (mode, set_mode) = use_tool_state("qr_mode", "text".to_string());
	let (ec, set_ec) = use_tool_state("qr_ec", "m".to_string());

	// ── Text/URL ──
	let (text_input, set_text_input) = signal(String::new());

	// ── WiFi ──
	let (wifi_ssid, set_wifi_ssid) = signal(String::new());
	let (wifi_pass, set_wifi_pass) = signal(String::new());
	let (wifi_sec, set_wifi_sec) = signal("wpa".to_string());
	let (wifi_hidden, set_wifi_hidden) = signal(false);

	// ── vCard ──
	let (vc_first, set_vc_first) = signal(String::new());
	let (vc_last, set_vc_last) = signal(String::new());
	let (vc_org, set_vc_org) = signal(String::new());
	let (vc_title, set_vc_title) = signal(String::new());
	let (vc_phone, set_vc_phone) = signal(String::new());
	let (vc_email, set_vc_email) = signal(String::new());
	let (vc_url, set_vc_url) = signal(String::new());
	let (vc_street, set_vc_street) = signal(String::new());
	let (vc_city, set_vc_city) = signal(String::new());
	let (vc_zip, set_vc_zip) = signal(String::new());
	let (vc_country, set_vc_country) = signal(String::new());

	// ── Email ──
	let (em_to, set_em_to) = signal(String::new());
	let (em_subject, set_em_subject) = signal(String::new());
	let (em_body, set_em_body) = signal(String::new());

	// ── Phone ──
	let (ph_number, set_ph_number) = signal(String::new());

	// ── SMS ──
	let (sms_number, set_sms_number) = signal(String::new());
	let (sms_message, set_sms_message) = signal(String::new());

	// ── Event ──
	let (ev_summary, set_ev_summary) = signal(String::new());
	let (ev_location, set_ev_location) = signal(String::new());
	let (ev_start, set_ev_start) = signal(String::new());
	let (ev_end, set_ev_end) = signal(String::new());
	let (ev_desc, set_ev_desc) = signal(String::new());

	// ── Derived payload ──
	let payload = Memo::new(move |_| match mode.get().as_str() {
		"wifi" => build_wifi(
			&wifi_ssid.get(),
			&wifi_pass.get(),
			&wifi_sec.get(),
			wifi_hidden.get(),
		),
		"vcard" => build_vcard(
			&vc_first.get(),
			&vc_last.get(),
			&vc_org.get(),
			&vc_title.get(),
			&vc_phone.get(),
			&vc_email.get(),
			&vc_url.get(),
			&vc_street.get(),
			&vc_city.get(),
			&vc_zip.get(),
			&vc_country.get(),
		),
		"email" => build_email(&em_to.get(), &em_subject.get(), &em_body.get()),
		"phone" => build_phone(&ph_number.get()),
		"sms" => build_sms(&sms_number.get(), &sms_message.get()),
		"event" => build_event(
			&ev_summary.get(),
			&ev_location.get(),
			&ev_start.get(),
			&ev_end.get(),
			&ev_desc.get(),
		),
		_ => text_input.get(),
	});

	let svg_result =
		Memo::new(move |_| generate_qr_svg(&payload.get(), EcLevel::from_key(&ec.get())));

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

				// ── Mode selector ──
				<div class="flex flex-col gap-1">
					<span class="text-xs font-medium" style="color: var(--fg-muted);">
						"Type"
					</span>
					<SegmentedControl
						options=MODE_OPTIONS.to_vec()
						value=mode
						set_value=set_mode
					/>
				</div>

				// ── Error correction ──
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

				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">

					// ── Input panel (mode-dependent) ──
					<div class="panel">
						<div class="panel-header">
							<span>"Input"</span>
						</div>
						<div class="p-4 flex flex-col gap-3">
							{move || match mode.get().as_str() {
								"wifi" => view! {
									<div class="flex flex-col gap-3">
										{text_field("Network Name (SSID)", "MyNetwork", wifi_ssid, set_wifi_ssid, "text")}
										{text_field("Password", "••••••••", wifi_pass, set_wifi_pass, "text")}
										<div class="flex flex-col gap-1">
											<span class="text-xs font-medium" style="color: var(--fg-muted);">
												"Security"
											</span>
											<SegmentedControl
												options=WIFI_SEC_OPTIONS.to_vec()
												value=wifi_sec
												set_value=set_wifi_sec
											/>
										</div>
										<Checkbox
											label="Hidden network"
											checked=wifi_hidden
											set_checked=set_wifi_hidden
										/>
									</div>
								}.into_any(),

								"vcard" => view! {
									<div class="flex flex-col gap-3">
										<div class="grid grid-cols-2 gap-3">
											{text_field("First Name", "John", vc_first, set_vc_first, "text")}
											{text_field("Last Name", "Doe", vc_last, set_vc_last, "text")}
										</div>
										{text_field("Organization", "Acme Inc.", vc_org, set_vc_org, "text")}
										{text_field("Title", "Engineer", vc_title, set_vc_title, "text")}
										{text_field("Phone", "+1 234 567 8900", vc_phone, set_vc_phone, "tel")}
										{text_field("Email", "john@example.com", vc_email, set_vc_email, "email")}
										{text_field("Website", "https://example.com", vc_url, set_vc_url, "url")}
										<div class="settings-divider" />
										{text_field("Street", "123 Main St", vc_street, set_vc_street, "text")}
										<div class="grid grid-cols-2 gap-3">
											{text_field("City", "Springfield", vc_city, set_vc_city, "text")}
											{text_field("ZIP", "12345", vc_zip, set_vc_zip, "text")}
										</div>
										{text_field("Country", "US", vc_country, set_vc_country, "text")}
									</div>
								}.into_any(),

								"email" => view! {
									<div class="flex flex-col gap-3">
										{text_field("To", "hello@example.com", em_to, set_em_to, "email")}
										{text_field("Subject", "Hello!", em_subject, set_em_subject, "text")}
										<div class="flex flex-col gap-1">
											<label class="text-xs font-medium" style="color: var(--fg-muted);">
												"Body"
											</label>
											<textarea
												class="w-full text-sm p-2 rounded resize-y"
												style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default); min-height: 80px;"
												placeholder="Your message..."
												prop:value=move || em_body.get()
												on:input=move |ev| set_em_body.set(event_target_value(&ev))
											/>
										</div>
									</div>
								}.into_any(),

								"phone" => view! {
									<div class="flex flex-col gap-3">
										{text_field("Phone Number", "+1 234 567 8900", ph_number, set_ph_number, "tel")}
									</div>
								}.into_any(),

								"sms" => view! {
									<div class="flex flex-col gap-3">
										{text_field("Phone Number", "+1 234 567 8900", sms_number, set_sms_number, "tel")}
										<div class="flex flex-col gap-1">
											<label class="text-xs font-medium" style="color: var(--fg-muted);">
												"Message"
											</label>
											<textarea
												class="w-full text-sm p-2 rounded resize-y"
												style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default); min-height: 80px;"
												placeholder="Your message..."
												prop:value=move || sms_message.get()
												on:input=move |ev| set_sms_message.set(event_target_value(&ev))
											/>
										</div>
									</div>
								}.into_any(),

								"event" => view! {
									<div class="flex flex-col gap-3">
										{text_field("Event Name", "Team Meeting", ev_summary, set_ev_summary, "text")}
										{text_field("Location", "Conference Room A", ev_location, set_ev_location, "text")}
										{text_field("Start", "", ev_start, set_ev_start, "datetime-local")}
										{text_field("End", "", ev_end, set_ev_end, "datetime-local")}
										<div class="flex flex-col gap-1">
											<label class="text-xs font-medium" style="color: var(--fg-muted);">
												"Description"
											</label>
											<textarea
												class="w-full text-sm p-2 rounded resize-y"
												style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default); min-height: 80px;"
												placeholder="Event description..."
												prop:value=move || ev_desc.get()
												on:input=move |ev| set_ev_desc.set(event_target_value(&ev))
											/>
										</div>
									</div>
								}.into_any(),

								_ => view! {
									<div class="flex flex-col gap-1">
										<textarea
											class="w-full font-mono text-[13px] leading-relaxed p-3 rounded resize-y"
											style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default); min-height: 120px;"
											placeholder="Enter text or URL..."
											spellcheck="false"
											prop:value=move || text_input.get()
											on:input=move |ev| set_text_input.set(event_target_value(&ev))
										/>
									</div>
								}.into_any(),
							}}
						</div>
					</div>

					// ── QR preview ──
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
								} else if payload.get().is_empty() {
									view! {
										<span class="text-sm" style="color: var(--fg-muted);">
											"Fill in the fields to generate a QR code"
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

						// ── Raw payload preview ──
						{move || {
							let p = payload.get();
							if p.is_empty() || mode.get() == "text" {
								return view! { <span /> }.into_any();
							}
							view! {
								<div
									class="px-4 pb-4"
								>
									<details>
										<summary
											class="text-xs cursor-pointer select-none"
											style="color: var(--fg-muted);"
										>
											"Show raw payload"
										</summary>
										<pre
											class="mt-2 font-mono text-xs p-2 rounded overflow-auto whitespace-pre-wrap break-all"
											style="background: var(--page-bg); color: var(--fg-muted); max-height: 120px;"
										>
											{p}
										</pre>
									</details>
								</div>
							}.into_any()
						}}
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
