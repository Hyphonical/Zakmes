use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;
use similar::{ChangeTag, TextDiff};

pub static META: ToolMeta = ToolMeta {
	id: "diff",
	name: "Diff Viewer",
	description: "Compare two texts and see the differences",
	icon: icondata::OcDiffSm,
	category: Category::Text,
	keywords: &["diff", "compare", "difference", "text", "merge"],
};

// ── Pure logic ────────────────────────────────────────

struct DiffLine {
	tag: ChangeTag,
	text: String,
}

fn compute_diff(old: &str, new: &str) -> Vec<DiffLine> {
	let diff = TextDiff::from_lines(old, new);
	diff.iter_all_changes()
		.map(|change| DiffLine {
			tag: change.tag(),
			text: change.value().to_string(),
		})
		.collect()
}

fn diff_stats(lines: &[DiffLine]) -> (usize, usize, usize) {
	let mut added = 0;
	let mut removed = 0;
	let mut unchanged = 0;
	for line in lines {
		match line.tag {
			ChangeTag::Insert => added += 1,
			ChangeTag::Delete => removed += 1,
			ChangeTag::Equal => unchanged += 1,
		}
	}
	(added, removed, unchanged)
}

// ── UI ────────────────────────────────────────────────

#[component]
pub fn DiffViewer() -> impl IntoView {
	let (old_text, set_old_text) = use_tool_state("diff_old_text", String::new());
	let (new_text, set_new_text) = use_tool_state("diff_new_text", String::new());

	let diff_lines = move || {
		let old = old_text.get();
		let new = new_text.get();
		if old.is_empty() && new.is_empty() {
			return Vec::new();
		}
		compute_diff(&old, &new)
	};

	let stats = move || {
		let lines = diff_lines();
		diff_stats(&lines)
	};

	view! {
		<ToolLayout meta=&META>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
				<InputPanel
					label="Original"
					placeholder="Paste the original text..."
					value=old_text
					set_value=set_old_text
				/>
				<InputPanel
					label="Modified"
					placeholder="Paste the modified text..."
					value=new_text
					set_value=set_new_text
				/>
			</div>

			// Stats bar
			{move || {
				let (added, removed, unchanged) = stats();
				let total = added + removed + unchanged;
				if total == 0 {
					None
				} else {
					Some(view! {
						<div class="flex items-center gap-4 mb-4 text-sm">
							<span style="color: var(--diff-add-fg);">
								"+" {added.to_string()} " added"
							</span>
							<span style="color: var(--diff-del-fg);">
								"-" {removed.to_string()} " removed"
							</span>
							<span style="color: var(--fg-muted);">
								{unchanged.to_string()} " unchanged"
							</span>
						</div>
					})
				}
			}}

			// Diff output
			<div class="panel">
				<div class="panel-header">
					<span>"Diff"</span>
				</div>
				<div
					class="font-mono text-[13px] leading-relaxed overflow-auto"
					style="flex: 1; min-height: 0; background: var(--page-bg);"
				>
					{move || {
						let lines = diff_lines();
						if lines.is_empty() {
							view! {
								<div class="p-3" style="color: var(--fg-muted);">
									"Enter text in both panels to see the diff."
								</div>
							}.into_any()
						} else {
							let mut line_num_old: usize = 0;
							let mut line_num_new: usize = 0;

							let rendered = lines
								.into_iter()
								.map(|line| {
									let (prefix, color, bg, old_num, new_num) = match line.tag {
										ChangeTag::Equal => {
											line_num_old += 1;
											line_num_new += 1;
											(
												" ",
												"var(--fg-default)",
												"transparent",
												line_num_old.to_string(),
												line_num_new.to_string(),
											)
										}
										ChangeTag::Insert => {
											line_num_new += 1;
											(
												"+",
												"var(--diff-add-fg)",
												"var(--diff-add-bg)",
												String::new(),
												line_num_new.to_string(),
											)
										}
										ChangeTag::Delete => {
											line_num_old += 1;
											(
												"-",
												"var(--diff-del-fg)",
												"var(--diff-del-bg)",
												line_num_old.to_string(),
												String::new(),
											)
										}
									};

									let display_text = if line.text.ends_with('\n') {
										line.text[..line.text.len() - 1].to_string()
									} else {
										line.text.clone()
									};

									view! {
										<div
											class="flex"
											style=format!("background: {};", bg)
										>
											<span
												class="select-none text-right shrink-0 px-2"
												style=format!("width: 40px; color: var(--fg-muted); opacity: 0.5;")
											>
												{old_num}
											</span>
											<span
												class="select-none text-right shrink-0 px-2"
												style=format!("width: 40px; color: var(--fg-muted); opacity: 0.5;")
											>
												{new_num}
											</span>
											<span
												class="select-none shrink-0 px-1"
												style=format!("width: 20px; color: {};", color)
											>
												{prefix}
											</span>
											<span
												class="flex-1 px-1 whitespace-pre-wrap break-all"
												style=format!("color: {};", color)
											>
												{if display_text.is_empty() {
													"\u{00a0}".to_string()
												} else {
													display_text
												}}
											</span>
										</div>
									}
								})
								.collect::<Vec<_>>();

							view! {
								<div>{rendered}</div>
							}.into_any()
						}
					}}
				</div>
			</div>
		</ToolLayout>
	}
}
