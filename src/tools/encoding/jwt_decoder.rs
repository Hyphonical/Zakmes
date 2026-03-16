use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use leptos::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "jwt",
	name: "JWT Decoder",
	description: "Decode and inspect JSON Web Token header and payload",
	icon: icondata::OcKeySm,
	category: Category::Encoding,
	keywords: &[
		"jwt", "json", "web", "token", "decode", "header", "payload", "claim",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ────────────────────────────────────────

fn decode_part(part: &str) -> Result<String, String> {
	let bytes = URL_SAFE_NO_PAD
		.decode(part.trim())
		.map_err(|e| format!("Base64 error: {e}"))?;
	let json_str = String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {e}"))?;
	// Re-parse and pretty-print
	let value: serde_json::Value =
		serde_json::from_str(&json_str).map_err(|e| format!("JSON error: {e}"))?;
	serde_json::to_string_pretty(&value).map_err(|e| format!("{e}"))
}

struct JwtParts {
	header: Result<String, String>,
	payload: Result<String, String>,
	signature: String,
}

fn decode_jwt(token: &str) -> Option<JwtParts> {
	let parts: Vec<&str> = token.trim().split('.').collect();
	if parts.len() != 3 {
		return None;
	}
	Some(JwtParts {
		header: decode_part(parts[0]),
		payload: decode_part(parts[1]),
		signature: parts[2].to_string(),
	})
}

fn extract_claims_info(payload_json: &str) -> Vec<(&'static str, String)> {
	let mut info = Vec::new();
	if let Ok(value) = serde_json::from_str::<serde_json::Value>(payload_json)
		&& let Some(obj) = value.as_object()
	{
		if let Some(iss) = obj.get("iss").and_then(|v| v.as_str()) {
			info.push(("Issuer", iss.to_string()));
		}
		if let Some(sub) = obj.get("sub").and_then(|v| v.as_str()) {
			info.push(("Subject", sub.to_string()));
		}
		if let Some(aud) = obj.get("aud").and_then(|v| v.as_str()) {
			info.push(("Audience", aud.to_string()));
		}
		if let Some(exp) = obj.get("exp").and_then(|v| v.as_i64()) {
			let date = format_timestamp(exp);
			let expired = is_expired(exp);
			let label = if expired {
				"Expires (EXPIRED)"
			} else {
				"Expires"
			};
			info.push((label, date));
		}
		if let Some(iat) = obj.get("iat").and_then(|v| v.as_i64()) {
			info.push(("Issued At", format_timestamp(iat)));
		}
		if let Some(nbf) = obj.get("nbf").and_then(|v| v.as_i64()) {
			info.push(("Not Before", format_timestamp(nbf)));
		}
	}
	info
}

fn format_timestamp(ts: i64) -> String {
	let date = js_sys::Date::new_0();
	date.set_time((ts * 1000) as f64);
	date.to_iso_string()
		.as_string()
		.unwrap_or_else(|| ts.to_string())
}

fn is_expired(exp: i64) -> bool {
	let now = js_sys::Date::now() / 1000.0;
	(exp as f64) < now
}

// ── UI ────────────────────────────────────────────────

#[component]
pub fn JwtDecoder() -> impl IntoView {
	let (input, set_input) = use_tool_state("jwt_input", String::new());

	let decoded = move || decode_jwt(&input.get());

	let header_out = Signal::derive(move || {
		decoded()
			.map(|d| d.header.unwrap_or_else(|e| e))
			.unwrap_or_default()
	});

	let payload_out = Signal::derive(move || {
		decoded()
			.map(|d| d.payload.unwrap_or_else(|e| e))
			.unwrap_or_default()
	});

	let signature_out = Signal::derive(move || decoded().map(|d| d.signature).unwrap_or_default());

	let claims_info = move || {
		let payload = payload_out.get();
		if payload.is_empty() {
			return Vec::new();
		}
		extract_claims_info(&payload)
	};

	let is_valid_structure = move || {
		let text = input.get();
		!text.is_empty() && text.trim().split('.').count() == 3
	};

	view! {
		<ToolLayout meta=&META>
			<InputPanel
				label="Token"
				placeholder="Paste a JWT here (eyJhbG...)"
				value=input
				set_value=set_input
			/>

			// Status indicator
			{move || {
				let text = input.get();
				if text.is_empty() {
					None
				} else if is_valid_structure() {
					Some(view! {
						<div
							class="text-sm mt-2 mb-4 px-3 py-2 rounded-md"
							style="color: var(--success-fg); background: var(--success-subtle);"
						>
							"Valid JWT structure (3 parts). Signature not verified — that requires the secret."
						</div>
					})
				} else {
					Some(view! {
						<div
							class="text-sm mt-2 mb-4 px-3 py-2 rounded-md"
							style="color: var(--danger-fg); background: var(--danger-subtle);"
						>
							"Invalid JWT — expected three Base64 parts separated by dots."
						</div>
					})
				}
			}}

			// Claims summary
			{move || {
				let info = claims_info();
				if info.is_empty() {
					None
				} else {
					Some(view! {
						<div class="panel mb-4">
							<div class="panel-header">
								<span>"Claims"</span>
							</div>
							<div>
								{info
									.into_iter()
									.map(|(label, value)| {
										let is_expired = label.contains("EXPIRED");
										view! {
											<div
												class="flex items-center gap-3 px-3 py-2"
												style="border-bottom: 1px solid var(--border-default);"
											>
												<span
													class="text-xs font-medium shrink-0"
													style=format!(
														"width: 100px; color: {};",
														if is_expired { "var(--danger-fg)" } else { "var(--fg-muted)" }
													)
												>
													{label}
												</span>
												<span
													class="font-mono text-[13px] break-all"
													style=format!(
														"color: {};",
														if is_expired { "var(--danger-fg)" } else { "var(--fg-default)" }
													)
												>
													{value}
												</span>
											</div>
										}
									})
									.collect::<Vec<_>>()}
							</div>
						</div>
					})
				}
			}}

			// Decoded parts
			<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
				<OutputPanel label="Header" value=header_out>
					<CopyButton value=header_out />
				</OutputPanel>
				<OutputPanel label="Payload" value=payload_out>
					<CopyButton value=payload_out />
				</OutputPanel>
			</div>
			<div class="panel mt-4">
				<div class="panel-header">
					<span>"Signature"</span>
					<CopyButton value=signature_out />
				</div>
				<div
					class="font-mono text-[13px] p-3 break-all"
					style="background: var(--page-bg); color: var(--fg-muted);"
				>
					{move || {
						let v = signature_out.get();
						if v.is_empty() { "\u{00a0}".to_string() } else { v }
					}}
				</div>
			</div>
		</ToolLayout>
	}
}
