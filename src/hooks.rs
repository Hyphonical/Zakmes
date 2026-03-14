use leptos::prelude::*;
use std::str::FromStr;

/// A custom hook that creates a signal synchronized with both LocalStorage and the URL Query String.
pub fn use_tool_state<T>(key: &'static str, default_val: T) -> (ReadSignal<T>, WriteSignal<T>)
where
	T: FromStr + ToString + Clone + Send + Sync + 'static,
{
	let window = web_sys::window().unwrap();

	// 1. Try reading from URL Query Params first (highest priority for sharing links)
	let url_val = window.location().search().ok().and_then(|search| {
		let params = web_sys::UrlSearchParams::new_with_str(&search).ok()?;
		params.get(key)
	});

	// 2. Try reading from LocalStorage second (for returning users)
	let local_val = window
		.local_storage()
		.ok()
		.flatten()
		.and_then(|ls| ls.get_item(key).ok().flatten());

	// 3. Parse the string into type T, or use default
	let initial_str = url_val.or(local_val);
	let initial = match initial_str {
		Some(s) => s.parse::<T>().unwrap_or_else(|_| default_val.clone()),
		None => default_val.clone(),
	};

	let (state, set_state) = signal(initial);

	// 4. Create an Effect that runs every time the signal changes
	Effect::new(move || {
		let val = state.get();
		let val_str = val.to_string();

		if let Some(window) = web_sys::window() {
			// A. Save to LocalStorage
			if let Ok(Some(ls)) = window.local_storage() {
				let _ = ls.set_item(key, &val_str);
			}

			// B. Update URL Query String (only if string is relatively short to avoid browser limits)
			if val_str.len() < 2000 {
				if let Ok(location) = window.location().search() {
					if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&location) {
						params.set(key, &val_str);
						let new_search = params.to_string().as_string().unwrap_or_default();
						let new_url = format!("?{}", new_search);

						// Use replace_state so we don't break the user's "Back" button!
						if let Ok(history) = window.history() {
							let _ = history.replace_state_with_url(
								&wasm_bindgen::JsValue::NULL,
								"",
								Some(&new_url),
							);
						}
					}
				}
			}
		}
	});

	(state, set_state)
}
