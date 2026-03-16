use leptos::prelude::*;
use regex::Regex;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "regex",
	name: "Regex Tester",
	description: "Test regular expressions and extract matches",
	icon: icondata::OcSearchSm,
	category: Category::Text,
	keywords: &["regex", "regular", "expression", "match", "test", "extract"],
	connectivity: Connectivity::Offline,
};

#[component]
pub fn RegexTester() -> impl IntoView {
	let (pattern, set_pattern) = use_tool_state("regex_pat", String::new());
	let (text, set_text) = use_tool_state("regex_text", String::new());

	let regex_result = move || {
		let p = pattern.get();
		if p.is_empty() {
			return Ok(Vec::new());
		}

		match Regex::new(&p) {
			Ok(re) => {
				let t = text.get();
				let matches: Vec<String> =
					re.find_iter(&t).map(|m| m.as_str().to_string()).collect();
				Ok(matches)
			}
			Err(e) => Err(e.to_string()),
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="mb-4">
				<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">
					"Regular Expression"
				</label>
				<div class="flex items-center gap-2">
					<span class="text-lg font-mono" style="color: var(--fg-muted);">"/"</span>
					<input
						class="input-primer font-mono flex-1"
						type="text"
						placeholder="[a-zA-Z0-9]+"
						prop:value=move || pattern.get()
						on:input=move |ev| set_pattern.set(event_target_value(&ev))
					/>
					<span class="text-lg font-mono" style="color: var(--fg-muted);">"/g"</span>
				</div>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<InputPanel
					label="Test String"
					placeholder="Paste text to test against..."
					value=text
					set_value=set_text
				/>

				<div class="panel">
					<div class="panel-header">
						<span>"Matches"</span>
					</div>
				<div class="p-3" style="flex: 1; min-height: 0; background: var(--page-bg); overflow-auto;">
						{move || match regex_result() {
							Err(e) => view! {
								<div class="text-sm px-3 py-2 rounded-md" style="color: var(--danger-fg); background: var(--danger-subtle);">
									{e}
								</div>
							}.into_any(),
							Ok(matches) => {
								if matches.is_empty() {
									view! { <span class="text-sm" style="color: var(--fg-muted);">"No matches found."</span> }.into_any()
								} else {
									view! {
										<div class="flex flex-col gap-2">
											<div class="text-xs font-semibold mb-1" style="color: var(--success-fg);">
												{matches.len().to_string()} " match(es) found:"
											</div>
											{matches.into_iter().enumerate().map(|(i, m)| {
												view! {
													<div class="flex gap-2 text-[13px] font-mono p-2 rounded-md" style="background: var(--page-bg-subtle); border: 1px solid var(--border-default);">
														<span class="select-none" style="color: var(--fg-muted);">"[" {i.to_string()} "]"</span>
														<span style="color: var(--fg-default);">{m}</span>
													</div>
												}
											}).collect::<Vec<_>>()}
										</div>
									}.into_any()
								}
							}
						}}
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
