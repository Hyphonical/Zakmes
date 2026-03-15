use leptos::prelude::*;
use leptos_icons::Icon;

#[derive(Clone)]
pub enum ToastKind {
	Info,
	Success,
	Warning,
	Error,
}

#[derive(Clone)]
pub struct Toast {
	pub id: u64,
	pub kind: ToastKind,
	pub message: String,
}

#[derive(Clone, Copy)]
pub struct Toaster {
	signal: RwSignal<Vec<Toast>>,
	counter: RwSignal<u64>,
}

impl Toaster {
	pub fn push(&self, kind: ToastKind, message: impl Into<String>) {
		let id = self.counter.get_untracked();
		self.counter.set(id + 1);

		self.signal.update(|toasts| {
			toasts.push(Toast {
				id,
				kind,
				message: message.into(),
			});
		});

		// Auto-dismiss after 4 seconds
		let signal = self.signal;
		wasm_bindgen_futures::spawn_local(async move {
			let promise = js_sys::Promise::new(&mut |resolve, _| {
				if let Some(window) = web_sys::window() {
					let _ = window
						.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 4000);
				}
			});
			let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
			signal.update(|toasts| toasts.retain(|t| t.id != id));
		});
	}

	pub fn info(&self, msg: impl Into<String>) {
		self.push(ToastKind::Info, msg);
	}

	pub fn success(&self, msg: impl Into<String>) {
		self.push(ToastKind::Success, msg);
	}

	pub fn warning(&self, msg: impl Into<String>) {
		self.push(ToastKind::Warning, msg);
	}

	pub fn error(&self, msg: impl Into<String>) {
		self.push(ToastKind::Error, msg);
	}

	fn dismiss(&self, id: u64) {
		self.signal.update(|toasts| toasts.retain(|t| t.id != id));
	}
}

pub fn provide_toaster() {
	let toaster = Toaster {
		signal: RwSignal::new(Vec::new()),
		counter: RwSignal::new(0),
	};
	provide_context(toaster);
}

pub fn use_toast() -> Toaster {
	expect_context::<Toaster>()
}

#[component]
pub fn ToastContainer() -> impl IntoView {
	let toaster = use_toast();

	view! {
		<div
			class="fixed bottom-0 right-0 z-50 flex flex-col gap-2 p-4"
			style="pointer-events: none; max-width: 420px; width: 100%;"
		>
			<For
				each=move || toaster.signal.get()
				key=|t| t.id
				let:toast
			>
				<ToastItem toast=toast toaster=toaster/>
			</For>
		</div>
	}
}

#[component]
fn ToastItem(toast: Toast, toaster: Toaster) -> impl IntoView {
	let id = toast.id;
	let (icon, border_color, icon_color) = match &toast.kind {
		ToastKind::Info => (icondata::OcInfoSm, "var(--accent-fg)", "var(--accent-fg)"),
		ToastKind::Success => (
			icondata::OcCheckSm,
			"var(--success-fg)",
			"var(--success-fg)",
		),
		ToastKind::Warning => (
			icondata::OcAlertSm,
			"var(--attention-fg)",
			"var(--attention-fg)",
		),
		ToastKind::Error => (
			icondata::OcXCircleSm,
			"var(--danger-fg)",
			"var(--danger-fg)",
		),
	};

	view! {
		<div
			class="flex items-start gap-3 px-4 py-3 rounded-md text-sm animate-slide-in"
			style=format!(
				"pointer-events: auto; background: var(--page-bg); border: 1px solid var(--border-default); border-left: 3px solid {border_color}; box-shadow: 0 4px 12px rgba(0,0,0,0.15); color: var(--fg-default);"
			)
		>
			<span class="mt-0.5 shrink-0" style=format!("color: {icon_color};")>
				<Icon icon=icon width="16" height="16"/>
			</span>
			<span class="flex-1">{toast.message.clone()}</span>
			<button
				class="shrink-0 mt-0.5"
				style="color: var(--fg-muted); cursor: pointer; background: none; border: none; padding: 0;"
				on:click=move |_| toaster.dismiss(id)
			>
				<Icon icon=icondata::OcXSm width="16" height="16"/>
			</button>
		</div>
	}
}
