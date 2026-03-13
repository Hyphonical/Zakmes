use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "analyzer",
    name: "Text Analyzer",
    description: "Count characters, words, lines, and sentences in any text",
    icon: "📊",
    category: Category::Text,
    keywords: &["text", "count", "words", "characters", "lines", "sentences"],
};

// ── Pure logic ────────────────────────────────────────────

pub struct TextStats {
    pub characters: usize,
    pub characters_no_spaces: usize,
    pub words: usize,
    pub lines: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    pub bytes: usize,
}

pub fn analyze(input: &str) -> TextStats {
    let characters = input.chars().count();
    let characters_no_spaces = input.chars().filter(|c| !c.is_whitespace()).count();
    let words = input.split_whitespace().count();
    let lines = if input.is_empty() { 0 } else { input.lines().count() };
    let sentences = input.chars().filter(|c| matches!(c, '.' | '!' | '?')).count();
    let paragraphs = if input.is_empty() {
        0
    } else {
        input.split("\n\n").filter(|p| !p.trim().is_empty()).count()
    };
    let bytes = input.len();

    TextStats {
        characters,
        characters_no_spaces,
        words,
        lines,
        sentences,
        paragraphs,
        bytes,
    }
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn TextAnalyzer() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    let stats = move || analyze(&input.get());

    view! {
        <ToolLayout
            category=META.category.label()
            category_slug=META.category.slug()
            name=META.name
            description=META.description
        >
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <InputPanel label="Input" placeholder="Type or paste text here..." value=input set_value=set_input />

                <div class="panel">
                    <div class="panel-header">
                        <span>"Statistics"</span>
                    </div>
                    <div class="p-4 grid grid-cols-2 gap-4" style="background: var(--page-bg-inset);">
                        {move || {
                            let s = stats();
                            let items = vec![
                                ("Characters", s.characters),
                                ("No spaces", s.characters_no_spaces),
                                ("Words", s.words),
                                ("Lines", s.lines),
                                ("Sentences", s.sentences),
                                ("Paragraphs", s.paragraphs),
                                ("Bytes", s.bytes),
                            ];
                            items
                                .into_iter()
                                .map(|(label, value)| {
                                    view! {
                                        <div>
                                            <div class="text-[12px] font-medium" style="color: var(--fg-muted);">
                                                {label}
                                            </div>
                                            <div class="text-[24px] font-semibold tracking-tight" style="color: var(--fg-default);">
                                                {value.to_string()}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect::<Vec<_>>()
                        }}
                    </div>
                </div>
            </div>
        </ToolLayout>
    }
}