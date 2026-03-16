use leptos::prelude::*;

use crate::components::{CopyButton, OutputPanel, SegmentedControl, ToolLayout};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};
use crate::toast::use_toast;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "uuid",
	name: "UUID Generator",
	description: "Generate random UUIDs (v4 and v7)",
	icon: icondata::OcIdBadgeSm,
	category: Category::Data,
	keywords: &["uuid", "guid", "random", "unique", "v4", "v7"],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

fn generate_v4() -> String {
	uuid::Uuid::new_v4().to_string()
}

fn generate_v7() -> String {
	uuid::Uuid::now_v7().to_string()
}

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn UuidGenerator() -> impl IntoView {
	let toast = use_toast();
	let (output, set_output) = use_tool_state("uuid_output", String::new());
	let (version, set_version) = use_tool_state("uuid_version", "v4".to_string());
	let (bulk_count, set_bulk_count) = use_tool_state("uuid_bulk_count", 10usize);

	let generate_one = move || {
		let uuid = match version.get().as_str() {
			"v7" => generate_v7(),
			_ => generate_v4(),
		};
		set_output.set(uuid.clone());
		toast.success("Generated UUID");
	};

	let generate_bulk = move || {
		let count = bulk_count.get();
		let uuids: Vec<String> = (0..count)
			.map(|_| match version.get().as_str() {
				"v7" => generate_v7(),
				_ => generate_v4(),
			})
			.collect();
		set_output.set(uuids.join("\n"));
		toast.success(format!("Generated {} UUIDs", count));
	};

	// Generate one on load
	Effect::new(move |_| {
		if output.get_untracked().is_empty() {
			generate_one();
		}
	});

	let output_signal = Signal::derive(move || output.get());

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-wrap items-center gap-2 mb-4">
				<SegmentedControl
					options=vec![("v4", "UUID v4"), ("v7", "UUID v7")]
					value=version
					set_value=set_version
				/>
				<div class="flex items-center gap-2">
					<label class="text-xs font-medium" style="color: var(--fg-muted);">Bulk:</label>
					<input
						type="number"
						class="input-primer w-20"
						min="1"
						max="100"
						prop:value=move || bulk_count.get().to_string()
						on:input=move |ev| {
							if let Ok(n) = event_target_value(&ev).parse::<usize>()
								&& n > 0 && n <= 100 {
									set_bulk_count.set(n);
								}
						}
					/>
				</div>
				<button
					class="btn-base btn-default"
					on:click=move |_| generate_one()
				>
					"Generate"
				</button>
				<button
					class="btn-base btn-default"
					on:click=move |_| generate_bulk()
				>
					"Bulk"
				</button>
			</div>
			<OutputPanel label="Output" value=output_signal>
				<CopyButton value=output_signal />
			</OutputPanel>
		</ToolLayout>
	}
}
