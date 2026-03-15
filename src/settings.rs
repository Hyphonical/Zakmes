use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct AppSettings {
	pub code_font_size: (ReadSignal<u32>, WriteSignal<u32>),
	pub auto_copy: (ReadSignal<bool>, WriteSignal<bool>),
	pub wrap_lines: (ReadSignal<bool>, WriteSignal<bool>),
}

fn read_local(key: &str) -> Option<String> {
	web_sys::window()
		.and_then(|w| w.local_storage().ok().flatten())
		.and_then(|s| s.get_item(key).ok().flatten())
}

fn write_local(key: &str, val: &str) {
	if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
		let _ = s.set_item(key, val);
	}
}

pub fn provide_settings() {
	let font = read_local("settings_font_size")
		.and_then(|v| v.parse().ok())
		.unwrap_or(13u32);
	let auto = read_local("settings_auto_copy")
		.map(|v| v == "true")
		.unwrap_or(false);
	let wrap = read_local("settings_wrap_lines")
		.map(|v| v == "true")
		.unwrap_or(true);

	let (font_r, font_w) = signal(font);
	let (auto_r, auto_w) = signal(auto);
	let (wrap_r, wrap_w) = signal(wrap);

	Effect::new(move |_| write_local("settings_font_size", &font_r.get().to_string()));
	Effect::new(move |_| write_local("settings_auto_copy", &auto_r.get().to_string()));
	Effect::new(move |_| write_local("settings_wrap_lines", &wrap_r.get().to_string()));

	provide_context(AppSettings {
		code_font_size: (font_r, font_w),
		auto_copy: (auto_r, auto_w),
		wrap_lines: (wrap_r, wrap_w),
	});
}

pub fn use_settings() -> AppSettings {
	expect_context::<AppSettings>()
}
