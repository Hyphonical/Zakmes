use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "unit-converter",
	name: "Unit Converter",
	description: "Convert between units of length, weight, temperature, data, and more",
	icon: icondata::OcArrowSwitchSm,
	category: Category::Web,
	keywords: &[
		"unit",
		"convert",
		"length",
		"weight",
		"mass",
		"temperature",
		"data",
		"speed",
		"area",
		"volume",
		"time",
		"meter",
		"feet",
		"celsius",
		"fahrenheit",
		"bytes",
		"kilobytes",
		"megabytes",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitCategory {
	Length,
	Weight,
	Temperature,
	DataSize,
	Speed,
	Area,
	Volume,
	Time,
}

impl UnitCategory {
	pub fn all() -> &'static [Self] {
		&[
			Self::Length,
			Self::Weight,
			Self::Temperature,
			Self::DataSize,
			Self::Speed,
			Self::Area,
			Self::Volume,
			Self::Time,
		]
	}

	pub fn key(&self) -> &'static str {
		match self {
			Self::Length => "length",
			Self::Weight => "weight",
			Self::Temperature => "temperature",
			Self::DataSize => "data",
			Self::Speed => "speed",
			Self::Area => "area",
			Self::Volume => "volume",
			Self::Time => "time",
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			Self::Length => "Length",
			Self::Weight => "Weight",
			Self::Temperature => "Temperature",
			Self::DataSize => "Data Size",
			Self::Speed => "Speed",
			Self::Area => "Area",
			Self::Volume => "Volume",
			Self::Time => "Time",
		}
	}

	pub fn from_key(key: &str) -> Self {
		Self::all()
			.iter()
			.find(|c| c.key() == key)
			.copied()
			.unwrap_or(Self::Length)
	}

	pub fn units(&self) -> &'static [Unit] {
		match self {
			Self::Length => &LENGTH_UNITS,
			Self::Weight => &WEIGHT_UNITS,
			Self::Temperature => &TEMP_UNITS,
			Self::DataSize => &DATA_UNITS,
			Self::Speed => &SPEED_UNITS,
			Self::Area => &AREA_UNITS,
			Self::Volume => &VOLUME_UNITS,
			Self::Time => &TIME_UNITS,
		}
	}

	pub fn default_from(&self) -> &'static str {
		self.units()[0].key
	}

	pub fn default_to(&self) -> &'static str {
		let u = self.units();
		if u.len() > 1 { u[1].key } else { u[0].key }
	}
}

#[derive(Clone, Copy)]
pub struct Unit {
	pub key: &'static str,
	pub label: &'static str,
	/// Factor to convert TO the base unit of this category.
	/// For temperature this is unused (special-cased).
	pub factor: f64,
}

// ── Length (base: meter) ───────────────────────────────

static LENGTH_UNITS: [Unit; 11] = [
	Unit {
		key: "mm",
		label: "Millimeter (mm)",
		factor: 0.001,
	},
	Unit {
		key: "cm",
		label: "Centimeter (cm)",
		factor: 0.01,
	},
	Unit {
		key: "m",
		label: "Meter (m)",
		factor: 1.0,
	},
	Unit {
		key: "km",
		label: "Kilometer (km)",
		factor: 1000.0,
	},
	Unit {
		key: "in",
		label: "Inch (in)",
		factor: 0.0254,
	},
	Unit {
		key: "ft",
		label: "Foot (ft)",
		factor: 0.3048,
	},
	Unit {
		key: "yd",
		label: "Yard (yd)",
		factor: 0.9144,
	},
	Unit {
		key: "mi",
		label: "Mile (mi)",
		factor: 1609.344,
	},
	Unit {
		key: "nmi",
		label: "Nautical Mile (nmi)",
		factor: 1852.0,
	},
	Unit {
		key: "um",
		label: "Micrometer (\u{03BC}m)",
		factor: 1e-6,
	},
	Unit {
		key: "nm",
		label: "Nanometer (nm)",
		factor: 1e-9,
	},
];

// ── Weight (base: kilogram) ────────────────────────────

