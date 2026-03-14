use crate::icons;
use crate::registry::*;
use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
	view! {
		<Router>
			<Nav />
			<main class="max-w-5xl mx-auto px-4 py-8">
				<Routes fallback=|| view! { <NotFound /> }>
					<Route path=path!("/") view=HomePage />
					<Route path=path!("/encoding/base64") view=crate::tools::base64_codec::Base64Codec />
					<Route path=path!("/data/json") view=crate::tools::json_viewer::JsonViewer />
					<Route path=path!("/text/text-analyzer") view=crate::tools::text_analyzer::TextAnalyzer />
				</Routes>
			</main>
		</Router>
	}
}

#[component]
fn Nav() -> impl IntoView {
	let (theme, set_theme) = signal(get_initial_theme());

	let toggle = move |_| {
		let next = if theme.get() == "dark" {
			"light".to_string()
		} else {
			"dark".to_string()
		};

		if let Some(el) = web_sys::window()
			.and_then(|w| w.document())
			.and_then(|d| d.document_element())
		{
			let _ = el.set_attribute("data-theme", &next);
		}

		if let Ok(Some(storage)) = web_sys::window()
			.map(|w| w.local_storage())
			.unwrap_or(Ok(None))
		{
			let _ = storage.set_item("theme", &next);
		}

		set_theme.set(next);
	};

	view! {
		<header
			class="flex items-center justify-between px-4 h-16"
			style="background: var(--page-bg-subtle); border-bottom: 1px solid var(--border-default);"
		>
			<a
				href="/"
				class="font-semibold text-base no-underline flex items-center gap-2"
				style="color: var(--fg-default);"
			>
				<span inner_html=icons::svg("tools") />
				<span>"Zakmes"</span>
			</a>
			<div class="flex items-center gap-1">
				<button class="btn-base btn-invisible" on:click=toggle title="Toggle theme">
					<span
						class="inline-flex"
						inner_html=move || {
							if theme.get() == "dark" {
								icons::svg("sun")
							} else {
								icons::svg("moon")
							}
						}
					/>
				</button>
				<a
					href="https://github.com/Hyphonical/Zakmes"
					target="_blank"
					rel="noopener"
					class="btn-base btn-invisible no-underline"
					title="View on GitHub"
				>
					<span inner_html=icons::svg("mark-github") />
				</a>
			</div>
		</header>
	}
}

fn get_initial_theme() -> String {
	web_sys::window()
		.and_then(|w| w.document())
		.and_then(|d| d.document_element())
		.and_then(|el| el.get_attribute("data-theme"))
		.unwrap_or_else(|| "light".to_string())
}

#[component]
fn HomePage() -> impl IntoView {
	let (query, set_query) = signal(String::new());

	let filtered = move || {
		let q = query.get().to_lowercase();
		let tools = all_tools();
		if q.is_empty() {
			return tools;
		}
		tools
			.into_iter()
			.filter(|t| {
				t.name.to_lowercase().contains(&q)
					|| t.description.to_lowercase().contains(&q)
					|| t.keywords.iter().any(|k| k.contains(&q))
			})
			.collect()
	};

	view! {
		<div>
			<div class="mb-8">
				<h2 class="text-2xl font-bold mb-1">"Developer Toolkit"</h2>
				<p class="text-base" style="color: var(--fg-muted);">
					"Free tools that run entirely in your browser. No signups, no tracking, no server."
				</p>
			</div>

			<div class="mb-8">
				<input
					class="input-primer"
					type="text"
					placeholder="Search tools..."
					style="max-width: 400px;"
					prop:value=move || query.get()
					on:input=move |ev| set_query.set(event_target_value(&ev))
				/>
			</div>

			{move || {
				let tools = filtered();
				Category::all()
					.iter()
					.filter_map(|cat| {
						let cat_tools: Vec<_> = tools
							.iter()
							.filter(|t| t.category == *cat)
							.collect();

						if cat_tools.is_empty() {
							return None;
						}

						let count = cat_tools.len();

						Some(view! {
							<div class="mb-8">
								<div
									class="flex items-center gap-2 mb-3 pb-2"
									style="border-bottom: 1px solid var(--border-default);"
								>
									<h3 class="text-base font-semibold">{cat.label()}</h3>
									<span class="badge">{count.to_string()}</span>
								</div>

								<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
									{cat_tools
										.into_iter()
										.map(|tool| {
											view! {
												<a href={tool.path()} class="tool-card">
													<div class="flex items-start gap-3">
														<span
															class="inline-flex mt-0.5"
															style="color: var(--fg-muted);"
															inner_html=icons::svg(tool.icon)
														/>
														<div>
															<div
																class="font-semibold text-sm"
																style="color: var(--accent-fg);"
															>
																{tool.name}
															</div>
															<div
																class="text-xs mt-1 leading-relaxed"
																style="color: var(--fg-muted);"
															>
																{tool.description}
															</div>
														</div>
													</div>
												</a>
											}
										})
										.collect::<Vec<_>>()}
								</div>
							</div>
						})
					})
					.collect::<Vec<_>>()
			}}
		</div>
	}
}

#[component]
fn NotFound() -> impl IntoView {
	view! {
		<div class="text-center py-16">
			<h2 class="text-xl font-semibold mb-2">"Page not found"</h2>
			<a href="/" style="color: var(--accent-fg);">"Back to homepage"</a>
		</div>
	}
}
