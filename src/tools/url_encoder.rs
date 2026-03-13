use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "url",
    name: "URL Encoder / Decoder",
    description: "Encode and decode URL (percent-encoding) strings",
    icon: "🔗",
    category: Category::Encoding,
    keywords: &["url", "percent", "encode", "decode", "uri", "query"],
};

// ── Pure logic ────────────────────────────────────────────

pub fn encode(input: &str) -> String {
    urlencoding::encode(input).into_owned()
}

pub fn decode(input: &str) -> Result<String, String> {
    urlencoding::decode(input)
        .map(|s| s.into_owned())
        .map_err(|e| format!("Invalid URL encoding: {e}"))
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn UrlEncoder() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (mode, set_mode) = signal("encode".to_string());

    let output = Signal::derive(move || {
        let text = input.get();
        if text.is_empty() {
            return String::new();
        }
        match mode.get().as_str() {
            "decode" => decode(&text).unwrap_or_else(|e| e),
            _ => encode(&text),
        }
    });

    view! {
        <ToolLayout
            category=META.category.label()
            category_slug=META.category.slug()
            name=META.name
            description=META.description
        >
            <SegCtrl
                options=vec![("encode", "Encode"), ("decode", "Decode")]
                value=mode
                set_value=set_mode
            />
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <InputPanel label="Input" placeholder="Type or paste here..." value=input set_value=set_input />
                <OutputPanel label="Output" value=output />
            </div>
        </ToolLayout>
    }
}