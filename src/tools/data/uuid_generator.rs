use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;

pub static META: ToolMeta = ToolMeta {
	id: "uuid",
	name: "UUID Generator",
	description: "Generate random UUIDs (v4 and v7)",
	icon: icondata::OcIdBadgeSm,
	category: Category::Data,
	keywords: &["uuid", "guid", "random", "unique", "v4", "v7"],
};

// ── Pure logic ────────────────────────────────────────

fn generate_v4() -> String {
	uuid::Uuid::new_v4().to_string()
}

fn generate_v7() -> String {
	uuid::Uuid::now_v7().to_string()
}

// ── UI ────────────────────────────────────────────────

#[component]
pub fn UuidGenerator() -> impl IntoView {
	let (output, set_output) = use_tool_state("uuid_output", String::new());
	let (version, set_version) = use_tool_state("uuid_version", "v4".to_string());

	let generate_one = move || {
		let uuid = match version.get().as_str() {
			"v7" => generate_v7(),
			_ => generate_v4(),
		};
		set_output.set(uuid);
	};

	let generate_bulk = move || {
		let uuids: Vec<String> = (0..10)
			.map(|_| match version.get().as_str() {
				"v7" => generate_v7(),
				_ => generate_v4(),
			})
			.collect();
		set_output.set(uuids.join("\n"));
	};

	// Generate one on load
	generate_one();

	let output_signal = Signal::derive(move || output.get());

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-wrap items-center gap-2 mb-4">
				<SegmentedControl
					options=vec![("v4", "UUID v4"), ("v7", "UUID v7")]
					value=version
					set_value=set_version
				/>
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
					"Bulk (10)"
				</button>
			</div>
			<OutputPanel label="Output" value=output_signal>
				<CopyButton value=output_signal />
			</OutputPanel>
		</ToolLayout>
	}
}
