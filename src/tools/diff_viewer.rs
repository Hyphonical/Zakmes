use leptos::prelude::*;
use similar::{ChangeTag, TextDiff};

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
	id: "diff",
	name: "Diff Viewer",
	description: "Compare two texts and see the differences line by line",
	icon: "📝",
	category: Category::Text,
	keywords: &["diff", "compare", "text", "changes", "merge"],
};

// ── Pure logic ────────────────────────────────────────────

#[derive(Clone)]
pub struct DiffLine {
	pub tag: ChangeTag,
	pub text: String,
}

pub fn compute_diff(old: &str, new: &str) -> Vec<DiffLine> {
	let diff = TextDiff::from_lines(old, new);
	diff.iter_all_changes()
		.map(|change| DiffLine {
			tag: change.tag(),
			text: change.to_string_lossy().into_owned(),
		})
		.collect()
}

pub fn diff_stats(lines: &[DiffLine]) -> (usize, usize) {
	let added = lines.iter().filter(|l| l.tag == ChangeTag::Insert).count();
	let removed = lines.iter().filter(|l| l.tag == ChangeTag::Delete).count();
	(added, removed)
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn DiffViewer() -> impl IntoView {
	let (old, set_old) = signal(String::new());
	let (new, set_new) = signal(String::new());

	let diff_lines = Signal::derive(move || {
		let o = old.get();
		let n = new.get();
		if o.is_empty() && n.is_empty() {
			return Vec::new();
		}
		compute_diff(&o, &n)
	});

	view! {
		<ToolLayout
			category=META.category.label()
			category_slug=META.category.slug()
			name=META.name
			description=META.description
		>
			// Two side-by-side inputs
			<div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
				<InputPanel label="Original" placeholder="Paste original text..." value=old set_value=set_old />
				<InputPanel label="Modified" placeholder="Paste modified text..." value=new set_value=set_new />
			</div>

			// Stats bar
			{move || {
				let lines = diff_lines.get();
				let (added, removed) = diff_stats(&lines);
				if lines.is_empty() {
					view! {
						<div class="panel">
							<div class="panel-header">
								<span>"Diff"</span>
							</div>
							<div
								class="p-6 text-center text-[14px]"
								style="background: var(--page-bg-inset); color: var(--fg-muted);"
							>
								"Paste text in both panels to see the diff"
							</div>
						</div>
					}.into_any()
				} else {
					view! {
						<div class="panel">
							<div class="panel-header">
								<span>"Diff"</span>
								<div class="flex items-center gap-3 text-[12px]">
									<span style="color: var(--success-fg);">
										{format!("+{added}")}
									</span>
									<span style="color: var(--danger-fg);">
										{format!("-{removed}")}
									</span>
								</div>
							</div>
							<div
								class="font-mono text-[13px] leading-[1.6] overflow-auto"
								style="background: var(--page-bg-inset); max-height: 500px;"
							>
								{lines
									.into_iter()
									.map(|line| {
										let (prefix, bg, fg) = match line.tag {
											ChangeTag::Insert => ("+", "var(--success-subtle)", "var(--success-fg)"),
											ChangeTag::Delete => ("-", "var(--danger-subtle)", "var(--danger-fg)"),
											ChangeTag::Equal => (" ", "transparent", "var(--fg-default)"),
										};
										view! {
											<div
												class="px-3 py-0"
												style=format!("background: {bg};")
											>
												<span
													class="inline-block w-4 select-none"
													style=format!("color: {fg};")
												>
													{prefix}
												</span>
												<span style=format!("color: {fg};")>
													{line.text}
												</span>
											</div>
										}
									})
									.collect::<Vec<_>>()}
							</div>
						</div>
					}.into_any()
				}
			}}
		</ToolLayout>
	}
}
