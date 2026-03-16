use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "case",
	name: "Case Converter",
	description: "Convert text between UPPER, lower, Title, camelCase, snake_case, and more",
	icon: icondata::OcTypographySm,
	category: Category::Text,
	keywords: &[
		"case",
		"upper",
		"lower",
		"title",
		"camel",
		"snake",
		"kebab",
		"pascal",
		"convert",
		"transform",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

fn to_upper(s: &str) -> String {
	s.to_uppercase()
}

fn to_lower(s: &str) -> String {
	s.to_lowercase()
}

fn to_title(s: &str) -> String {
	s.split_whitespace()
		.map(|word| {
			let mut chars = word.chars();
			match chars.next() {
				Some(c) => {
					let upper: String = c.to_uppercase().collect();
					format!("{}{}", upper, chars.as_str().to_lowercase())
				}
				None => String::new(),
			}
		})
		.collect::<Vec<_>>()
		.join(" ")
}

fn to_sentence(s: &str) -> String {
	let lower = s.to_lowercase();
	let mut result = String::with_capacity(lower.len());
	let mut capitalize_next = true;

	for c in lower.chars() {
		if capitalize_next && c.is_alphabetic() {
			result.extend(c.to_uppercase());
			capitalize_next = false;
		} else {
			result.push(c);
			if c == '.' || c == '!' || c == '?' {
				capitalize_next = true;
			}
		}
	}
	result
}

fn to_words(s: &str) -> Vec<String> {
	let mut words = Vec::new();
	let mut current = String::new();

	for c in s.chars() {
		if c == '_' || c == '-' || c == ' ' || c == '\t' {
			if !current.is_empty() {
				words.push(current.clone());
				current.clear();
			}
		} else if c.is_uppercase() && !current.is_empty() {
			words.push(current.clone());
			current.clear();
			current.push(c);
		} else {
			current.push(c);
		}
	}
	if !current.is_empty() {
		words.push(current);
	}
	words
}

fn to_camel(s: &str) -> String {
	let words = to_words(s);
	let mut result = String::new();
	for (i, word) in words.iter().enumerate() {
		if i == 0 {
			result.push_str(&word.to_lowercase());
		} else {
			let mut chars = word.chars();
			if let Some(c) = chars.next() {
				result.extend(c.to_uppercase());
				result.push_str(&chars.as_str().to_lowercase());
			}
		}
	}
	result
}

fn to_pascal(s: &str) -> String {
	to_words(s)
		.iter()
		.map(|word| {
			let mut chars = word.chars();
			match chars.next() {
				Some(c) => {
					let upper: String = c.to_uppercase().collect();
					format!("{}{}", upper, chars.as_str().to_lowercase())
				}
				None => String::new(),
			}
		})
		.collect::<Vec<_>>()
		.join("")
}

fn to_snake(s: &str) -> String {
	to_words(s)
		.iter()
		.map(|w| w.to_lowercase())
		.collect::<Vec<_>>()
		.join("_")
}

fn to_kebab(s: &str) -> String {
	to_words(s)
		.iter()
		.map(|w| w.to_lowercase())
		.collect::<Vec<_>>()
		.join("-")
}

fn to_constant(s: &str) -> String {
	to_words(s)
		.iter()
		.map(|w| w.to_uppercase())
		.collect::<Vec<_>>()
		.join("_")
}

fn to_dot(s: &str) -> String {
	to_words(s)
		.iter()
		.map(|w| w.to_lowercase())
		.collect::<Vec<_>>()
		.join(".")
}

// ── UI ────────────────────────────────────────────────

struct CaseVariant {
	label: &'static str,
	convert: fn(&str) -> String,
}

const VARIANTS: &[CaseVariant] = &[
	CaseVariant {
		label: "UPPERCASE",
		convert: to_upper,
	},
	CaseVariant {
		label: "lowercase",
		convert: to_lower,
	},
	CaseVariant {
		label: "Title Case",
		convert: to_title,
	},
	CaseVariant {
		label: "Sentence case",
		convert: to_sentence,
	},
	CaseVariant {
		label: "camelCase",
		convert: to_camel,
	},
	CaseVariant {
		label: "PascalCase",
		convert: to_pascal,
	},
	CaseVariant {
		label: "snake_case",
		convert: to_snake,
	},
	CaseVariant {
		label: "kebab-case",
		convert: to_kebab,
	},
	CaseVariant {
		label: "CONSTANT_CASE",
		convert: to_constant,
	},
	CaseVariant {
		label: "dot.case",
		convert: to_dot,
	},
];

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn CaseConverter() -> impl IntoView {
	let (input, set_input) = use_tool_state("case_input", String::new());

	view! {
		<ToolLayout meta=&META>
			<InputPanel
				label="Input"
				placeholder="Type or paste text to convert..."
				value=input
				set_value=set_input
			/>
			<div class="panel mt-4">
				<div class="panel-header">
					<span>"Conversions"</span>
				</div>
				<div>
					{VARIANTS
						.iter()
						.map(|variant| {
							let convert = variant.convert;
							let value = Signal::derive(move || {
								let text = input.get();
								if text.is_empty() {
									String::new()
								} else {
									convert(&text)
								}
							});
							view! {
								<ValueRow label=variant.label value=value label_width="120px" />
							}
						})
						.collect::<Vec<_>>()}
				</div>
			</div>
		</ToolLayout>
	}
}
