use crate::components::*;
use crate::registry::*;
use leptos::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "color",
	name: "Color Converter",
	description: "Convert colors between HEX, RGB, HSL, and HSV",
	icon: icondata::OcPaintbrushSm, // change if needed
	category: Category::Web,
	keywords: &["color", "hex", "rgb", "hsl", "hsv", "convert", "picker"],
};

// ── Color types ───────────────────────────────────────

#[derive(Clone, Copy)]
struct Rgb {
	r: u8,
	g: u8,
	b: u8,
}

#[derive(Clone, Copy)]
struct Hsl {
	h: f64,
	s: f64,
	l: f64,
}

#[derive(Clone, Copy)]
struct Hsv {
	h: f64,
	s: f64,
	v: f64,
}

// ── Conversions ───────────────────────────────────────

fn hex_to_rgb(hex: &str) -> Option<Rgb> {
	let hex = hex.trim_start_matches('#');
	if hex.len() != 6 {
		return None;
	}
	let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
	let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
	let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
	Some(Rgb { r, g, b })
}

fn rgb_to_hex(c: Rgb) -> String {
	format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn rgb_to_hsl(c: Rgb) -> Hsl {
	let r = c.r as f64 / 255.0;
	let g = c.g as f64 / 255.0;
	let b = c.b as f64 / 255.0;

	let max = r.max(g).max(b);
	let min = r.min(g).min(b);
	let delta = max - min;

	let l = (max + min) / 2.0;

	if delta == 0.0 {
		return Hsl { h: 0.0, s: 0.0, l };
	}

	let s = if l < 0.5 {
		delta / (max + min)
	} else {
		delta / (2.0 - max - min)
	};

	let h = if max == r {
		((g - b) / delta) % 6.0
	} else if max == g {
		(b - r) / delta + 2.0
	} else {
		(r - g) / delta + 4.0
	};

	let h = (h * 60.0 + 360.0) % 360.0;

	Hsl { h, s, l }
}

fn rgb_to_hsv(c: Rgb) -> Hsv {
	let r = c.r as f64 / 255.0;
	let g = c.g as f64 / 255.0;
	let b = c.b as f64 / 255.0;

	let max = r.max(g).max(b);
	let min = r.min(g).min(b);
	let delta = max - min;

	let v = max;

	if delta == 0.0 {
		return Hsv { h: 0.0, s: 0.0, v };
	}

	let s = delta / max;

	let h = if max == r {
		((g - b) / delta) % 6.0
	} else if max == g {
		(b - r) / delta + 2.0
	} else {
		(r - g) / delta + 4.0
	};

	let h = (h * 60.0 + 360.0) % 360.0;

	Hsv { h, s, v }
}

fn format_rgb(c: Rgb) -> String {
	format!("rgb({}, {}, {})", c.r, c.g, c.b)
}

fn format_hsl(hsl: Hsl) -> String {
	format!(
		"hsl({:.0}, {:.1}%, {:.1}%)",
		hsl.h,
		hsl.s * 100.0,
		hsl.l * 100.0
	)
}

fn format_hsv(hsv: Hsv) -> String {
	format!(
		"hsv({:.0}, {:.1}%, {:.1}%)",
		hsv.h,
		hsv.s * 100.0,
		hsv.v * 100.0
	)
}

// ── UI ────────────────────────────────────────────────

#[component]
pub fn ColorConverter() -> impl IntoView {
	let (hex_input, set_hex_input) = signal("#3b82f6".to_string());

	let rgb = move || hex_to_rgb(&hex_input.get());

	let hex_out = Signal::derive(move || {
		rgb()
			.map(rgb_to_hex)
			.unwrap_or_else(|| "Invalid hex".to_string())
	});
	let rgb_out = Signal::derive(move || rgb().map(format_rgb).unwrap_or_default());
	let hsl_out =
		Signal::derive(move || rgb().map(|c| format_hsl(rgb_to_hsl(c))).unwrap_or_default());
	let hsv_out =
		Signal::derive(move || rgb().map(|c| format_hsv(rgb_to_hsv(c))).unwrap_or_default());

	view! {
		<ToolLayout meta=&META>
			<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
				// Left: input + preview
				<div class="flex flex-col gap-4">
					<div class="panel">
						<div class="panel-header">
							<span>"Color"</span>
						</div>
						<div class="p-4 flex flex-col gap-4">
							// Preview swatch
							<div
								class="rounded-md"
								style=move || format!(
									"height: 120px; background: {}; border: 1px solid var(--border-default);",
									hex_input.get()
								)
							/>
							// Hex input with native color picker
							<div class="flex items-center gap-3">
								<input
									type="color"
									class="w-10 h-10 rounded cursor-pointer"
									style="border: 1px solid var(--border-default); padding: 2px;"
									prop:value=move || hex_input.get()
									on:input=move |ev| set_hex_input.set(event_target_value(&ev))
								/>
								<input
									class="input-primer font-mono flex-1"
									type="text"
									placeholder="#000000"
									prop:value=move || hex_input.get()
									on:input=move |ev| set_hex_input.set(event_target_value(&ev))
								/>
							</div>
						</div>
					</div>
				</div>

				// Right: output formats
				<div class="flex flex-col gap-4">
					<ColorOutput label="HEX" value=hex_out />
					<ColorOutput label="RGB" value=rgb_out />
					<ColorOutput label="HSL" value=hsl_out />
					<ColorOutput label="HSV" value=hsv_out />
				</div>
			</div>
		</ToolLayout>
	}
}

#[component]
fn ColorOutput(label: &'static str, value: Signal<String>) -> impl IntoView {
	view! {
		<div class="panel">
			<div class="panel-header">
				<span>{label}</span>
				<CopyButton value=value />
			</div>
			<div
				class="font-mono text-[13px] p-3"
				style="background: var(--page-bg); color: var(--fg-default);"
			>
				{move || {
					let v = value.get();
					if v.is_empty() { "\u{00a0}".to_string() } else { v }
				}}
			</div>
		</div>
	}
}
