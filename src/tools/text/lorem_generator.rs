use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "lorem",
	name: "Lorem Ipsum Generator",
	description: "Generate placeholder text in various formats",
	icon: icondata::OcTypographySm,
	category: Category::Text,
	keywords: &["lorem", "ipsum", "placeholder", "dummy", "text", "generate"],
	connectivity: Connectivity::Offline,
};

fn generate_paragraphs(count: usize) -> String {
	(0..count)
		.map(|_| lipsum::lipsum(80))
		.collect::<Vec<_>>()
		.join("\n\n")
}

fn generate_sentences(count: usize) -> String {
	let text = lipsum::lipsum(count * 12);
	let words: Vec<&str> = text.split_whitespace().collect();
	words
		.chunks(12)
		.take(count)
		.map(|chunk: &[&str]| {
			let mut s = chunk.join(" ");
			if !s.ends_with('.') {
				s.push('.');
			}
			let mut chars = s.chars();
			match chars.next() {
				Some(c) => {
					let upper: String = c.to_uppercase().collect();
					format!("{}{}", upper, chars.as_str())
				}
				None => s,
			}
		})
		.collect::<Vec<_>>()
		.join(" ")
}

fn generate_words(count: usize) -> String {
	lipsum::lipsum(count)
}

#[component]
pub fn LoremGenerator() -> impl IntoView {
	let (mode, set_mode) = use_tool_state("lorem_mode", "paragraphs".to_string());
	let (count, set_count) = use_tool_state("lorem_count", 3usize);

	let output = Signal::derive(move || {
		let c = count.get();
		if c == 0 {
			return String::new();
		}
		match mode.get().as_str() {
			"paragraphs" => generate_paragraphs(c),
			"sentences" => generate_sentences(c),
			"words" => generate_words(c),
			_ => String::new(),
		}
	});

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-wrap items-center gap-3 mb-4">
				<SegmentedControl
					options=vec![
						("paragraphs", "Paragraphs"),
						("sentences", "Sentences"),
						("words", "Words"),
					]
					value=mode
					set_value=set_mode
				/>
				<div class="flex items-center gap-2">
					<label class="text-sm" style="color: var(--fg-muted);">"Count:"</label>
					<input
						class="input-primer font-mono"
						type="number"
						min="1"
						max="100"
						style="width: 80px;"
						prop:value=move || count.get().to_string()
						on:input=move |ev| {
							if let Ok(n) = event_target_value(&ev).parse::<usize>() {
								set_count.set(n.min(100));
							}
						}
					/>
				</div>
			</div>
			<OutputPanel label="Output" value=output>
				<CopyButton value=output />
			</OutputPanel>
		</ToolLayout>
	}
}
