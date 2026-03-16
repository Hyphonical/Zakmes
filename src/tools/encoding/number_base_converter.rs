use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "base-converter",
	name: "Number Base Converter",
	description: "Convert between binary, octal, decimal, and hexadecimal",
	icon: icondata::OcNumberSm,
	category: Category::Encoding,
	keywords: &[
		"binary",
		"octal",
		"decimal",
		"hex",
		"hexadecimal",
		"base",
		"convert",
		"radix",
		"number",
	],
	connectivity: Connectivity::Offline,
};

fn parse_input(input: &str, base: u32) -> Option<u128> {
	let cleaned = input.trim().replace(['_', ' '], "");
	let cleaned = match base {
		2 => cleaned.strip_prefix("0b").unwrap_or(&cleaned),
		8 => cleaned.strip_prefix("0o").unwrap_or(&cleaned),
		16 => cleaned
			.strip_prefix("0x")
			.or_else(|| cleaned.strip_prefix("0X"))
			.unwrap_or(&cleaned),
		_ => &cleaned,
	};
	u128::from_str_radix(cleaned, base).ok()
}

fn to_binary(n: u128) -> String {
	format!("{:b}", n)
}

fn to_binary_grouped(n: u128) -> String {
	let raw = format!("{:b}", n);
	let padded = format!("{:0>width$}", raw, width = raw.len().div_ceil(4) * 4);
	padded
		.as_bytes()
		.chunks(4)
		.map(|c| std::str::from_utf8(c).unwrap())
		.collect::<Vec<_>>()
		.join(" ")
}

fn to_octal(n: u128) -> String {
	format!("{:o}", n)
}

fn to_decimal(n: u128) -> String {
	let raw = n.to_string();
	let mut result = String::new();
	for (i, c) in raw.chars().rev().enumerate() {
		if i > 0 && i % 3 == 0 {
			result.push(',');
		}
		result.push(c);
	}
	result.chars().rev().collect()
}

fn to_hex(n: u128) -> String {
	format!("{:X}", n)
}

#[component]
pub fn NumberBaseConverter() -> impl IntoView {
	let (input, set_input) = use_tool_state("number_input", String::new());
	let (input_base, set_input_base) = use_tool_state("number_input_base", "10".to_string());

	let parsed = move || {
		let text = input.get();
		if text.is_empty() {
			return None;
		}
		let radix: u32 = input_base.get().parse().unwrap_or(10);
		parse_input(&text, radix)
	};

	let bin_out = Signal::derive(move || parsed().map(to_binary_grouped).unwrap_or_default());
	let bin_raw = Signal::derive(move || parsed().map(to_binary).unwrap_or_default());
	let oct_out = Signal::derive(move || parsed().map(to_octal).unwrap_or_default());
	let dec_out = Signal::derive(move || parsed().map(to_decimal).unwrap_or_default());
	let hex_out = Signal::derive(move || parsed().map(to_hex).unwrap_or_default());

	let is_error = move || {
		let text = input.get();
		!text.is_empty() && parsed().is_none()
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-wrap items-end gap-4 mb-4">
				<div class="flex-1" style="min-width: 200px;">
					<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">
						"Input"
					</label>
					<input
						class="input-primer font-mono"
						type="text"
						placeholder="Enter a number..."
						prop:value=move || input.get()
						on:input=move |ev| set_input.set(event_target_value(&ev))
						style=move || {
							if is_error() {
								"border-color: var(--danger-fg);"
							} else {
								""
							}
						}
					/>
				</div>
				<div>
					<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">
						"Input base"
					</label>
					<SegmentedControl
						options=vec![("2", "BIN"), ("8", "OCT"), ("10", "DEC"), ("16", "HEX")]
						value=input_base
						set_value=set_input_base
					/>
				</div>
			</div>

			{move || {
				if is_error() {
					Some(view! {
						<div
							class="text-sm mb-4 px-3 py-2 rounded-md"
							style="color: var(--danger-fg); background: var(--danger-subtle);"
						>
							"Invalid number for the selected base."
						</div>
					})
				} else {
					None
				}
			}}

			<div class="panel">
				<div class="panel-header">
					<span>"Conversions"</span>
				</div>
				<ValueRow label="Binary" prefix="0b" value=bin_out copy_value=bin_raw label_width="70px" />
				<ValueRow label="Octal" prefix="0o" value=Signal::derive(move || oct_out.get()) copy_value=oct_out label_width="70px" />
				<ValueRow label="Decimal" value=Signal::derive(move || dec_out.get()) copy_value=Signal::derive(move || parsed().map(|n| n.to_string()).unwrap_or_default()) label_width="70px" />
				<ValueRow label="Hex" prefix="0x" value=Signal::derive(move || hex_out.get()) copy_value=hex_out label_width="70px" />
			</div>
		</ToolLayout>
	}
}