static WEIGHT_UNITS: [Unit; 8] = [
	Unit {
		key: "mg",
		label: "Milligram (mg)",
		factor: 1e-6,
	},
	Unit {
		key: "g",
		label: "Gram (g)",
		factor: 0.001,
	},
	Unit {
		key: "kg",
		label: "Kilogram (kg)",
		factor: 1.0,
	},
	Unit {
		key: "t",
		label: "Metric Ton (t)",
		factor: 1000.0,
	},
	Unit {
		key: "oz",
		label: "Ounce (oz)",
		factor: 0.028_349_523_125,
	},
	Unit {
		key: "lb",
		label: "Pound (lb)",
		factor: 0.453_592_37,
	},
	Unit {
		key: "st",
		label: "Stone (st)",
		factor: 6.350_293_18,
	},
	Unit {
		key: "ust",
		label: "US Ton (short)",
		factor: 907.184_74,
	},
];

// ── Temperature (special — no factor-based conversion) ─

static TEMP_UNITS: [Unit; 3] = [
	Unit {
		key: "c",
		label: "Celsius (\u{00B0}C)",
		factor: 0.0,
	},
	Unit {
		key: "f",
		label: "Fahrenheit (\u{00B0}F)",
		factor: 0.0,
	},
	Unit {
		key: "k",
		label: "Kelvin (K)",
		factor: 0.0,
	},
];

// ── Data Size (base: byte) ────────────────────────────

static DATA_UNITS: [Unit; 9] = [
	Unit {
		key: "b",
		label: "Bit (b)",
		factor: 0.125,
	},
	Unit {
		key: "B",
		label: "Byte (B)",
		factor: 1.0,
	},
	Unit {
		key: "KB",
		label: "Kilobyte (KB)",
		factor: 1024.0,
	},
	Unit {
		key: "MB",
		label: "Megabyte (MB)",
		factor: 1_048_576.0,
	},
	Unit {
		key: "GB",
		label: "Gigabyte (GB)",
		factor: 1_073_741_824.0,
	},
	Unit {
		key: "TB",
		label: "Terabyte (TB)",
		factor: 1_099_511_627_776.0,
	},
	Unit {
		key: "PB",
		label: "Petabyte (PB)",
		factor: 1_125_899_906_842_624.0,
	},
	Unit {
		key: "Kb",
		label: "Kilobit (Kb)",
		factor: 128.0,
	},
	Unit {
		key: "Mb",
		label: "Megabit (Mb)",
		factor: 131_072.0,
	},
];

// ── Speed (base: m/s) ─────────────────────────────────

static SPEED_UNITS: [Unit; 5] = [
	Unit {
		key: "ms",
		label: "Meters/sec (m/s)",
		factor: 1.0,
	},
	Unit {
		key: "kmh",
		label: "Kilometers/hr (km/h)",
		factor: 1.0 / 3.6,
	},
	Unit {
		key: "mph",
		label: "Miles/hr (mph)",
		factor: 0.447_04,
	},
	Unit {
		key: "kn",
		label: "Knots (kn)",
		factor: 1852.0 / 3600.0,
	},
	Unit {
		key: "fts",
		label: "Feet/sec (ft/s)",
		factor: 0.3048,
	},
];

// ── Area (base: m²) ───────────────────────────────────

static AREA_UNITS: [Unit; 7] = [
	Unit {
		key: "mm2",
		label: "mm\u{00B2}",
		factor: 1e-6,
	},
	Unit {
		key: "cm2",
		label: "cm\u{00B2}",
		factor: 1e-4,
	},
	Unit {
		key: "m2",
		label: "m\u{00B2}",
		factor: 1.0,
	},
	Unit {
		key: "km2",
		label: "km\u{00B2}",
		factor: 1e6,
	},
	Unit {
		key: "ha",
		label: "Hectare (ha)",
		factor: 10_000.0,
	},
	Unit {
		key: "ft2",
		label: "ft\u{00B2}",
		factor: 0.092_903_04,
	},
	Unit {
		key: "ac",
		label: "Acre (ac)",
		factor: 4_046.856_422_4,
	},
];

