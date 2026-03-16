use crate::registry::ToolMeta;
use crate::toast::use_toast;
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
				<div class="flex items-center gap-1.5 mt-2">
					<span
						class="inline-block w-2 h-2 rounded-full"
						style=format!("background: {};", meta.connectivity.icon_color())
					/>
					<span class="text-xs" style="color: var(--fg-muted);">
						{meta.connectivity.label()}
					</span>
				</div>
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
		let toast = use_toast();
		if let Some(window) = web_sys::window() {
			let text = value.get();
			let _ = window.navigator().clipboard().write_text(&text);
		}

		toast.success("Copied to clipboard");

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
		if let Some(target) = ev.target()
			&& let Some(input) = target.dyn_ref::<web_sys::HtmlInputElement>()
			&& let Some(files) = input.files()
			&& let Some(file) = files.get(0)
		{
			process_file(file);
		}
	};

	let on_drop = move |ev: DragEvent| {
		ev.prevent_default();
		set_is_dragging.set(false);
		if let Some(dt) = ev.data_transfer()
			&& let Some(files) = dt.files()
			&& let Some(file) = files.get(0)
		{
			process_file(file);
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

#[component]
pub fn ImagePreview(
	#[prop(into)] src: Signal<Option<String>>,
	#[prop(optional, into)] label: Option<&'static str>,
	#[prop(optional)] transparent: bool,
) -> impl IntoView {
	let bg_style = if transparent {
		"background: repeating-conic-gradient(#80808020 0% 25%, transparent 0% 50%) 0 0 / 16px 16px;"
	} else {
		""
	};

	view! {
		<Show when=move || src.get().is_some()>
			<div>
				{label.map(|l| view! {
					<p class="text-xs mb-1" style="color: var(--fg-muted);">{l}</p>
				})}
				<div
					class="rounded overflow-hidden"
					style=format!("border: 1px solid var(--border-default); {bg_style}")
				>
					<img
						src=move || src.get().unwrap_or_default()
						class="w-full object-contain"
						style="max-height: 24rem;"
					/>
				</div>
			</div>
		</Show>
	}
}

#[component]
pub fn DownloadButton(
	#[prop(into)] href: Signal<String>,
	#[prop(into)] filename: String,
	#[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
	let display = label.unwrap_or_else(|| "Download".to_string());

	view! {
		<a
			href=move || href.get()
			download=filename
			class="btn-base btn-primary btn-sm inline-flex items-center gap-1.5"
		>
			<Icon icon=icondata::LuDownload width="16" height="16"/>
			{display}
		</a>
	}
}

#[component]
pub fn ProgressBar(
	#[prop(into)] value: Signal<f64>,
	#[prop(into, optional)] label: Option<Signal<String>>,
) -> impl IntoView {
	let is_indeterminate = move || value.get() < 0.0;
	let width_str = move || format!("{}%", (value.get().clamp(0.0, 1.0) * 100.0) as u32);

	view! {
		<div class="flex flex-col gap-1.5">
			{label.map(|l| view! {
				<div class="flex justify-between text-xs" style="color: var(--fg-muted);">
					<span>{move || l.get()}</span>
					<Show when=move || !is_indeterminate()>
						<span>{move || format!("{}%", (value.get().clamp(0.0, 1.0) * 100.0) as u32)}</span>
					</Show>
				</div>
			})}
			<div class="w-full rounded-full overflow-hidden" style="height: 6px; background: var(--border-default);">
				{move || if is_indeterminate() {
					view! {
						<div
							class="animate-pulse rounded-full"
							style="width: 40%; height: 100%; background: var(--accent-fg);"
						/>
					}.into_any()
				} else {
					view! {
						<div
							class="rounded-full"
							style=move || format!(
								"width: {}; height: 100%; background: var(--accent-fg); transition: width 0.3s ease;",
								width_str()
							)
						/>
					}.into_any()
				}}
			</div>
		</div>
	}
}

#[derive(Clone, Copy, PartialEq)]
enum CompDrag {
	None,
	Slider,
	Pan {
		sx: f64,
		sy: f64,
		spx: f64,
		spy: f64,
	},
}

#[component]
pub fn ImageCompare(
	#[prop(into)] before: Signal<String>,
	#[prop(into)] after: Signal<String>,
	#[prop(optional)] before_label: Option<&'static str>,
	#[prop(optional)] after_label: Option<&'static str>,
) -> impl IntoView {
	let (pos, set_pos) = signal(50.0f64);
	let (zoom, set_zoom) = signal(1.0f64);
	let (pan_x, set_pan_x) = signal(0.0f64);
	let (pan_y, set_pan_y) = signal(0.0f64);
	let (drag, set_drag) = signal(CompDrag::None);

	let vp = NodeRef::<leptos::html::Div>::new();
	let bl = before_label.unwrap_or("Before");
	let al = after_label.unwrap_or("After");

	let get_rect = move || vp.get().map(|e| e.get_bounding_client_rect());

	let move_slider = move |client_x: f64| {
		if let Some(r) = get_rect() {
			set_pos.set(((client_x - r.left()) / r.width() * 100.0).clamp(0.5, 99.5));
		}
	};

	// Non-passive wheel listener so preventDefault stops page scroll
	Effect::new(move || {
		let Some(node) = vp.get() else { return };
		let cb = wasm_bindgen::closure::Closure::wrap(Box::new(move |ev: web_sys::WheelEvent| {
			ev.prevent_default();
			let Some(r) = get_rect() else { return };

			let factor = if ev.delta_y() < 0.0 { 1.15 } else { 1.0 / 1.15 };
			let old_z = zoom.get();
			let new_z = (old_z * factor).clamp(1.0, 20.0);

			// Zoom toward cursor position
			let cx = ev.client_x() as f64 - r.left();
			let cy = ev.client_y() as f64 - r.top();
			let ratio = new_z / old_z;

			set_pan_x.set(cx - (cx - pan_x.get()) * ratio);
			set_pan_y.set(cy - (cy - pan_y.get()) * ratio);
			set_zoom.set(new_z);
		}) as Box<dyn FnMut(_)>);

		let opts = web_sys::AddEventListenerOptions::new();
		opts.set_passive(false);
		let _ = node.add_event_listener_with_callback_and_add_event_listener_options(
			"wheel",
			cb.as_ref().unchecked_ref(),
			&opts,
		);
		cb.forget();
	});

	let on_down = move |ev: web_sys::PointerEvent| {
		ev.prevent_default();
		let Some(r) = get_rect() else { return };

		let x = ev.client_x() as f64 - r.left();
		let slider_x = pos.get() / 100.0 * r.width();

		// Near the slider handle, or not zoomed → slider drag
		// Away from slider + zoomed → pan drag
		if (x - slider_x).abs() < 20.0 || zoom.get() <= 1.01 {
			set_drag.set(CompDrag::Slider);
			move_slider(ev.client_x() as f64);
		} else {
			set_drag.set(CompDrag::Pan {
				sx: ev.client_x() as f64,
				sy: ev.client_y() as f64,
				spx: pan_x.get(),
				spy: pan_y.get(),
			});
		}

		if let Some(n) = vp.get() {
			let _ = n.set_pointer_capture(ev.pointer_id());
		}
	};

	let on_move = move |ev: web_sys::PointerEvent| match drag.get() {
		CompDrag::None => {}
		CompDrag::Slider => {
			ev.prevent_default();
			move_slider(ev.client_x() as f64);
		}
		CompDrag::Pan { sx, sy, spx, spy } => {
			ev.prevent_default();
			set_pan_x.set(spx + ev.client_x() as f64 - sx);
			set_pan_y.set(spy + ev.client_y() as f64 - sy);
		}
	};

	let on_up = move |_: web_sys::PointerEvent| {
		set_drag.set(CompDrag::None);
	};

	let on_dblclick = move |_: web_sys::MouseEvent| {
		set_zoom.set(1.0);
		set_pan_x.set(0.0);
		set_pan_y.set(0.0);
	};

	// Shared transform applied to both image layers
	let tf = move || {
		format!(
			"transform-origin: 0 0; transform: translate({}px,{}px) scale({});",
			pan_x.get(),
			pan_y.get(),
			zoom.get()
		)
	};

	let cursor = move || match drag.get() {
		CompDrag::Slider => "col-resize",
		CompDrag::Pan { .. } => "grabbing",
		_ if zoom.get() > 1.01 => "grab",
		_ => "col-resize",
	};

	view! {
		<div class="flex flex-col gap-2">
			<div
				node_ref=vp
				class="relative select-none rounded overflow-hidden"
				style=move || format!(
					"border: 1px solid var(--border-default); cursor: {}; height: 500px; background: #111;",
					cursor()
				)
				on:pointerdown=on_down
				on:pointermove=on_move
				on:pointerup=on_up
				on:dblclick=on_dblclick
			>
				// ── After layer (full viewport) ──
				<div class="absolute inset-0 overflow-hidden">
					<div class="w-full h-full" style=move || tf()>
						<img
							src=move || after.get()
							draggable="false"
							class="w-full h-full"
							style="object-fit: contain; pointer-events: none;"
						/>
					</div>
				</div>

				// ── Before layer (clipped at slider position) ──
				<div
					class="absolute top-0 left-0 bottom-0 overflow-hidden"
					style=move || format!("width: {}%;", pos.get())
				>
					// Inner div spans full viewport width so the image
					// aligns exactly with the after layer
					<div
						class="h-full"
						style=move || format!(
							"width: {}%; {}",
							10000.0 / pos.get().max(0.5),
							tf()
						)
					>
						<img
							src=move || before.get()
							draggable="false"
							class="w-full h-full"
							style="object-fit: contain; pointer-events: none;"
						/>
					</div>
				</div>

				// ── Slider line ──
				<div
					class="absolute top-0 bottom-0 pointer-events-none"
					style=move || format!(
						"left: {}%; transform: translateX(-50%); width: 2px; background: white; box-shadow: 0 0 8px rgba(0,0,0,0.6);",
						pos.get()
					)
				/>

				// ── Slider handle ──
				<div
					class="absolute pointer-events-none"
					style=move || format!(
						"left: {}%; top: 50%; transform: translate(-50%, -50%);",
						pos.get()
					)
				>
					<div
						class="flex items-center justify-center rounded-full"
						style="width: 36px; height: 36px; background: white; box-shadow: 0 2px 8px rgba(0,0,0,0.4);"
					>
						<svg width="16" height="16" viewBox="0 0 16 16" fill="none">
							<path d="M5 3L1 8L5 13" stroke="#555" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
							<path d="M11 3L15 8L11 13" stroke="#555" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
						</svg>
					</div>
				</div>

				// ── Labels ──
				<div
					class="absolute top-3 left-3 text-xs font-medium px-2 py-1 rounded pointer-events-none"
					style="background: rgba(0,0,0,0.65); color: white; backdrop-filter: blur(4px);"
				>{bl}</div>
				<div
					class="absolute top-3 right-3 text-xs font-medium px-2 py-1 rounded pointer-events-none"
					style="background: rgba(0,0,0,0.65); color: white; backdrop-filter: blur(4px);"
				>{al}</div>

				// ── Zoom badge (click to reset) ──
				<Show when=move || { zoom.get() > 1.01 }>
					<button
						class="absolute bottom-3 right-3 text-xs font-mono px-2 py-1 rounded"
						style="background: rgba(0,0,0,0.65); color: white; border: 1px solid rgba(255,255,255,0.15); cursor: pointer; backdrop-filter: blur(4px);"
						on:click=move |_| {
							set_zoom.set(1.0);
							set_pan_x.set(0.0);
							set_pan_y.set(0.0);
						}
						title="Reset zoom"
					>
						{move || format!("{}%", (zoom.get() * 100.0).round() as u32)}
						" ×"
					</button>
				</Show>
			</div>

			<p class="text-xs" style="color: var(--fg-muted);">
				"Drag slider to compare · Scroll to zoom · Drag to pan when zoomed · Double-click to reset"
			</p>
		</div>
	}
}

#[component]
pub fn Toggle(
	#[prop(into)] checked: Signal<bool>,
	set_checked: WriteSignal<bool>,
) -> impl IntoView {
	view! {
		<button
			class="toggle-track"
			role="switch"
			aria-checked=move || if checked.get() { "true" } else { "false" }
			on:click=move |_| set_checked.set(!checked.get())
		>
			<span class="toggle-knob" />
		</button>
	}
}
