use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;

use crate::registry::*;

use crate::tools::base64_codec::Base64Codec;
use crate::tools::color_converter::ColorConverter;
use crate::tools::diff_viewer::DiffViewer;
use crate::tools::hash_generator::HashGenerator;
use crate::tools::json_viewer::JsonViewer;
use crate::tools::lorem_generator::LoremGenerator;
use crate::tools::text_analyzer::TextAnalyzer;
use crate::tools::url_encoder::UrlEncoder;
use crate::tools::uuid_generator::UuidGenerator;

#[component]
pub fn App() -> impl IntoView {
	view! {
		<Router>
			<Nav />
			<main>
				<Routes fallback=|| view! { <NotFound /> }>
					<Route path=path!("/") view=HomePage />
					// Text
					<Route path=path!("/text/diff") view=DiffViewer />
					<Route path=path!("/text/analyzer") view=TextAnalyzer />
					// Data
					<Route path=path!("/data/json") view=JsonViewer />
					<Route path=path!("/data/uuid") view=UuidGenerator />
					<Route path=path!("/data/hash") view=HashGenerator />
					// Encoding
					<Route path=path!("/encoding/base64") view=Base64Codec />
					<Route path=path!("/encoding/url") view=UrlEncoder />
					// Web
					<Route path=path!("/web/color") view=ColorConverter />
					<Route path=path!("/web/lorem") view=LoremGenerator />
				</Routes>
			</main>
		</Router>
	}
}

#[component]
fn Nav() -> impl IntoView {
	view! {
		<nav
			class="sticky top-0 z-50 h-16 flex items-center px-4 lg:px-6"
			style="background: var(--header-bg); border-bottom: 1px solid var(--header-border);"
		>
			<div class="flex items-center justify-between w-full max-w-[1280px] mx-auto">
				<a
					href="/"
					class="flex items-center gap-2 no-underline"
					style="color: var(--fg-default);"
				>
					<span class="text-[20px]">"🔪"</span>
					<span class="font-semibold text-[16px]">"Zakmes"</span>
				</a>
				<div class="flex items-center gap-2">
					<a
						href="https://github.com/Hyphonical/Zakmes"
						target="_blank"
						class="flex items-center justify-center w-8 h-8 rounded-[6px] no-underline"
						style="background: var(--btn-bg); border: 1px solid var(--btn-border); color: var(--btn-text);"
					>
						<svg class="w-4 h-4 fill-current" viewBox="0 0 16 16">
							<path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z" />
						</svg>
					</a>
				</div>
			</div>
		</nav>
	}
}