// ── Volume (base: liter) ──────────────────────────────

static VOLUME_UNITS: [Unit; 8] = [
	Unit {
		key: "ml",
		label: "Milliliter (mL)",
		factor: 0.001,
	},
	Unit {
		key: "l",
		label: "Liter (L)",
		factor: 1.0,
	},
	Unit {
		key: "m3",
		label: "Cubic Meter (m\u{00B3})",
		factor: 1000.0,
	},
	Unit {
		key: "gal",
		label: "US Gallon (gal)",
		factor: 3.785_411_784,
	},
	Unit {
		key: "qt",
		label: "US Quart (qt)",
		factor: 0.946_352_946,
	},
	Unit {
		key: "pt",
		label: "US Pint (pt)",
		factor: 0.473_176_473,
	},
	Unit {
		key: "cup",
		label: "US Cup",
		factor: 0.236_588_236_5,
	},
	Unit {
		key: "floz",
		label: "US Fluid Oz (fl oz)",
		factor: 0.029_573_529_562_5,
	},
];

// ── Time (base: second) ───────────────────────────────

static TIME_UNITS: [Unit; 8] = [
	Unit {
		key: "ns",
		label: "Nanosecond (ns)",
		factor: 1e-9,
	},
	Unit {
		key: "us",
		label: "Microsecond (\u{03BC}s)",
		factor: 1e-6,
	},
	Unit {
		key: "ms",
		label: "Millisecond (ms)",
		factor: 0.001,
	},
	Unit {
		key: "s",
		label: "Second (s)",
		factor: 1.0,
	},
	Unit {
		key: "min",
		label: "Minute (min)",
		factor: 60.0,
	},
	Unit {
		key: "hr",
		label: "Hour (hr)",
		factor: 3600.0,
	},
	Unit {
		key: "day",
		label: "Day",
		factor: 86_400.0,
	},
	Unit {
		key: "wk",
		label: "Week",
		factor: 604_800.0,
	},
];

// ── Conversion engine ──────────────────────────────────

pub fn convert_unit(value: f64, from: &str, to: &str, category: UnitCategory) -> Option<f64> {
	if from == to {
		return Some(value);
	}

	// Temperature is special-cased
	if category == UnitCategory::Temperature {
		return Some(convert_temperature(value, from, to));
	}

	let units = category.units();
	let from_u = units.iter().find(|u| u.key == from)?;
	let to_u = units.iter().find(|u| u.key == to)?;

	// value_in_from → base → value_in_to
	let base = value * from_u.factor;
	Some(base / to_u.factor)
}

fn convert_temperature(value: f64, from: &str, to: &str) -> f64 {
	// Normalize to Celsius first
	let celsius = match from {
		"f" => (value - 32.0) * 5.0 / 9.0,
		"k" => value - 273.15,
		_ => value, // "c"
	};
	// Convert from Celsius to target
	match to {
		"f" => celsius * 9.0 / 5.0 + 32.0,
		"k" => celsius + 273.15,
		_ => celsius, // "c"
	}
}

/// Format a floating-point result to a reasonable precision.
pub fn format_result(val: f64) -> String {
	if val == 0.0 {
		return "0".into();
	}
	let abs = val.abs();
	if !(1e-6..1e12).contains(&abs) {
		// Scientific notation for extreme values
		format!("{:.6e}", val)
	} else if (val - val.round()).abs() < 1e-10 {
		// Integer-like
		format!("{}", val as i64)
	} else {
		// Up to 10 decimals, strip trailing zeros
		let s = format!("{:.10}", val);
		let s = s.trim_end_matches('0');
		let s = s.trim_end_matches('.');
		s.to_string()
	}
}

// ═══════════════════════════════════════════════════════
// UI COMPONENT
// ═══════════════════════════════════════════════════════

