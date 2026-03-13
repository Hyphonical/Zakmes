use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "hash",
    name: "Hash Generator",
    description: "Generate MD5, SHA-256, SHA-512, and BLAKE3 hashes from text",
    icon: "🔐",
    category: Category::Data,
    keywords: &["hash", "md5", "sha256", "sha512", "blake3", "checksum", "digest"],
};

// ── Pure logic ────────────────────────────────────────────

pub fn hash_md5(input: &[u8]) -> String {
    use md5::Digest;
    format!("{:x}", md5::Md5::digest(input))
}

pub fn hash_sha256(input: &[u8]) -> String {
    use sha2::{Sha256, Digest};
    format!("{:x}", Sha256::digest(input))
}

pub fn hash_sha512(input: &[u8]) -> String {
    use sha2::{Sha512, Digest};
    format!("{:x}", Sha512::digest(input))
}

pub fn hash_blake3(input: &[u8]) -> String {
    blake3::hash(input).to_hex().to_string()
}

pub fn hash_all(input: &[u8]) -> Vec<(&'static str, String)> {
    vec![
        ("MD5", hash_md5(input)),
        ("SHA-256", hash_sha256(input)),
        ("SHA-512", hash_sha512(input)),
        ("BLAKE3", hash_blake3(input)),
    ]
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn HashGenerator() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    view! {
        <ToolLayout
            category=META.category.label()
            category_slug=META.category.slug()
            name=META.name
            description=META.description
        >
            <InputPanel label="Input" placeholder="Type or paste text to hash..." value=input set_value=set_input />

            <div class="mt-4 flex flex-col gap-3">
                {move || {
                    let text = input.get();
                    if text.is_empty() {
                        return Vec::new();
                    }
                    hash_all(text.as_bytes())
                        .into_iter()
                        .map(|(algo, hash)| {
                            let hash_signal = Signal::derive({
                                let hash = hash.clone();
                                move || hash.clone()
                            });
                            view! {
                                <div class="panel">
                                    <div class="panel-header">
                                        <span>{algo}</span>
                                        <CopyButton value=hash_signal />
                                    </div>
                                    <div
                                        class="font-mono text-[13px] p-3 break-all"
                                        style="background: var(--page-bg-inset); color: var(--fg-default);"
                                    >
                                        {hash}
                                    </div>
                                </div>
                            }
                        })
                        .collect::<Vec<_>>()
                }}
            </div>
        </ToolLayout>
    }
}