use gloo_timers::callback::Timeout;
use leptos::prelude::*;

// ── Layout ────────────────────────────────────────────────

/// Page wrapper for every tool. Renders breadcrumb, title, description.
#[component]
pub fn ToolLayout(
	category: &'static str,
	category_slug: &'static str,
	name: &'static str,
	description: &'static str,
	children: Children,
) -> impl IntoView {
	view! {
		<div class="max-w-[960px] mx-auto px-4 lg:px-6 py-6">
			<div class="flex items-center gap-1.5 mb-5 text-[14px]">
				<a href="/" class="no-underline hover:underline" style="color: var(--accent-fg);">
					"Zakmes"
				</a>
				<span style="color: var(--fg-subtle);">"/"</span>
				<a
					href={format!("/{category_slug}")}
					class="no-underline hover:underline"
					style="color: var(--accent-fg);"
				>
					{category}
				</a>
				<span style="color: var(--fg-subtle);">"/"</span>
				<span class="font-medium" style="color: var(--fg-default);">{name}</span>
			</div>

			<div class="flex items-start justify-between mb-5 gap-4">
				<div>
					<h1
						class="text-[24px] font-bold tracking-tight mb-1"
						style="color: var(--fg-default);"
					>
						{name}
					</h1>
					<p class="text-[14px]" style="color: var(--fg-muted);">{description}</p>
				</div>
			</div>

			{children()}
		</div>
	}
}

// ── Panels ────────────────────────────────────────────────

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
				<div class="flex gap-1">
					<button
						class="btn-base btn-invisible btn-sm"
						style="color: var(--fg-muted);"
						on:click=move |_| set_value.set(String::new())
					>
						"Clear"
					</button>
				</div>
			</div>
			<textarea
				class="w-full font-mono text-[13px] leading-relaxed p-3 outline-none resize-y"
				style="min-height: 300px; background: var(--page-bg); color: var(--fg-default); border: none;"
				placeholder=placeholder
				spellcheck="false"
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

/// Read-only output panel with header bar and copy button.
#[component]
pub fn OutputPanel(label: &'static str, #[prop(into)] value: Signal<String>) -> impl IntoView {
	view! {
		<div class="panel">
			<div class="panel-header">
				<span>{label}</span>
				<CopyButton value=value />
			</div>
			<pre
				class="w-full font-mono text-[13px] leading-relaxed p-3 overflow-auto whitespace-pre-wrap break-words m-0"
				style="min-height: 300px; background: var(--page-bg-inset); color: var(--fg-default);"
			>
				{move || value.get()}
			</pre>
		</div>
	}
}

// ── Controls ──────────────────────────────────────────────

/// Primer segmented control for mode switching.
#[component]
pub fn SegCtrl(
	options: Vec<(&'static str, &'static str)>,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div class="segctrl mb-4">
			{options
				.into_iter()
				.map(|(key, label)| {
					view! {
						<button
							class=move || {
								if value.get() == key { "segctrl-item active" } else { "segctrl-item" }
							}
							on:click={
								let key = key.to_string();
								move |_| set_value.set(key.clone())
							}
						>
							{label}
						</button>
					}
				})
				.collect::<Vec<_>>()}
		</div>
	}
}

/// Primer underline tabs.
#[component]
pub fn Tabs(
	tabs: Vec<(&'static str, &'static str)>,
	active: ReadSignal<String>,
	set_active: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div class="flex gap-0" style="border-bottom: 1px solid var(--border-default);">
			{tabs
				.into_iter()
				.map(|(key, label)| {
					view! {
						<button
							class=move || {
								if active.get() == key { "tab-item active" } else { "tab-item" }
							}
							on:click={
								let key = key.to_string();
								move |_| set_active.set(key.clone())
							}
						>
							{label}
						</button>
					}
				})
				.collect::<Vec<_>>()}
		</div>
	}
}

// ── Form Inputs ───────────────────────────────────────────

