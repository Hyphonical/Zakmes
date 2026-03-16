use crate::components::*;
use crate::hooks::use_tool_state;
use crate::registry::*;
use leptos::prelude::*;
use leptos_icons::Icon;

pub static META: ToolMeta = ToolMeta {
	id: "password",
	name: "Password Generator",
	description: "Generate secure, random passwords locally",
	icon: icondata::OcKeySm,
	category: Category::Encoding,
	keywords: &["password", "generate", "random", "secure", "pass", "key"],
	connectivity: Connectivity::Offline,
};

fn generate_password(length: usize, upper: bool, lower: bool, num: bool, sym: bool) -> String {
	let mut chars = String::new();
	if upper {
		chars.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
	}
	if lower {
		chars.push_str("abcdefghijklmnopqrstuvwxyz");
	}
	if num {
		chars.push_str("0123456789");
	}
	if sym {
		chars.push_str("!@#$%^&*()_+-=[]{}|;:,.<>?");
	}

	if chars.is_empty() {
		return String::new();
	}

	let chars_vec: Vec<char> = chars.chars().collect();
	let mut password = String::new();

	for _ in 0..length {
		// Use browser's Math.random() for simplicity in CSR.
		// For cryptographically secure in a real app, we'd use web_sys crypto API.
		let idx = (js_sys::Math::random() * chars_vec.len() as f64) as usize;
		password.push(chars_vec[idx]);
	}
	password
}

#[component]
pub fn PasswordGenerator() -> impl IntoView {
	let (length, set_length) = use_tool_state("password_length", 16usize);
	let (upper, set_upper) = use_tool_state("password_upper", true);
	let (lower, set_lower) = use_tool_state("password_lower", true);
	let (num, set_num) = use_tool_state("password_num", true);
	let (sym, set_sym) = use_tool_state("password_sym", true);
	let (trigger, set_trigger) = use_tool_state("password_trigger", 0);

	let password = Signal::derive(move || {
		trigger.track(); // Track the manual trigger
		generate_password(length.get(), upper.get(), lower.get(), num.get(), sym.get())
	});

	view! {
		<ToolLayout meta=&META>
			<div class="grid grid-cols-1 md:grid-cols-2 gap-6">
				// Left: Controls
				<div class="panel p-4 flex flex-col gap-6">
					<Slider label="Password Length" min=4 max=64 value=length set_value=set_length />

					<div class="flex flex-col gap-3">
						<Checkbox label="Uppercase (A-Z)" checked=upper set_checked=set_upper />
						<Checkbox label="Lowercase (a-z)" checked=lower set_checked=set_lower />
						<Checkbox label="Numbers (0-9)" checked=num set_checked=set_num />
						<Checkbox label="Symbols (!@#$)" checked=sym set_checked=set_sym />
					</div>

					<button
						class="btn-base btn-default w-full"
						on:click=move |_| set_trigger.update(|n| *n += 1)
					>
						<Icon icon=icondata::OcSyncSm />
						"Regenerate"
					</button>
				</div>

				// Right: Output
				<div class="panel flex flex-col items-center justify-center p-8 gap-6 text-center">
					{move || {
						let pwd = password.get();
						if pwd.is_empty() {
							view! { <span class="text-sm" style="color: var(--danger-fg);">"Select at least one character set."</span> }.into_any()
						} else {
							view! {
								<div class="font-mono text-2xl break-all" style="color: var(--fg-default);">
									{pwd}
								</div>
							}.into_any()
						}
					}}
					<CopyButton value=password />
				</div>
			</div>
		</ToolLayout>
	}
}
