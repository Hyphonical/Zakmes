use leptos::prelude::*;
use leptos_icons::Icon;
use serde_json::Value;
use wasm_bindgen::JsCast;

use crate::toast::use_toast;

// ── Settings context ───────────────────────────────────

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

// ── Favorites context ──────────────────────────────────

#[derive(Clone, Copy)]
pub struct FavoritesContext {
	pub favorites: (ReadSignal<Vec<String>>, WriteSignal<Vec<String>>),
}

pub fn provide_favorites() {
	let initial: Vec<String> = read_local("favorites")
		.and_then(|v| serde_json::from_str(&v).ok())
		.unwrap_or_default();

	let (favs_r, favs_w) = signal(initial);

	Effect::new(move |_| {
		let serialized = serde_json::to_string(&favs_r.get()).unwrap_or_default();
		write_local("favorites", &serialized);
	});

	provide_context(FavoritesContext {
		favorites: (favs_r, favs_w),
	});
}

pub fn use_favorites() -> FavoritesContext {
	expect_context::<FavoritesContext>()
}

// ── Export / Import ────────────────────────────────────

fn export_all_data() -> Option<String> {
	let storage = web_sys::window()?.local_storage().ok()??;
	let len = storage.length().ok()?;
	let mut map = serde_json::Map::new();

	for i in 0..len {
		let key = storage.key(i).ok()??;
		let val = storage.get_item(&key).ok()??;
		map.insert(key, Value::String(val));
	}

	serde_json::to_string_pretty(&map).ok()
}

fn import_all_data(json: &str) -> Result<usize, String> {
	let storage = web_sys::window()
		.and_then(|w| w.local_storage().ok().flatten())
		.ok_or("Cannot access localStorage")?;

	let obj: serde_json::Map<String, Value> =
		serde_json::from_str(json).map_err(|e| format!("Invalid JSON: {e}"))?;

	let count = obj.len();
	storage.clear().map_err(|_| "Failed to clear storage")?;

	for (key, val) in &obj {
		let s = match val {
			Value::String(s) => s.clone(),
			other => other.to_string(),
		};
		storage
			.set_item(key, &s)
			.map_err(|_| format!("Failed to write key: {key}"))?;
	}

	Ok(count)
}

// ── UI Components ──────────────────────────────────────

#[component]
pub fn ExportButton() -> impl IntoView {
	let on_click = move |_| {
		let toast = use_toast();
		match export_all_data() {
			Some(json) => {
				trigger_json_download(&json, "zakmes-backup.json");
				toast.success("Data exported");
			}
			None => toast.error("Failed to export data"),
		}
	};

	view! {
		<button class="btn-base btn-default btn-sm" on:click=on_click title="Export all data">
			<Icon icon=icondata::OcUploadSm />
			"Export"
		</button>
	}
}

#[component]
pub fn ImportButton() -> impl IntoView {
	let on_change = move |ev: leptos::ev::Event| {
		let toast = use_toast();
		let Some(target) = ev.target() else { return };
		let Some(input) = target.dyn_ref::<web_sys::HtmlInputElement>() else {
			return;
		};
		let Some(files) = input.files() else { return };
		let Some(file) = files.get(0) else { return };

		let promise = file.text();
		wasm_bindgen_futures::spawn_local(async move {
			let Ok(result) = wasm_bindgen_futures::JsFuture::from(promise).await else {
				toast.error("Failed to read file");
				return;
			};
			let Some(text) = result.as_string() else {
				toast.error("Failed to read file");
				return;
			};
			match import_all_data(&text) {
				Ok(count) => {
					toast.success(&format!("Imported {count} entries — reloading"));
					if let Some(w) = web_sys::window() {
						let _ = w.location().reload();
					}
				}
				Err(e) => toast.error(&format!("Import failed: {e}")),
			}
		});
	};

	view! {
		<label
			class="btn-base btn-default btn-sm inline-flex items-center gap-1.5 cursor-pointer"
			title="Import data from backup"
		>
			<Icon icon=icondata::OcDownloadSm />
			"Import"
			<input type="file" class="hidden" accept=".json" on:change=on_change />
		</label>
	}
}

fn trigger_json_download(json: &str, filename: &str) {
	let Some(window) = web_sys::window() else {
		return;
	};
	let Some(document) = window.document() else {
		return;
	};
	let opts = web_sys::BlobPropertyBag::new();
	opts.set_type("application/json");
	let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(
		&js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(json)),
		&opts,
	) else {
		return;
	};
	let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
		return;
	};
	let Ok(a) = document.create_element("a") else {
		return;
	};
	let _ = a.set_attribute("href", &url);
	let _ = a.set_attribute("download", filename);
	let _ = a.set_attribute("style", "display:none");
	let Some(body) = document.body() else { return };
	let _ = body.append_child(&a);
	if let Some(el) = a.dyn_ref::<web_sys::HtmlElement>() {
		el.click();
	}
	let _ = body.remove_child(&a);
	let _ = web_sys::Url::revoke_object_url(&url);
}
