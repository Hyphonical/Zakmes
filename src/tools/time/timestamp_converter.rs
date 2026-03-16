use chrono::{DateTime, Utc};
use leptos::prelude::*;
use leptos_icons::Icon;

use crate::components::{ToolLayout, ValueRow};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};
use crate::toast::use_toast;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "timestamp",
	name: "Unix Timestamp",
	description: "Convert between Unix timestamps and human-readable dates",
	icon: icondata::OcClockSm,
	category: Category::Time,
	keywords: &["time", "unix", "timestamp", "epoch", "date", "converter"],
	connectivity: Connectivity::Offline,
};

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn TimestampConverter() -> impl IntoView {
	let toast = use_toast();
	let (input, set_input) = use_tool_state("ts_input", String::new());

	// Auto-fill current timestamp on first load if empty
	if input.get_untracked().is_empty() {
		let now = Utc::now().timestamp();
		set_input.set(now.to_string());
	}

	let parsed_time = move || {
		let text = input.get();
		let trimmed = text.trim();

		// Try parsing as integer (timestamp)
		if let Ok(ts) = trimmed.parse::<i64>() {
			// Auto-detect if it's milliseconds (typically 13 digits)
			if ts > 10_000_000_000 {
				return DateTime::from_timestamp_millis(ts);
			} else {
				return DateTime::from_timestamp(ts, 0);
			}
		}

		// Fallback: try parsing as RFC3339 date string
		if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
			return Some(dt.with_timezone(&Utc));
		}

		None
	};

	let set_now = move |_| {
		set_input.set(Utc::now().timestamp().to_string());
		toast.success("Set to current time");
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-6 max-w-2xl">
				<div class="flex items-end gap-2">
					<div class="flex-1">
						<label class="text-xs font-medium mb-1 block" style="color: var(--fg-muted);">
							"Timestamp or Date String"
						</label>
						<input
							class="input-primer font-mono w-full"
							type="text"
							placeholder="e.g. 1710432000 or 2024-03-14T16:00:00Z"
							prop:value=move || input.get()
							on:input=move |ev| set_input.set(event_target_value(&ev))
						/>
					</div>
					<button class="btn-base btn-default shrink-0" on:click=set_now>
						<Icon icon=icondata::OcClockSm />
						"Now"
					</button>
				</div>

				<div class="panel">
					<div class="panel-header">
						<span>"Results"</span>
					</div>
					{move || match parsed_time() {
						Some(dt) => {
							let sec = dt.timestamp().to_string();
							let ms = dt.timestamp_millis().to_string();
							let iso = dt.to_rfc3339();
							let rfc2822 = dt.to_rfc2822();

							view! {
								<div>
									<ValueRow label="Seconds" value=Signal::derive(move || sec.clone()) />
									<ValueRow label="Milliseconds" value=Signal::derive(move || ms.clone()) />
									<ValueRow label="ISO 8601" value=Signal::derive(move || iso.clone()) />
									<ValueRow label="RFC 2822" value=Signal::derive(move || rfc2822.clone()) />
								</div>
							}.into_any()
						},
						None => {
							let is_empty = input.get().trim().is_empty();
							view! {
								<div class="p-4 text-sm" style=if is_empty { "color: var(--fg-muted);" } else { "color: var(--danger-fg);" }>
									{if is_empty { "Enter a value above to see conversions." } else { "Invalid timestamp or date format." }}
								</div>
							}.into_any()
						}
					}}
				</div>
			</div>
		</ToolLayout>
	}
}
