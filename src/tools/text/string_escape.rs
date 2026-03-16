use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "string-escape",
	name: "String Escape / Unescape",
	description: "Escape or unescape characters for JSON, HTML, and URLs",
	icon: icondata::OcCodeSm,
	category: Category::Text,
	keywords: &[
		"escape", "unescape", "json", "html", "url", "encode", "decode", "string",
	],
	connectivity: Connectivity::Offline,
};

#[component]
pub fn StringEscape() -> impl IntoView {
	let (input, set_input) = use_tool_state("escape_input", String::new());
	let (format, set_format) = use_tool_state("escape_fmt", "json".to_string());
	let (action, set_action) = use_tool_state("escape_action", "escape".to_string());

	let output = Signal::derive(move || {
		let text = input.get();
		if text.is_empty() {
			return String::new();
		}

		match (format.get().as_str(), action.get().as_str()) {
			("json", "escape") => {
				let escaped = serde_json::to_string(&text).unwrap_or_default();
				// Remove the surrounding quotes serde_json adds
				let len = escaped.len();
				if len >= 2 {
					escaped[1..len - 1].to_string()
				} else {
					escaped
				}
			}
			("json", "unescape") => {
				let quoted = format!("\"{}\"", text);
				serde_json::from_str(&quoted)
					.unwrap_or_else(|_| "Error: Invalid JSON escape sequence".to_string())
			}
			("html", "escape") => html_escape::encode_text(&text).into_owned(),
			("html", "unescape") => html_escape::decode_html_entities(&text).into_owned(),
			("url", "escape") => urlencoding::encode(&text).into_owned(),
			("url", "unescape") => urlencoding::decode(&text)
				.map(|s| s.into_owned())
				.unwrap_or_else(|_| "Error: Invalid URL encoding".to_string()),
			_ => String::new(),
		}
	});

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-wrap items-center gap-4 mb-4">
				<SegmentedControl
					options=vec![("json", "JSON"), ("html", "HTML"), ("url", "URL")]
					value=format
					set_value=set_format
				/>
				<SegmentedControl
					options=vec![("escape", "Escape"), ("unescape", "Unescape")]
					value=action
					set_value=set_action
				/>
			</div>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<InputPanel
					label="Input"
					placeholder="Paste text here..."
					value=input
					set_value=set_input
				/>
				<OutputPanel label="Output" value=output>
					<CopyButton value=output />
				</OutputPanel>
			</div>
		</ToolLayout>
	}
}
