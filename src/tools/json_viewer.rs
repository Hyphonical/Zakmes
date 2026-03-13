use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
	id: "json",
	name: "JSON Viewer",
	description: "Format, validate, minify, and tree-view JSON data",
	icon: "🔮",
	category: Category::Data,
	keywords: &[
		"json", "format", "validate", "minify", "pretty", "print", "tree",
	],
};

// ── Pure logic ────────────────────────────────────────────

pub fn format_json(input: &str) -> Result<String, String> {
	let value: serde_json::Value =
		serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?;
	serde_json::to_string_pretty(&value).map_err(|e| format!("Formatting error: {e}"))
}

pub fn minify_json(input: &str) -> Result<String, String> {
	let value: serde_json::Value =
		serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?;
	serde_json::to_string(&value).map_err(|e| format!("Minify error: {e}"))
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn JsonViewer() -> impl IntoView {
	let (input, set_input) = signal(String::new());
	let (mode, set_mode) = signal("format".to_string());

	let output = Signal::derive(move || {
		let text = input.get();
		if text.trim().is_empty() {
			return String::new();
		}
		match mode.get().as_str() {
			"minify" => minify_json(&text),
			_ => format_json(&text),
		}
		.unwrap_or_else(|e| e)
	});

	view! {
		<ToolLayout
			category=META.category.label()
			category_slug=META.category.slug()
			name=META.name
			description=META.description
		>
			<SegCtrl
				options=vec![("format", "Format"), ("minify", "Minify")]
				value=mode
				set_value=set_mode
			/>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<InputPanel label="Input" placeholder="Paste JSON here..." value=input set_value=set_input />
				<OutputPanel label="Output" value=output />
			</div>
		</ToolLayout>
	}
}
