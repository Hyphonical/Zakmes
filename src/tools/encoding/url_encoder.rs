use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "url",
	name: "URL Encoder / Decoder",
	description: "Encode and decode URL components",
	icon: icondata::OcLinkSm,
	category: Category::Encoding,
	keywords: &["url", "encode", "decode", "percent", "uri", "query"],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ────────────────────────────────────────

pub fn url_encode(input: &str) -> String {
	urlencoding::encode(input).into_owned()
}

pub fn url_decode(input: &str) -> Result<String, String> {
	urlencoding::decode(input)
		.map(|s| s.into_owned())
		.map_err(|e| format!("Invalid URL encoding: {e}"))
}

// ── UI ────────────────────────────────────────────────

#[component]
pub fn UrlEncoder() -> impl IntoView {
	let (input, set_input) = use_tool_state("url_input", String::new());
	let (mode, set_mode) = use_tool_state("url_mode", "encode".to_string());

	let output = move || {
		let text = input.get();
		if text.is_empty() {
			return String::new();
		}
		match mode.get().as_str() {
			"encode" => url_encode(&text),
			"decode" => url_decode(&text).unwrap_or_else(|e| e),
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
