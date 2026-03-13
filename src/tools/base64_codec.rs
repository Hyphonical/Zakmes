use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
	id: "base64",
	name: "Base64 Encode / Decode",
	description: "Encode and decode Base64 strings",
	icon: "🔤",
	category: Category::Encoding,
	keywords: &["base64", "encode", "decode", "binary", "ascii"],
};

// ── Pure logic ────────────────────────────────────────────

pub fn encode(input: &[u8]) -> String {
	use base64::{Engine, engine::general_purpose::STANDARD};
	STANDARD.encode(input)
}

pub fn decode(input: &str) -> Result<String, String> {
	use base64::{Engine, engine::general_purpose::STANDARD};
	STANDARD
		.decode(input.trim())
		.map_err(|e| format!("Invalid Base64: {e}"))
		.and_then(|bytes| {
			String::from_utf8(bytes).map_err(|e| format!("Decoded bytes are not valid UTF-8: {e}"))
		})
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn Base64Codec() -> impl IntoView {
	let (input, set_input) = signal(String::new());
	let (mode, set_mode) = signal("encode".to_string());

	let output = Signal::derive(move || {
		let text = input.get();
		if text.is_empty() {
			return String::new();
		}
		match mode.get().as_str() {
			"decode" => decode(&text).unwrap_or_else(|e| e),
			_ => encode(text.as_bytes()),
		}
	});

	view! {
		<ToolLayout
			category=META.category.label()
			category_slug=META.category.slug()
			name=META.name
			description=META.description
		>
			<SegCtrl
				options=vec![("encode", "Encode"), ("decode", "Decode")]
				value=mode
				set_value=set_mode
			/>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<InputPanel label="Input" placeholder="Type or paste here..." value=input set_value=set_input />
				<OutputPanel label="Output" value=output />
			</div>
		</ToolLayout>
	}
}
