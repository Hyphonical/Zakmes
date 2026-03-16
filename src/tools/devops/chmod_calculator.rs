use leptos::prelude::*;

use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "chmod-calculator",
	name: "Chmod Calculator",
	description: "Calculate Unix file permissions in numeric and symbolic notation",
	icon: icondata::OcShieldLockSm,
	category: Category::DevOps,
	keywords: &[
		"chmod",
		"permissions",
		"unix",
		"linux",
		"file",
		"octal",
		"rwx",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ────────────────────────────────────────

/// Parse a 1-3 digit octal string into a permission value (0–511).
pub fn parse_octal(input: &str) -> Option<u16> {
	let trimmed = input.trim();
	if trimmed.is_empty() {
		return Some(0);
	}
	u16::from_str_radix(trimmed, 8).ok().filter(|&v| v <= 0o777)
}

/// Convert permission bits to symbolic string: `rwxr-xr-x`
pub fn symbolic_string(perms: u16) -> String {
	const BITS: [(u16, char); 9] = [
		(0o400, 'r'),
		(0o200, 'w'),
		(0o100, 'x'),
		(0o040, 'r'),
		(0o020, 'w'),
		(0o010, 'x'),
		(0o004, 'r'),
		(0o002, 'w'),
		(0o001, 'x'),
	];
	BITS.iter()
		.map(|&(mask, ch)| if perms & mask != 0 { ch } else { '-' })
		.collect()
}

/// Get a single octal digit for a permission group.
/// `group`: 2 = Owner, 1 = Group, 0 = Other.
pub fn octal_digit(perms: u16, group: usize) -> u16 {
	(perms >> (group * 3)) & 7
}

/// Describe what a permission set means in plain English.
pub fn describe(perms: u16) -> String {
	if perms == 0 {
		return "No permissions".into();
	}

	let describe_group = |shift: usize| -> &str {
		match (perms >> shift) & 7 {
			7 => "read, write, execute",
			6 => "read, write",
			5 => "read, execute",
			4 => "read only",
			3 => "write, execute",
			2 => "write only",
			1 => "execute only",
			_ => "none",
		}
	};

	format!(
		"Owner: {}. Group: {}. Others: {}.",
		describe_group(6),
		describe_group(3),
		describe_group(0),
	)
}

// ── UI Component ─────────────────────────────────────

/// Permission rows: (label, group_index, read_bit, write_bit, exec_bit)
const PERM_ROWS: [(&str, usize, u16, u16, u16); 3] = [
	("Owner", 2, 0o400, 0o200, 0o100),
	("Group", 1, 0o040, 0o020, 0o010),
	("Other", 0, 0o004, 0o002, 0o001),
];

const PRESETS: &[(u16, &str)] = &[
	(0o777, "777 — Full access"),
	(0o755, "755 — Standard directory / executable"),
	(0o750, "750 — Owner full, group read + execute"),
	(0o700, "700 — Owner only"),
	(0o644, "644 — Standard file"),
	(0o640, "640 — Owner rw, group read"),
	(0o600, "600 — Owner read + write only"),
	(0o444, "444 — Read-only for everyone"),
	(0o400, "400 — Owner read only"),
];

#[component]
pub fn ChmodCalculator() -> impl IntoView {
	// Store as octal string — tiny, safe for URL/localStorage
	let (octal_input, set_octal_input) = use_tool_state("chmod_val", "755".to_string());

	// Derived permission bits (0 on invalid input)
	let perms = Memo::new(move |_| parse_octal(&octal_input.get()).unwrap_or(0));

	let is_valid = move || parse_octal(&octal_input.get()).is_some();

	// Toggle a single permission bit
	let toggle = move |bit: u16, on: bool| {
		let current = perms.get_untracked();
		let new_val = if on { current | bit } else { current & !bit };
		set_octal_input.set(format!("{:03o}", new_val));
	};

	// Output signals for ValueRow
	let octal_display = Signal::derive(move || format!("{:03o}", perms.get()));
	let symbolic = Signal::derive(move || symbolic_string(perms.get()));
	let command = Signal::derive(move || format!("chmod {:03o} <file>", perms.get()));
	let description = Signal::derive(move || describe(perms.get()));

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── Octal input ──
				<div class="panel">
					<div class="panel-header">
						<span>"Octal Value"</span>
					</div>
					<div class="p-4">
						<input
							type="text"
							inputmode="numeric"
							class="w-full font-mono text-2xl p-3 rounded text-center tracking-widest"
							style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
							placeholder="755"
							maxlength="3"
							prop:value=move || octal_input.get()
							on:input=move |ev| {
								set_octal_input.set(event_target_value(&ev))
							}
						/>
						{move || {
							if !is_valid() && !octal_input.get().is_empty() {
								view! {
									<p
										class="text-xs mt-2 text-center"
										style="color: var(--danger-fg);"
									>
										"Invalid octal. Use digits 0–7, max 777."
									</p>
								}
								.into_any()
							} else {
								view! { <span /> }.into_any()
							}
						}}
					</div>
				</div>

				// ── Permission matrix ──
				<div class="panel">
					<div class="panel-header">
						<span>"Permissions"</span>
					</div>
					<div class="p-4 overflow-x-auto">
						<table class="w-full text-sm" style="border-collapse: collapse;">
							<thead>
								<tr>
									<th
										class="text-left p-2"
										style="color: var(--fg-muted); width: 80px;"
									/>
									<th class="text-center p-2" style="color: var(--fg-muted);">
										"Read"
									</th>
									<th class="text-center p-2" style="color: var(--fg-muted);">
										"Write"
									</th>
									<th class="text-center p-2" style="color: var(--fg-muted);">
										"Execute"
									</th>
									<th
										class="text-center p-2 font-mono"
										style="color: var(--fg-muted); width: 40px;"
									>
										"#"
									</th>
								</tr>
							</thead>
							<tbody>
								{PERM_ROWS
									.iter()
									.map(|&(label, group, r, w, x)| {
										view! {
											<tr style="border-top: 1px solid var(--border-default);">
												<td
													class="p-2 text-sm font-medium"
													style="color: var(--fg-default);"
												>
													{label}
												</td>
												<td class="text-center p-2">
													<input
														type="checkbox"
														class="checkbox-primer"
														prop:checked=move || perms.get() & r != 0
														on:change=move |ev| {
															toggle(r, event_target_checked(&ev))
														}
													/>
												</td>
												<td class="text-center p-2">
													<input
														type="checkbox"
														class="checkbox-primer"
														prop:checked=move || perms.get() & w != 0
														on:change=move |ev| {
															toggle(w, event_target_checked(&ev))
														}
													/>
												</td>
												<td class="text-center p-2">
													<input
														type="checkbox"
														class="checkbox-primer"
														prop:checked=move || perms.get() & x != 0
														on:change=move |ev| {
															toggle(x, event_target_checked(&ev))
														}
													/>
												</td>
												<td
													class="text-center p-2 font-mono text-base font-bold"
													style="color: var(--fg-default);"
												>
													{move || octal_digit(perms.get(), group).to_string()}
												</td>
											</tr>
										}
									})
									.collect::<Vec<_>>()}
							</tbody>
						</table>
					</div>
				</div>

				// ── Results ──
				<div class="panel">
					<div class="panel-header">
						<span>"Result"</span>
					</div>
					<ValueRow label="Numeric" value=octal_display />
					<ValueRow label="Symbolic" value=symbolic />
					<ValueRow label="Command" value=command />
					<div
						class="px-3 py-2 text-xs"
						style="color: var(--fg-muted);"
					>
						{move || description.get()}
					</div>
				</div>

				// ── Presets ──
				<div class="panel">
					<div class="panel-header">
						<span>"Common Presets"</span>
					</div>
					<div class="flex flex-wrap gap-2 p-4">
						{PRESETS
							.iter()
							.map(|&(val, label)| {
								let is_active = move || perms.get() == val;
								view! {
									<button
										class=move || {
											if is_active() {
												"btn-base btn-primary btn-sm"
											} else {
												"btn-base btn-default btn-sm"
											}
										}
										on:click=move |_| {
											set_octal_input.set(format!("{:03o}", val))
										}
									>
										{label}
									</button>
								}
							})
							.collect::<Vec<_>>()}
					</div>
				</div>
			</div>
		</ToolLayout>
	}
}
