use leptos::prelude::*;
use leptos_icons::Icon;

use crate::components::{CopyButton, InputPanel, OutputPanel, SegmentedControl, ToolLayout};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "serialization-converter",
	name: "Data Converter",
	description: "Convert between JSON, YAML, and TOML formats",
	icon: icondata::OcArrowSwitchSm,
	category: Category::Data,
	keywords: &[
		"json",
		"yaml",
		"toml",
		"convert",
		"serialize",
		"deserialize",
		"format",
		"transform",
		"config",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SerFormat {
	Json,
	Yaml,
	Toml,
}

impl SerFormat {
	pub fn from_key(key: &str) -> Self {
		match key {
			"yaml" => Self::Yaml,
			"toml" => Self::Toml,
			_ => Self::Json,
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			Self::Json => "JSON",
			Self::Yaml => "YAML",
			Self::Toml => "TOML",
		}
	}
}

/// Parse any supported format into a `serde_json::Value` IR.
fn parse_to_ir(input: &str, format: SerFormat) -> Result<serde_json::Value, String> {
	match format {
		SerFormat::Json => serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}")),
		SerFormat::Yaml => serde_yml::from_str(input).map_err(|e| format!("Invalid YAML: {e}")),
		SerFormat::Toml => toml::from_str(input).map_err(|e| format!("Invalid TOML: {e}")),
	}
}

/// Serialize a `serde_json::Value` IR into any supported format.
fn serialize_from_ir(ir: &serde_json::Value, format: SerFormat) -> Result<String, String> {
	match format {
		SerFormat::Json => serde_json::to_string_pretty(ir).map_err(|e| format!("JSON error: {e}")),
		SerFormat::Yaml => {
			let s = serde_yml::to_string(ir).map_err(|e| format!("YAML error: {e}"))?;
			// serde_yml appends trailing newlines; trim for clean output
			Ok(s.trim_end().to_string())
		}
		SerFormat::Toml => {
			if !ir.is_object() {
				return Err("TOML requires the root value to be an object/table. \
					 Arrays and primitives are not valid TOML documents."
					.into());
			}
			toml::to_string_pretty(ir).map_err(|e| format!("TOML error: {e}"))
		}
	}
}

/// The main public conversion function.
/// Takes raw input text, a source format, and a target format.
pub fn convert(input: &str, from: SerFormat, to: SerFormat) -> Result<String, String> {
	if input.trim().is_empty() {
		return Ok(String::new());
	}
	if from == to {
		return Err(format!(
			"Input and output are both {}. Select different formats.",
			from.label()
		));
	}

	let ir = parse_to_ir(input, from)?;
	serialize_from_ir(&ir, to)
}

// ── UI ─────────────────────────────────────────────────

const FORMAT_OPTIONS: &[(&str, &str)] = &[("json", "JSON"), ("yaml", "YAML"), ("toml", "TOML")];

#[component]
pub fn SerializationConverter() -> impl IntoView {
	// Input text: regular signal (not persisted — can be huge)
	let (input, set_input) = signal(String::new());

	// Format selectors: persisted (tiny strings, safe for URL/localStorage)
	let (from_fmt, set_from_fmt) = use_tool_state("serde_from", "json".to_string());
	let (to_fmt, set_to_fmt) = use_tool_state("serde_to", "yaml".to_string());

	// Swap button handler
	let swap = move |_| {
		let f = from_fmt.get_untracked();
		let t = to_fmt.get_untracked();
		set_from_fmt.set(t);
		set_to_fmt.set(f);
	};

	// Reactive output — only recalculates when input/from/to actually change
	let output = Memo::new(move |_| {
		let from = SerFormat::from_key(&from_fmt.get());
		let to = SerFormat::from_key(&to_fmt.get());
		match convert(&input.get(), from, to) {
			Ok(s) => s,
			Err(e) => e,
		}
	});
	let output_signal = Signal::from(output);

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── Format selector row ──
				<div class="grid grid-cols-1 md:grid-cols-[1fr_auto_1fr] gap-3 items-end">
					<div class="flex flex-col gap-1">
						<span class="text-xs font-medium" style="color: var(--fg-muted);">
							"From"
						</span>
						<SegmentedControl
							options=FORMAT_OPTIONS.to_vec()
							value=from_fmt
							set_value=set_from_fmt
						/>
					</div>
					<button
						class="btn-base btn-invisible btn-sm"
						on:click=swap
						title="Swap formats"
					>
						<Icon icon=icondata::OcArrowSwitchSm />
					</button>
					<div class="flex flex-col gap-1">
						<span class="text-xs font-medium" style="color: var(--fg-muted);">
							"To"
						</span>
						<SegmentedControl
							options=FORMAT_OPTIONS.to_vec()
							value=to_fmt
							set_value=set_to_fmt
						/>
					</div>
				</div>

				// ── I/O panels ──
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
					<InputPanel
						label="Input"
						placeholder="Paste JSON, YAML, or TOML here..."
						value=input
						set_value=set_input
					/>
					<OutputPanel label="Output" value=output_signal>
						<CopyButton value=output_signal />
					</OutputPanel>
				</div>
			</div>
		</ToolLayout>
	}
}
