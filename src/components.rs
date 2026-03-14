use crate::registry::ToolMeta;
use leptos::prelude::*;
use leptos_icons::Icon;

/// Page wrapper. GitHub-style breadcrumb + tool heading with icon.
#[component]
pub fn ToolLayout(meta: &'static ToolMeta, children: Children) -> impl IntoView {
	let category_path = format!("/{}", meta.category.slug());

	view! {
		<div>
			<div class="mb-6">
				<nav class="breadcrumb mb-3">
					<a href="/">"Zakmes"</a>
					<span class="breadcrumb-sep">
						<Icon icon=icondata::OcChevronRightSm />
					</span>
					<a href={category_path}>{meta.category.label()}</a>
					<span class="breadcrumb-sep">
						<Icon icon=icondata::OcChevronRightSm />
					</span>
					<span>{meta.name}</span>
				</nav>
				<h2 class="text-xl font-semibold flex items-center gap-2">
					<span style="color: var(--fg-muted);">
						<Icon icon=meta.icon />
					</span>
					<span>{meta.name}</span>
				</h2>
				<p class="text-sm mt-1" style="color: var(--fg-muted);">
					{meta.description}
				</p>
			</div>
			{children()}
		</div>
	}
}

/// Textarea input panel with header bar and clear button.
#[component]
pub fn InputPanel(
	label: &'static str,
	placeholder: &'static str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div class="panel">
			<div class="panel-header">
				<span>{label}</span>
				<button
					class="btn-base btn-invisible btn-sm"
					on:click=move |_| set_value.set(String::new())
					title="Clear"
				>
					<Icon icon=icondata::OcXSm />
				</button>
			</div>
			<textarea
				class="w-full font-mono text-[13px] leading-relaxed p-3 outline-none resize-y"
				style="min-height: 200px; background: var(--page-bg); color: var(--fg-default); border: none;"
				placeholder=placeholder
				spellcheck="false"
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

/// Read-only output panel with header bar and optional action buttons.
#[component]
pub fn OutputPanel(
	label: &'static str,
	value: Signal<String>,
	#[prop(optional)] children: Option<Children>,
) -> impl IntoView {
	view! {
		<div class="panel">
			<div class="panel-header">
				<span>{label}</span>
				<div class="flex gap-1">
					{children.map(|c| c())}
				</div>
			</div>
			<pre
				class="w-full font-mono text-[13px] leading-relaxed p-3 whitespace-pre-wrap break-all overflow-auto"
				style="min-height: 200px; background: var(--page-bg); color: var(--fg-default); margin: 0;"
			>
				{move || value.get()}
			</pre>
		</div>
	}
}

/// Copy button with icon. Shows checkmark for 2 seconds after copying.
#[component]
pub fn CopyButton(value: Signal<String>) -> impl IntoView {
	let (copied, set_copied) = signal(false);

	let on_click = move |_| {
		if let Some(window) = web_sys::window() {
			let text = value.get();
			let _ = window.navigator().clipboard().write_text(&text);
		}

		set_copied.set(true);
		wasm_bindgen_futures::spawn_local(async move {
			let promise = js_sys::Promise::new(&mut |resolve, _| {
				if let Some(window) = web_sys::window() {
					let _ = window
						.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 2000);
				}
			});
			let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
			set_copied.set(false);
		});
	};

	view! {
		<button class="btn-base btn-default btn-sm" on:click=on_click title="Copy to clipboard">
			{move || {
				if copied.get() {
					view! { <Icon icon=icondata::OcCheckSm /> }.into_any()
				} else {
					view! { <Icon icon=icondata::OcCopySm /> }.into_any()
				}
			}}
			{move || if copied.get() { "Copied" } else { "Copy" }}
		</button>
	}
}

/// Primer-style segmented control for mode switching.
#[component]
pub fn SegmentedControl(
	options: Vec<(&'static str, &'static str)>,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div class="segctrl">
			{options
				.into_iter()
				.map(|(val, label)| {
					let is_active = move || value.get() == val;
					view! {
						<button
							class=move || {
								if is_active() {
									"segctrl-item active"
								} else {
									"segctrl-item"
								}
							}
							on:click=move |_| set_value.set(val.to_string())
						>
							{label}
						</button>
					}
				})
				.collect::<Vec<_>>()}
		</div>
	}
}