#[component]
pub fn UnitConverter() -> impl IntoView {
	let (cat_key, set_cat_key) = use_tool_state("unit_cat", "length".to_string());
	let (from_key, set_from_key) = use_tool_state("unit_from", "m".to_string());
	let (to_key, set_to_key) = use_tool_state("unit_to", "ft".to_string());
	let (input_str, set_input_str) = signal("1".to_string());

	// When category changes, reset from/to to sensible defaults
	let set_category = move |key: String| {
		let cat = UnitCategory::from_key(&key);
		set_from_key.set(cat.default_from().to_string());
		set_to_key.set(cat.default_to().to_string());
		set_cat_key.set(key);
	};

	// Swap from/to
	let swap = move |_| {
		let f = from_key.get_untracked();
		let t = to_key.get_untracked();
		set_from_key.set(t);
		set_to_key.set(f);
	};

	let category = move || UnitCategory::from_key(&cat_key.get());

	let result = Memo::new(move |_| {
		let cat = category();
		let val: f64 = input_str.get().parse().unwrap_or(0.0);
		convert_unit(val, &from_key.get(), &to_key.get(), cat)
			.map(format_result)
			.unwrap_or_else(|| "Invalid unit".into())
	});

	let result_signal = Signal::derive(move || result.get());

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── Category pills ──
				<div class="flex flex-wrap gap-2">
					{UnitCategory::all()
						.iter()
						.map(|cat| {
							let key = cat.key();
							let label = cat.label();
							let is_active = move || cat_key.get() == key;
							view! {
								<button
									class=move || {
										if is_active() {
											"btn-base btn-primary btn-sm"
										} else {
											"btn-base btn-default btn-sm"
										}
									}
									on:click={
										let key = key.to_string();
										move |_| set_category(key.clone())
									}
								>
									{label}
								</button>
							}
						})
						.collect::<Vec<_>>()}
				</div>

				// ── Converter panel ──
				<div class="panel">
					<div class="panel-header">
						<span>{move || category().label()}</span>
					</div>
					<div class="p-4 flex flex-col gap-4">

						// Input row
						<div class="grid grid-cols-1 md:grid-cols-[1fr_auto_1fr] gap-3 items-end">
							<div class="flex flex-col gap-1">
								<span class="text-xs font-medium" style="color: var(--fg-muted);">
									"From"
								</span>
								<select
									class="select-primer"
									on:change=move |ev| {
										set_from_key.set(event_target_value(&ev))
									}
								>
									{move || {
										category()
											.units()
											.iter()
											.map(|u| {
												let selected = from_key.get() == u.key;
												view! {
													<option value=u.key selected=selected>
														{u.label}
													</option>
												}
											})
											.collect::<Vec<_>>()
									}}
								</select>
							</div>
							<button
								class="btn-base btn-invisible btn-sm"
								on:click=swap
								title="Swap units"
							>
								<leptos_icons::Icon icon=icondata::OcArrowSwitchSm />
							</button>
							<div class="flex flex-col gap-1">
								<span class="text-xs font-medium" style="color: var(--fg-muted);">
									"To"
								</span>
								<select
									class="select-primer"
									on:change=move |ev| {
										set_to_key.set(event_target_value(&ev))
									}
								>
									{move || {
										category()
											.units()
											.iter()
											.map(|u| {
												let selected = to_key.get() == u.key;
												view! {
													<option value=u.key selected=selected>
														{u.label}
													</option>
												}
											})
											.collect::<Vec<_>>()
									}}
								</select>
							</div>
						</div>

						// Value input
						<div>
							<input
								type="number"
								inputmode="decimal"
								class="w-full font-mono text-lg p-3 rounded"
								style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
								placeholder="Enter a value..."
								prop:value=move || input_str.get()
								on:input=move |ev| {
									set_input_str.set(event_target_value(&ev))
								}
							/>
						</div>

						// Result
						<div
							class="flex items-center justify-between p-4 rounded"
							style="background: var(--page-bg); border: 1px solid var(--border-default);"
						>
							<span
								class="font-mono text-xl font-bold"
								style="color: var(--fg-default);"
							>
								{move || result.get()}
							</span>
							<CopyButton value=result_signal />
						</div>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
