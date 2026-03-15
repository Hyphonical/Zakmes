use crate::registry::*;
use crate::toast::{ToastContainer, provide_toaster};
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::components::*;
use leptos_router::hooks::use_params_map;
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
	provide_toaster();
	view! {
		<Router>
			<div class="min-h-screen flex flex-col">
				<Nav />
				<main class="flex-1 w-full max-w-5xl mx-auto px-4 py-8">
					<Routes fallback=|| view! { <NotFound /> }>
						<Route path=path!("/") view=HomePage />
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
						<Route path=path!("/media/image-converter") view=crate::tools::media::image_converter::ImageConverter />
						<Route path=path!("/media/image-optimizer") view=crate::tools::media::image_optimizer::ImageOptimizer />
						<Route path=path!("/media/bg-remover") view=crate::tools::media::bg_remover::BgRemover />
						<Route path=path!("/media/image-resizer") view=crate::tools::media::image_resizer::ImageResizer />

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
		<ToastContainer/>
	}
}

// ── Theme system ───────────────────────────────────────

struct ThemeOption {
	key: &'static str,
	label: &'static str,
	swatch: &'static str, // CSS color for the preview dot
}

const THEMES: &[ThemeOption] = &[
	ThemeOption {
		key: "light",
		label: "Light",
		swatch: "#ffffff",
	},
	ThemeOption {
		key: "dark",
		label: "Dark",
		swatch: "#0d1117",
	},
	ThemeOption {
		key: "oled",
		label: "OLED Black",
		swatch: "#000000",
	},
	ThemeOption {
		key: "nord",
		label: "Nord",
		swatch: "#2e3440",
	},
	ThemeOption {
		key: "catppuccin",
		label: "Catppuccin",
		swatch: "#1e1e2e",
	},
	ThemeOption {
		key: "dracula",
		label: "Dracula",
		swatch: "#282a36",
	},
	ThemeOption {
		key: "sepia",
		label: "Sepia",
		swatch: "#f4ecd8",
	},
	ThemeOption {
		key: "tokyonight",
		label: "Tokyonight",
		swatch: "#7aa2f7",
	},
	ThemeOption {
		key: "gruvbox",
		label: "Gruvbox",
		swatch: "#d65c0b",
	},
];

fn get_initial_theme() -> String {
	// 1. Check localStorage
	if let Some(stored) = web_sys::window()
		.and_then(|w| w.local_storage().ok().flatten())
		.and_then(|s| s.get_item("theme").ok().flatten())
	{
		return stored;
	}

	// 2. Check system preference via JS eval (avoids extra web-sys features)
	let prefers_dark = js_sys::eval("window.matchMedia('(prefers-color-scheme: dark)').matches")
		.ok()
		.and_then(|v| v.as_bool())
		.unwrap_or(false);

	if prefers_dark {
		"dark".to_string()
	} else {
		"light".to_string()
	}
}

fn apply_theme(theme: &str) {
	if let Some(el) = web_sys::window()
		.and_then(|w| w.document())
		.and_then(|d| d.document_element())
	{
		if theme == "light" {
			let _ = el.remove_attribute("data-theme");
		} else {
			let _ = el.set_attribute("data-theme", theme);
		}
	}

	if let Ok(Some(storage)) = web_sys::window()
		.map(|w| w.local_storage())
		.unwrap_or(Ok(None))
	{
		let _ = storage.set_item("theme", theme);
	}
}

// ── Nav ────────────────────────────────────────────────

