use leptos::prelude::*;

use crate::components::{CopyButton, InputPanel, OutputPanel, SegmentedControl, ToolLayout};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "json",
	name: "JSON Viewer",
	description: "Format, validate, and minify JSON",
	icon: icondata::OcCodeSm,
	category: Category::Data,
	keywords: &["json", "format", "pretty", "validate", "minify"],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

fn format_json(input: &str) -> Result<String, String> {
	let value: serde_json::Value =
		serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?;
	serde_json::to_string_pretty(&value).map_err(|e| format!("{e}"))
}

fn minify_json(input: &str) -> Result<String, String> {
	let value: serde_json::Value =
		serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?;
	serde_json::to_string(&value).map_err(|e| format!("{e}"))
}

fn validate_json(input: &str) -> String {
	match serde_json::from_str::<serde_json::Value>(input) {
		Ok(_) => "✓ Valid JSON".to_string(),
		Err(e) => format!("✗ Invalid: {e}"),
	}
}

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn JsonViewer() -> impl IntoView {
	let (input, set_input) = use_tool_state("json_input", String::new());
	let (mode, set_mode) = use_tool_state("json_mode", "format".to_string());

	let output = move || {
		let text = input.get();
		if text.is_empty() {
			return String::new();
		}
		match mode.get().as_str() {
			"format" => format_json(&text).unwrap_or_else(|e| e),
			"minify" => minify_json(&text).unwrap_or_else(|e| e),
			"validate" => validate_json(&text),
			_ => String::new(),
		}
	};

	view! {
		<ToolLayout meta=&META>
			<SegmentedControl
				options=vec![("format", "Format"), ("minify", "Minify"), ("validate", "Validate")]
				value=mode
				set_value=set_mode
			/>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-4">
				<InputPanel
					label="Input"
					placeholder=r#"{"paste": "json here"}"#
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
