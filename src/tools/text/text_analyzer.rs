use leptos::prelude::*;

use crate::components::{InputPanel, ToolLayout};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "text-analyzer",
	name: "Text Analyzer",
	description: "Character, word, line, and byte counts",
	icon: icondata::OcNoteSm,
	category: Category::Text,
	keywords: &["text", "count", "words", "characters", "lines", "bytes"],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

struct TextStats {
	characters: usize,
	words: usize,
	lines: usize,
	sentences: usize,
	bytes: usize,
}

fn analyze(input: &str) -> TextStats {
	TextStats {
		characters: input.chars().count(),
		words: input.split_whitespace().count(),
		lines: if input.is_empty() {
			0
		} else {
			input.lines().count()
		},
		sentences: input
			.chars()
			.filter(|c| matches!(c, '.' | '!' | '?'))
			.count(),
		bytes: input.len(),
	}
}

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn TextAnalyzer() -> impl IntoView {
	let (input, set_input) = use_tool_state("text_analyzer_input", String::new());

	let stats = move || analyze(&input.get());

	view! {
		<ToolLayout meta=&META>
			<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
				<InputPanel
					label="Input"
					placeholder="Type or paste text to analyze..."
					value=input
					set_value=set_input
				/>
				<div class="panel">
					<div class="panel-header">
						<span>"Statistics"</span>
					</div>
					<div class="grid grid-cols-2 sm:grid-cols-3 gap-3 p-4">
						<StatBox label="Characters" value=move || stats().characters />
						<StatBox label="Words" value=move || stats().words />
						<StatBox label="Lines" value=move || stats().lines />
						<StatBox label="Sentences" value=move || stats().sentences />
						<StatBox label="Bytes" value=move || stats().bytes />
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}

#[component]
fn StatBox(label: &'static str, value: impl Fn() -> usize + Send + 'static) -> impl IntoView {
	view! {
		<div class="stat-box">
			<div
				class="text-2xl font-bold tabular-nums"
				style="color: var(--fg-default);"
			>
				{move || value().to_string()}
			</div>
			<div class="text-xs mt-1" style="color: var(--fg-muted);">
				{label}
			</div>
		</div>
	}
}
