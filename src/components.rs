use crate::registry::ToolMeta;
use leptos::ev::{DragEvent, Event};
use leptos::prelude::*;
use leptos_icons::Icon;
use wasm_bindgen::JsCast;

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
				style="flex: 1; min-height: 0; background: var(--page-bg); color: var(--fg-default); border: none;"
				placeholder=placeholder
				spellcheck="false"
				prop:value=move || value.get()
				on:input=move |ev| set_value.set(event_target_value(&ev))
			/>
		</div>
	}
}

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
				style="flex: 1; min-height: 0; background: var(--page-bg); color: var(--fg-default); margin: 0;"
			>
				{move || value.get()}
			</pre>
		</div>
	}
}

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

#[component]
pub fn ValueRow(
	label: &'static str,
	value: Signal<String>,
	#[prop(into, optional)] copy_value: Option<Signal<String>>,
	#[prop(into, optional)] prefix: Option<&'static str>,
	#[prop(into, optional)] label_width: Option<&'static str>,
) -> impl IntoView {
	let text_to_copy = copy_value.unwrap_or(value);
	let width = label_width.unwrap_or("100px");

	view! {
		<div
			class="flex items-center gap-3 px-3 py-2"
			style="border-bottom: 1px solid var(--border-default);"
		>
			<span
				class="text-xs font-medium shrink-0"
				style=format!("width: {}; color: var(--fg-muted);", width)
			>
				{label}
			</span>
			<span
				class="font-mono text-[13px] break-all flex-1 select-all"
				style="color: var(--fg-default);"
			>
				{move || {
					let v = value.get();
					if v.is_empty() {
						"\u{00a0}".to_string()
					} else if let Some(p) = prefix {
						format!("{}{}", p, v)
					} else {
						v
					}
				}}
			</span>
			<CopyButton value=text_to_copy />
		</div>
	}
}

#[component]
pub fn FileDropZone(
	on_file: Callback<(String, Vec<u8>)>,
	#[prop(optional, into)] accept: Option<String>,
	#[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
	let (is_dragging, set_is_dragging) = signal(false);
	let label_text = label.unwrap_or_else(|| "Click or drag a file here".to_string());

	let process_file = move |file: web_sys::File| {
		let name = file.name();
		let promise = file.array_buffer();

		wasm_bindgen_futures::spawn_local(async move {
			let result = wasm_bindgen_futures::JsFuture::from(promise).await;
			if let Ok(buffer) = result {
				let array = js_sys::Uint8Array::new(&buffer);
				let bytes = array.to_vec();
				on_file.run((name, bytes));
			}
		});
	};

	let on_change = move |ev: Event| {
		if let Some(target) = ev.target() {
			if let Some(input) = target.dyn_ref::<web_sys::HtmlInputElement>() {
				if let Some(files) = input.files() {
					if let Some(file) = files.get(0) {
						process_file(file);
					}
				}
			}
		}
	};

	let on_drop = move |ev: DragEvent| {
		ev.prevent_default();
		set_is_dragging.set(false);
		if let Some(dt) = ev.data_transfer() {
			if let Some(files) = dt.files() {
				if let Some(file) = files.get(0) {
					process_file(file);
				}
			}
		}
	};

	view! {
		<label
			class="dropzone"
			data-dragging=move || is_dragging.get().to_string()
			on:dragover=move |ev: DragEvent| { ev.prevent_default(); set_is_dragging.set(true); }
			on:dragleave=move |_| set_is_dragging.set(false)
			on:drop=on_drop
		>
			// Changed icon to something that definitely exists
			<Icon icon=icondata::OcUploadSm />
			<span class="text-sm font-medium" style="color: var(--fg-default);">{label_text}</span>
			<input
				type="file"
				class="hidden"
				accept=accept.unwrap_or_default()
				on:change=on_change
			/>
		</label>
	}
}

#[component]
pub fn Checkbox(
	label: &'static str,
	checked: ReadSignal<bool>,
	set_checked: WriteSignal<bool>,
) -> impl IntoView {
	view! {
		<label class="flex items-center gap-2 cursor-pointer">
			<input
				type="checkbox"
				class="checkbox-primer"
				prop:checked=move || checked.get()
				on:change=move |ev| set_checked.set(event_target_checked(&ev))
			/>
			<span class="text-sm" style="color: var(--fg-default);">{label}</span>
		</label>
	}
}

#[component]
pub fn Slider(
	label: &'static str,
	min: usize,
	max: usize,
	value: ReadSignal<usize>,
	set_value: WriteSignal<usize>,
) -> impl IntoView {
	view! {
		<div class="flex flex-col gap-2">
			<div class="flex justify-between items-center">
				<label class="text-sm font-medium" style="color: var(--fg-muted);">{label}</label>
				<span class="text-sm font-mono" style="color: var(--fg-default);">
					{move || value.get().to_string()}
				</span>
			</div>
			<input
				type="range"
				class="slider-primer"
				min=min.to_string()
				max=max.to_string()
				prop:value=move || value.get().to_string()
				on:input=move |ev| {
					if let Ok(v) = event_target_value(&ev).parse::<usize>() {
						set_value.set(v);
					}
				}
			/>
		</div>
	}
}
