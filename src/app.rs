use crate::registry::*;
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::components::*;
use leptos_router::hooks::use_params_map;
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
	view! {
		<Router>
			<div class="min-h-screen flex flex-col">
				<Nav />
				<main class="flex-1 w-full max-w-5xl mx-auto px-4 py-8">
					<Routes fallback=|| view! { <NotFound /> }>
						<Route path=path!("/") view=HomePage />
						// Dynamic category route
						<Route path=path!("/:category") view=CategoryPage />

						// Text
						<Route path=path!("/text/text-analyzer") view=crate::tools::text::text_analyzer::TextAnalyzer />
						<Route path=path!("/text/case") view=crate::tools::text::case_converter::CaseConverter />
						<Route path=path!("/text/diff") view=crate::tools::text::diff_viewer::DiffViewer />
						<Route path=path!("/text/lorem") view=crate::tools::text::lorem_generator::LoremGenerator />
						<Route path=path!("/text/string-escape") view=crate::tools::text::string_escape::StringEscape />
						<Route path=path!("/text/regex") view=crate::tools::text::regex_tester::RegexTester />
						<Route path=path!("/text/markdown-preview") view=crate::tools::text::markdown_preview::MarkdownPreview />

						// Data
						<Route path=path!("/data/json") view=crate::tools::data::json_viewer::JsonViewer />
						<Route path=path!("/data/uuid") view=crate::tools::data::uuid_generator::UuidGenerator />
						<Route path=path!("/data/hash") view=crate::tools::data::hash_generator::HashGenerator />
						<Route path=path!("/data/serialization-converter") view=crate::tools::data::serialization_converter::SerializationConverter />

						// Encoding
						<Route path=path!("/encoding/base64") view=crate::tools::encoding::base64_codec::Base64Codec />
						<Route path=path!("/encoding/url") view=crate::tools::encoding::url_encoder::UrlEncoder />
						<Route path=path!("/encoding/jwt") view=crate::tools::encoding::jwt_decoder::JwtDecoder />
						<Route path=path!("/encoding/base-converter") view=crate::tools::encoding::number_base_converter::NumberBaseConverter />
						<Route path=path!("/encoding/password") view=crate::tools::encoding::password_generator::PasswordGenerator />
						<Route path=path!("/encoding/qr-generator") view=crate::tools::encoding::qr_generator::QrGenerator />

						// Web
						<Route path=path!("/web/color") view=crate::tools::web::color_converter::ColorConverter />
						<Route path=path!("/web/unit-converter") view=crate::tools::web::unit_converter::UnitConverter />

						// Media
						<Route path=path!("/media/converter") view=crate::tools::media::image_converter::ImageConverter />
						<Route path=path!("/media/optimizer") view=crate::tools::media::image_optimizer::ImageOptimizer />

						// Time
						<Route path=path!("/time/timestamp") view=crate::tools::time::timestamp_converter::TimestampConverter />

						// DevOps
						<Route path=path!("/devops/docker-compose") view=crate::tools::devops::docker_compose::DockerCompose />
						<Route path=path!("/devops/chmod-calculator") view=crate::tools::devops::chmod_calculator::ChmodCalculator />
					</Routes>
				</main>
				<Footer />
			</div>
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
				<Icon icon=icondata::LuPocketKnife />
				<span>"Zakmes"</span>
			</a>
			<div class="flex items-center gap-1">
				<button class="btn-base btn-invisible" on:click=toggle title="Toggle theme">
					{move || {
						if theme.get() == "dark" {
							view! { <Icon icon=icondata::OcSunSm /> }.into_any()
						} else {
							view! { <Icon icon=icondata::OcMoonSm /> }.into_any()
						}
					}}
				</button>
				<a
					href="https://github.com/Hyphonical/Zakmes"
					target="_blank"
					rel="noopener"
					class="btn-base btn-invisible no-underline"
					title="View on GitHub"
				>
					<Icon icon=icondata::OcMarkGithubSm />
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
	view! { <Catalog /> }
}

#[component]
fn CategoryPage() -> impl IntoView {
	let params = use_params_map();

	let category = move || {
		let map = params.read();
		match map.get("category") {
			Some(slug) => Category::from_slug(&slug),
			None => None,
		}
	};

	view! {
		{move || match category() {
			Some(cat) => view! { <Catalog category_filter=cat /> }.into_any(),
			None => view! { <NotFound /> }.into_any(),
		}}
	}
}

#[component]
fn Catalog(#[prop(optional)] category_filter: Option<Category>) -> impl IntoView {
	let (query, set_query) = signal(String::new());

	let filtered = move || {
		let q = query.get().to_lowercase();
		let mut tools = all_tools();

		if let Some(cat) = category_filter {
			tools.retain(|t| t.category == cat);
		}

		if !q.is_empty() {
			tools.retain(|t| {
				t.name.to_lowercase().contains(&q)
					|| t.description.to_lowercase().contains(&q)
					|| t.keywords.iter().any(|k| k.contains(&q))
			});
		}
		tools
	};

	let title = category_filter
		.map(|c| format!("{} Tools", c.label()))
		.unwrap_or_else(|| "Developer Toolkit".to_string());

	let subtitle = category_filter
		.map(|c| {
			format!(
				"Free {} utilities that run entirely in your browser.",
				c.label().to_lowercase()
			)
		})
		.unwrap_or_else(|| {
			"Free tools that run entirely in your browser. No signups, no tracking, no server."
				.to_string()
		});

	let categories_to_show = match category_filter {
		Some(cat) => vec![cat],
		None => Category::all().to_vec(),
	};

	view! {
		<div>
			<div class="mb-8">
				{if category_filter.is_some() {
					Some(view! {
						<div class="mb-2">
							<a href="/" class="text-sm no-underline hover:underline" style="color: var(--accent-fg);">
								"← All tools"
							</a>
						</div>
					})
				} else {
					None
				}}
				<h2 class="text-2xl font-bold mb-1">{title}</h2>
				<p class="text-base" style="color: var(--fg-muted);">
					{subtitle}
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
				categories_to_show
					.iter()
					.filter_map(|cat| {
						let cat_tools: Vec<_> = tools
							.iter()
							.filter(|t| t.category == *cat)
							.copied()
							.collect();

						if cat_tools.is_empty() {
							return None;
						}

						let count = cat_tools.len();

						Some(view! {
							<div class="mb-8">
								{if category_filter.is_none() {
									Some(view! {
										<div
											class="flex items-center gap-2 mb-3 pb-2"
											style="border-bottom: 1px solid var(--border-default);"
										>
											<h3 class="text-base font-semibold">{cat.label()}</h3>
											<span class="badge">{count.to_string()}</span>
										</div>
									})
								} else {
									None
								}}

								<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
									{cat_tools
										.into_iter()
										.map(|tool| {
											view! {
												<a href={tool.path()} class="tool-card">
													<div class="flex items-start gap-3">
														<span class="mt-0.5" style="color: var(--fg-muted);">
															<Icon icon=tool.icon />
														</span>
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

#[component]
fn Footer() -> impl IntoView {
	view! {
		<footer
			class="py-6 text-center text-sm"
			style="color: var(--fg-muted); border-top: 1px solid var(--border-default);"
		>
			"Built with Rust & WebAssembly. "
			<a
				href="https://github.com/Hyphonical/Zakmes"
				target="_blank"
				rel="noopener"
				class="no-underline hover:underline"
				style="color: var(--accent-fg);"
			>
				"View source on GitHub"
			</a>
		</footer>
	}
}
