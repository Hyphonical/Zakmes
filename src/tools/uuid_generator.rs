use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "uuid",
    name: "UUID Generator",
    description: "Generate UUIDv4 (random) and UUIDv7 (time-ordered) identifiers",
    icon: "🆔",
    category: Category::Data,
    keywords: &["uuid", "guid", "unique", "id", "v4", "v7", "random"],
};

// ── Pure logic ────────────────────────────────────────────

pub fn generate_v4(count: usize) -> Vec<String> {
    (0..count).map(|_| uuid::Uuid::new_v4().to_string()).collect()
}

pub fn generate_v7(count: usize) -> Vec<String> {
    (0..count).map(|_| uuid::Uuid::now_v7().to_string()).collect()
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn UuidGenerator() -> impl IntoView {
    let (version, set_version) = signal("v4".to_string());
    let (count, set_count) = signal("5".to_string());
    let (trigger, set_trigger) = signal(0u32);

    let output = Signal::derive(move || {
        trigger.get(); // re-run when regenerate is clicked
        let n = count.get().parse::<usize>().unwrap_or(5).min(100).max(1);
        let uuids = match version.get().as_str() {
            "v7" => generate_v7(n),
            _ => generate_v4(n),
        };
        uuids.join("\n")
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
                    options=vec![("v4", "UUID v4"), ("v7", "UUID v7")]
                    value=version
                    set_value=set_version
                />
                <NumberInput
                    label="Count"
                    value=count
                    set_value=set_count
                    min="1"
                    max="100"
                />
                <button
                    class="btn-base btn-primary"
                    on:click=move |_| set_trigger.set(trigger.get() + 1)
                >
                    "🔄 Regenerate"
                </button>
            </div>
            <OutputPanel label="Generated UUIDs" value=output />
        </ToolLayout>
    }
}