#[component]
fn HomePage() -> impl IntoView {
	let tools = all_tools();
	let (search, set_search) = signal(String::new());
	let (active_cat, set_active_cat) = signal(None::<Category>);

	let filtered_tools = move || {
		let q = search.get().to_lowercase();
		let cat = active_cat.get();
		tools
			.iter()
			.copied()
			.filter(|t| {
				if let Some(c) = cat {
					if t.category != c {
						return false;
					}
				}
				if q.is_empty() {
					return true;
				}
				t.name.to_lowercase().contains(&q)
					|| t.description.to_lowercase().contains(&q)
					|| t.keywords.iter().any(|k| k.contains(q.as_str()))
			})
			.collect::<Vec<_>>()
	};

	view! {
		<div class="max-w-[1280px] mx-auto px-4 lg:px-6">
			<div class="text-center pt-16 pb-4">
				<h1
					class="text-[32px] font-bold tracking-tight mb-2"
					style="color: var(--fg-default);"
				>
					"Free developer tools."
				</h1>
				<p
					class="text-[16px] max-w-[480px] mx-auto"
					style="color: var(--fg-muted);"
				>
					"No signups, no ads, no tracking. Everything runs locally in your browser via WebAssembly."
				</p>
				<div
					class="inline-flex items-center gap-1.5 mt-4 px-3 py-1 rounded-[2em] text-[12px] font-medium"
					style="background: var(--accent-subtle); color: var(--accent-fg);"
				>
					"🤖 Also available as an MCP server for AI assistants"
				</div>
			</div>

			<div class="max-w-[544px] mx-auto mt-6 mb-6 relative">
				<svg
					class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 pointer-events-none"
					style="color: var(--fg-subtle);"
					fill="none"
					stroke="currentColor"
					viewBox="0 0 16 16"
				>
					<path d="M10.68 11.74a6 6 0 0 1-7.922-8.982 6 6 0 0 1 8.982 7.922l3.04 3.04a.749.749 0 0 1-.326 1.275.749.749 0 0 1-.734-.215ZM11.5 7a4.499 4.499 0 1 0-8.997 0A4.499 4.499 0 0 0 11.5 7Z" />
				</svg>
				<input
					type="text"
					placeholder="Find a tool..."
					class="w-full h-10 pl-9 pr-12 text-[14px] rounded-[6px] outline-none"
					style="background: var(--control-bg); border: 1px solid var(--control-border); color: var(--fg-default);"
					on:input=move |ev| {
						set_search.set(event_target_value(&ev));
					}
				/>
			</div>

			<div class="flex flex-wrap justify-center gap-1.5 mb-8">
				<button
					class="h-8 px-3 text-[14px] font-medium rounded-[6px] cursor-pointer"
					style=move || {
						if active_cat.get().is_none() {
							"background: var(--accent-emphasis); color: var(--fg-on-emphasis); border: 1px solid var(--accent-emphasis); font-family: inherit;"
						} else {
							"background: var(--btn-bg); color: var(--btn-text); border: 1px solid var(--btn-border); font-family: inherit;"
						}
					}
					on:click=move |_| set_active_cat.set(None)
				>
					"All"
				</button>
				{Category::all()
					.iter()
					.map(|cat| {
						let cat = *cat;
						view! {
							<button
								class="h-8 px-3 text-[14px] font-medium rounded-[6px] cursor-pointer"
								style=move || {
									if active_cat.get() == Some(cat) {
										"background: var(--accent-emphasis); color: var(--fg-on-emphasis); border: 1px solid var(--accent-emphasis); font-family: inherit;"
									} else {
										"background: var(--btn-bg); color: var(--btn-text); border: 1px solid var(--btn-border); font-family: inherit;"
									}
								}
								on:click=move |_| set_active_cat.set(Some(cat))
							>
								{cat.label()}
							</button>
						}
					})
					.collect::<Vec<_>>()}
			</div>

			{move || {
				let tools = filtered_tools();
				Category::all()
					.iter()
					.filter_map(|cat| {
						let cat_tools: Vec<&ToolMeta> =
							tools.iter().copied().filter(|t| t.category == *cat).collect();
						if cat_tools.is_empty() {
							return None;
						}
						Some(view! {
							<div class="mb-8">
								<div
									class="flex items-center gap-2 mb-3 pb-2"
									style="border-bottom: 1px solid var(--border-muted);"
								>
									<span
										class="text-[14px] font-semibold"
										style="color: var(--fg-default);"
									>
										{cat.label()}
									</span>
									<span
										class="inline-flex items-center justify-center min-w-[20px] h-5 px-1.5 text-[12px] font-medium rounded-[10px]"
										style="background: var(--counter-bg); color: var(--fg-default);"
									>
										{cat_tools.len().to_string()}
									</span>
								</div>
								<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
									{cat_tools
										.into_iter()
										.map(|tool| {
											let path = tool.path();
											view! {
												<a
													href={path}
													class="block p-4 rounded-[6px] no-underline group"
													style="background: var(--page-bg-subtle); border: 1px solid var(--border-default); color: inherit;"
												>
													<div class="flex items-center gap-2 mb-1.5">
														<span
															class="flex items-center justify-center w-7 h-7 text-[14px] rounded-[6px]"
															style="background: var(--page-bg-inset);"
														>
															{tool.icon}
														</span>
														<span
															class="text-[14px] font-semibold"
															style="color: var(--accent-fg);"
														>
															{tool.name}
														</span>
													</div>
													<p
														class="text-[12px]"
														style="color: var(--fg-muted);"
													>
														{tool.description}
													</p>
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

		<footer
			class="mt-12 py-6 px-6 text-center"
			style="border-top: 1px solid var(--border-muted);"
		>
			<p class="text-[12px]" style="color: var(--fg-subtle);">
				"Zakmes — Free developer toolkit built with Rust and WebAssembly 🇧🇪"
			</p>
		</footer>
	}
}

#[component]
fn NotFound() -> impl IntoView {
	view! {
		<div class="max-w-[960px] mx-auto px-4 py-16 text-center">
			<h1
				class="text-[32px] font-bold mb-2"
				style="color: var(--fg-default);"
			>
				"404"
			</h1>
			<p class="text-[16px] mb-4" style="color: var(--fg-muted);">
				"Tool not found."
			</p>
			<a
				href="/"
				class="text-[14px] no-underline"
				style="color: var(--accent-fg);"
			>
				"← Back to all tools"
			</a>
		</div>
	}
}
