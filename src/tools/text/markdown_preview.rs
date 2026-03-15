use comrak::{Options, markdown_to_html};
use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "markdown-preview",
	name: "Markdown Preview",
	description: "Render Markdown with full GitHub Flavored Markdown support",
	icon: icondata::OcMarkdownSm,
	category: Category::Text,
	keywords: &[
		"markdown",
		"preview",
		"render",
		"gfm",
		"github",
		"table",
		"strikethrough",
		"tasklist",
		"heading",
	],
};

// ── Pure Rust ──────────────────────────────────────────

pub fn render_markdown(input: &str) -> String {
	if input.trim().is_empty() {
		return String::new();
	}

	let mut options = Options::default();

	// GFM extensions
	options.extension.strikethrough = true;
	options.extension.table = true;
	options.extension.autolink = true;
	options.extension.tasklist = true;
	options.extension.footnotes = true;
	options.extension.description_lists = true;
	options.extension.superscript = true;

	// Render options
	options.render.r#unsafe = false; // XSS protection: strip raw HTML
	options.render.github_pre_lang = true;
	options.render.hardbreaks = false;

	markdown_to_html(input, &options)
}

// ── UI Component ─────────────────────────────────────────

const EXAMPLE: &str = r#"## Hello, Zakmes!

This is a **Markdown preview** with full *GFM* support.

### Features

- [x] Tables
- [x] ~~Strikethrough~~
- [x] Task lists
- [x] Autolinks: https://github.com
- [x] Footnotes[^1]
- [ ] LaTeX (not yet!)

### Table

| Tool | Category | Status |
|------|----------|--------|
| Markdown Preview | Text | Done |
| Image Optimizer | Media | Done |
| Docker Compose | DevOps | Done |

### Code

```rust
fn main() {
    println!("Hello from Zakmes!");
}
```

> Zakmes, your all-in-one toolbox for developers and makers.

[^1]: Footnotes work too!
"#;

#[component]
pub fn MarkdownPreview() -> impl IntoView {
	let (input, set_input) = signal(String::new());

	let html = Memo::new(move |_| render_markdown(&input.get()));

	let load_example = move |_| {
		set_input.set(EXAMPLE.to_string());
	};

	let output_signal = Signal::derive(move || html.get());

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">

					// ── Editor ──
					<div class="panel">
						<div class="panel-header">
							<span>"Markdown"</span>
							<div class="flex gap-1">
								<button
									class="btn-base btn-default btn-sm"
									on:click=load_example
								>
									"Example"
								</button>
								<button
									class="btn-base btn-invisible btn-sm"
									on:click=move |_| set_input.set(String::new())
									title="Clear"
								>
									<leptos_icons::Icon icon=icondata::OcXSm />
								</button>
							</div>
						</div>
						<textarea
							class="w-full font-mono text-[13px] leading-relaxed p-3 outline-none resize-y"
							style="flex: 1; min-height: 0; background: var(--page-bg); color: var(--fg-default); border: none;"
							placeholder="Type or paste Markdown here..."
							spellcheck="false"
							prop:value=move || input.get()
							on:input=move |ev| set_input.set(event_target_value(&ev))
						/>
					</div>

					// ── Preview ──
					<div class="panel">
						<div class="panel-header">
							<span>"Preview"</span>
							<CopyButton value=output_signal />
						</div>
						<div
							class="markdown-body p-4 overflow-auto"
							style="flex: 1; min-height: 0; background: var(--page-bg);"
							inner_html=move || html.get()
						/>
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
