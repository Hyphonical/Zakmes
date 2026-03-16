use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use leptos::prelude::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "base64",
	name: "Base64 Encode / Decode",
	description: "Encode and decode Base64 strings",
	icon: icondata::OcKeySm,
	category: Category::Encoding,
	keywords: &["base64", "encode", "decode", "binary"],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

pub fn encode(input: &[u8]) -> String {
	STANDARD.encode(input)
}

pub fn decode(input: &str) -> Result<String, String> {
	STANDARD
		.decode(input.trim())
		.map_err(|e| format!("Invalid Base64: {e}"))
		.and_then(|bytes| String::from_utf8(bytes).map_err(|e| format!("Not valid UTF-8: {e}")))
}

// ── UI component ──────────────────────────────────────
#[component]
pub fn Base64Codec() -> impl IntoView {
	let (input, set_input) = use_tool_state("base64_input", String::new());
	let (mode, set_mode) = use_tool_state("base64_mode", "encode".to_string());

	let output = move || {
		let text = input.get();
		if text.is_empty() {
			return String::new();
		}
		match mode.get().as_str() {
			"encode" => encode(text.as_bytes()),
			"decode" => decode(&text).unwrap_or_else(|e| e),
			_ => String::new(),
		}
	};

	view! {
		<ToolLayout meta=&META>
			<SegmentedControl
				options=vec![("encode", "Encode"), ("decode", "Decode")]
				value=mode
				set_value=set_mode
			/>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-4">
				<InputPanel
					label="Input"
					placeholder="Type or paste here..."
					value=input
					set_value=set_input
				/>
				<OutputPanel label="Output" value=Signal::derive(output)>
					<CopyButton value=Signal::derive(output) />
				</OutputPanel>
			</div>
		</ToolLayout>
	}
}
