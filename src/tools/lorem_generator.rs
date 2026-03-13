use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "lorem",
    name: "Lorem Ipsum Generator",
    description: "Generate placeholder text in words, sentences, or paragraphs",
    icon: "📜",
    category: Category::Web,
    keywords: &["lorem", "ipsum", "placeholder", "text", "dummy", "filler"],
};

// ── Pure logic ────────────────────────────────────────────

pub fn generate_words(count: usize) -> String {
    lipsum::lipsum(count)
}

pub fn generate_paragraphs(count: usize) -> String {
    (0..count)
        .map(|_| lipsum::lipsum(50))
        .collect::<Vec<_>>()
        .join("\n\n")
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn LoremGenerator() -> impl IntoView {
    let (mode, set_mode) = signal("paragraphs".to_string());
    let (count, set_count) = signal("3".to_string());
    let (trigger, set_trigger) = signal(0u32);

    let output = Signal::derive(move || {
        trigger.get();
        let n = count.get().parse::<usize>().unwrap_or(3).min(50).max(1);
        match mode.get().as_str() {
            "words" => generate_words(n),
            _ => generate_paragraphs(n),
        }
    });

    view! {
        <ToolLayout
            category=META.category.label()
            category_slug=META.category.slug()
            name=META.name
            description=META.description
        >
            <div class="flex flex-wrap items-end gap-4 mb-4">
                <SegCtrl
                    options=vec![("paragraphs", "Paragraphs"), ("words", "Words")]
                    value=mode
                    set_value=set_mode
                />
                <NumberInput
                    label="Count"
                    value=count
                    set_value=set_count
                    min="1"
                    max="50"
                />
                <button
                    class="btn-base btn-primary"
                    on:click=move |_| set_trigger.set(trigger.get() + 1)
                >
                    "🔄 Regenerate"
                </button>
            </div>
            <OutputPanel label="Generated Text" value=output />
        </ToolLayout>
    }
}