/// Labeled text input.
#[component]
pub fn TextInput(
	label: &'static str,
	placeholder: &'static str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div>
			<label class="block text-[14px] font-medium mb-1.5" style="color: var(--fg-default);">
				{label}
			</label>
			<input
				type="text"
				class="input-primer"
				placeholder=placeholder
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

/// Labeled monospace input (for hashes, encoded strings, etc).
#[component]
pub fn MonoInput(
	label: &'static str,
	placeholder: &'static str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div>
			<label class="block text-[14px] font-medium mb-1.5" style="color: var(--fg-default);">
				{label}
			</label>
			<input
				type="text"
				class="input-primer input-primer-mono"
				placeholder=placeholder
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

/// Labeled select dropdown.
#[component]
pub fn SelectInput(
	label: &'static str,
	options: Vec<(&'static str, &'static str)>,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
) -> impl IntoView {
	view! {
		<div>
			<label class="block text-[14px] font-medium mb-1.5" style="color: var(--fg-default);">
				{label}
			</label>
			<select
				class="select-primer"
				prop:value=move || value.get()
				on:change=move |ev| set_value.set(event_target_value(&ev))
			>
				{options
					.into_iter()
					.map(|(val, lbl)| {
						view! { <option value={val}>{lbl}</option> }
					})
					.collect::<Vec<_>>()}
			</select>
		</div>
	}
}

/// Labeled number input.
#[component]
pub fn NumberInput(
	label: &'static str,
	value: ReadSignal<String>,
	set_value: WriteSignal<String>,
	#[prop(default = "1")] min: &'static str,
	#[prop(default = "100")] max: &'static str,
) -> impl IntoView {
	view! {
		<div>
			<label class="block text-[14px] font-medium mb-1.5" style="color: var(--fg-default);">
				{label}
			</label>
			<input
				type="number"
				class="input-primer"
				min=min
				max=max
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

// ── Actions ───────────────────────────────────────────────

/// Copies text to clipboard with "Copied!" feedback.
#[component]
pub fn CopyButton(#[prop(into)] value: Signal<String>) -> impl IntoView {
	let (copied, set_copied) = signal(false);

	let on_click = move |_| {
		if let Some(window) = web_sys::window() {
			let _ = window.navigator().clipboard().write_text(&value.get());
		}
		set_copied.set(true);
		Timeout::new(2_000, move || set_copied.set(false)).forget();
	};

	view! {
		<button class="btn-base btn-invisible btn-sm" style="color: var(--fg-muted);" on:click=on_click>
			{move || if copied.get() { "Copied!" } else { "Copy" }}
		</button>
	}
}

// ── Feedback ──────────────────────────────────────────────

/// Flash variant determines icon and color scheme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlashVariant {
	Info,
	Success,
	Warning,
	Danger,
}

impl FlashVariant {
	fn class(&self) -> &'static str {
		match self {
			FlashVariant::Info => "flash flash-info",
			FlashVariant::Success => "flash flash-success",
			FlashVariant::Warning => "flash flash-warning",
			FlashVariant::Danger => "flash flash-danger",
		}
	}

	fn icon(&self) -> &'static str {
		match self {
			FlashVariant::Info => "ℹ️",
			FlashVariant::Success => "✅",
			FlashVariant::Warning => "⚠️",
			FlashVariant::Danger => "❌",
		}
	}
}

/// Primer flash / alert banner.
#[component]
pub fn Flash(variant: FlashVariant, children: Children) -> impl IntoView {
	view! {
		<div class={variant.class()}>
			<span class="shrink-0">{variant.icon()}</span>
			<span>{children()}</span>
		</div>
	}
}

// ── File ──────────────────────────────────────────────────

/// Drag-and-drop file upload zone with click-to-browse fallback.
#[component]
pub fn FileDropZone(
	set_filename: WriteSignal<String>,
	set_bytes: WriteSignal<Vec<u8>>,
	#[prop(default = "Supports any file type · Max ~2 GB")] hint: &'static str,
) -> impl IntoView {
	let (dragging, set_dragging) = signal(false);
	let (name, set_name) = signal(String::new());
	let input_ref = NodeRef::<leptos::html::Input>::new();

	let process_file = move |file: web_sys::File| {
		use wasm_bindgen::JsCast;
		use wasm_bindgen::closure::Closure;

		let filename = file.name();
		set_name.set(filename.clone());
		set_filename.set(filename);

		let reader = web_sys::FileReader::new().unwrap();
		let reader_clone = reader.clone();
		let onload = Closure::once(move || {
			if let Ok(result) = reader_clone.result() {
				if let Ok(buffer) = result.dyn_into::<js_sys::ArrayBuffer>() {
					set_bytes.set(js_sys::Uint8Array::new(&buffer).to_vec());
				}
			}
		});
		reader.set_onload(Some(onload.as_ref().unchecked_ref()));
		let _ = reader.read_as_array_buffer(&file);
		onload.forget();
	};

	let on_drop = move |ev: web_sys::DragEvent| {
		ev.prevent_default();
		set_dragging.set(false);
		if let Some(dt) = ev.data_transfer() {
			if let Some(files) = dt.files() {
				if let Some(file) = files.get(0) {
					process_file(file);
				}
			}
		}
	};

	let on_change = move |_| {
		if let Some(el) = input_ref.get() {
			let input: &web_sys::HtmlInputElement = &el;
			if let Some(files) = input.files() {
				if let Some(file) = files.get(0) {
					process_file(file);
				}
			}
		}
	};

	view! {
		<div>
			<input
				node_ref=input_ref
				type="file"
				class="hidden"
				on:change=on_change
			/>
			<div
				class=move || {
					if dragging.get() { "dropzone dragging" } else { "dropzone" }
				}
				on:click=move |_| {
					if let Some(el) = input_ref.get() {
						el.click();
					}
				}
				on:dragover=move |ev: web_sys::DragEvent| {
					ev.prevent_default();
					set_dragging.set(true);
				}
				on:dragleave=move |_| set_dragging.set(false)
				on:drop=on_drop
			>
				{move || {
					let current = name.get();
					if current.is_empty() {
						view! {
							<span class="text-[28px]" style="color: var(--fg-subtle);">"📁"</span>
							<span class="text-[14px]" style="color: var(--fg-muted);">
								"Drop a file here or "
								<span style="color: var(--accent-fg);">"browse"</span>
							</span>
							<span class="text-[12px]" style="color: var(--fg-subtle);">{hint}</span>
						}.into_any()
					} else {
						view! {
							<span class="text-[28px]">"📄"</span>
							<span class="text-[14px] font-medium" style="color: var(--fg-default);">
								{current}
							</span>
						}.into_any()
					}
				}}
			</div>
		</div>
	}
}