#[component]
fn Nav() -> impl IntoView {
	let initial = get_initial_theme();
	apply_theme(&initial);
	let (theme, set_theme) = signal(initial);
	let (menu_open, set_menu_open) = signal(false);

	// Close menu when clicking outside
	let menu_ref = NodeRef::<leptos::html::Div>::new();

	// Global click listener to close dropdown
	Effect::new(move |_| {
		if menu_open.get() {
			// We use a small trick: listen for the next click anywhere
			// If it's outside the dropdown, close it
		}
	});

	let select_theme = move |key: &'static str| {
		apply_theme(key);
		set_theme.set(key.to_string());
		set_menu_open.set(false);
	};

	// Get the icon for the current theme
	let theme_icon = move || match theme.get().as_str() {
		"dark" | "oled" => icondata::OcMoonSm,
		"nord" | "catppuccin" | "dracula" => icondata::OcPaintbrushSm,
		"sepia" => icondata::OcSunSm,
		_ => icondata::OcSunSm,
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

				// ── Theme dropdown ──
				<div class="theme-dropdown" node_ref=menu_ref>
					<button
						class="btn-base btn-invisible"
						title="Change theme"
						on:click=move |_| set_menu_open.update(|v| *v = !*v)
					>
						<Icon icon=Signal::derive(theme_icon) />
					</button>
					{move || {
						if menu_open.get() {
							view! {
								<div class="theme-menu">
									{THEMES
										.iter()
										.map(|t| {
											let key = t.key;
											let is_active = move || theme.get() == key;
											view! {
												<button
													class=move || {
														if is_active() {
															"theme-menu-item active"
														} else {
															"theme-menu-item"
														}
													}
													on:click=move |_| select_theme(key)
												>
													<span
														class="theme-swatch"
														style=format!(
															"background: {};",
															t.swatch,
														)
													/>
													{t.label}
													{move || {
														if is_active() {
															view! {
																<span style="margin-left: auto; color: var(--accent-fg);">
																	<Icon icon=icondata::OcCheckSm />
																</span>
															}
															.into_any()
														} else {
															view! { <span /> }.into_any()
														}
													}}
												</button>
											}
										})
										.collect::<Vec<_>>()}
								</div>
							}
							.into_any()
						} else {
							view! { <span /> }.into_any()
						}
					}}
				</div>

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

// ── Homepage ───────────────────────────────────────────

#[component]
fn HomePage() -> impl IntoView {
	let tool_count = all_tools().len();

	view! {
		<div>
			// ── Hero ──
			<div class="mb-10">
				<h2 class="text-3xl font-bold mb-2">"Zakmes"</h2>
				<p class="text-lg mb-4" style="color: var(--fg-muted);">
					"A free, open-source toolkit with "
					<strong style="color: var(--fg-default);">
						{tool_count.to_string()}
					</strong>
					" tools that run entirely in your browser."
				</p>
				<div class="flex flex-wrap gap-2 mb-6">
					<span class="hero-feature">
						<Icon icon=icondata::OcShieldCheckSm />
						"No tracking"
					</span>
					<span class="hero-feature">
						<Icon icon=icondata::OcCloudOfflineSm />
						"Runs offline"
					</span>
					<span class="hero-feature">
						<Icon icon=icondata::OcCodeSm />
						"Open source"
					</span>
					<span class="hero-feature">
						<Icon icon=icondata::OcZapSm />
						"WebAssembly powered"
					</span>
				</div>
			</div>

			<Catalog />
		</div>
	}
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

	let categories_to_show = match category_filter {
		Some(cat) => vec![cat],
		None => Category::all().to_vec(),
	};

	view! {
		<div>
			{if category_filter.is_some() {
				let cat = category_filter.unwrap();
				Some(view! {
					<div class="mb-8">
						<div class="mb-2">
							<a
								href="/"
								class="text-sm no-underline hover:underline"
								style="color: var(--accent-fg);"
							>
								"\u{2190} All tools"
							</a>
						</div>
						<h2 class="text-2xl font-bold mb-1">
							{format!("{} Tools", cat.label())}
						</h2>
						<p class="text-base" style="color: var(--fg-muted);">
							{format!(
								"Free {} utilities that run entirely in your browser.",
								cat.label().to_lowercase(),
							)}
						</p>
					</div>
				})
			} else {
				None
			}}

			<div class="mb-6">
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
											<a
												href=format!("/{}", cat.slug())
												class="text-base font-semibold no-underline hover:underline"
												style="color: var(--fg-default);"
											>
												{cat.label()}
											</a>
											<span class="badge">
												{count.to_string()}
											</span>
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
														<span
															class="mt-0.5"
															style="color: var(--fg-muted);"
														>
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
			<a href="/" style="color: var(--accent-fg);">
				"Back to homepage"
			</a>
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
