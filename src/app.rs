use crate::components::Toggle;
use crate::registry::*;
use crate::settings::{ExportButton, ImportButton};
use crate::settings::{provide_favorites, provide_settings, use_favorites, use_settings};
use crate::toast::use_toast;
use crate::toast::{ToastContainer, provide_toaster};
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::components::*;
use leptos_router::hooks::use_params_map;
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
	provide_toaster();
	provide_settings();
	provide_favorites();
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
						<Route path=path!("/encoding/qr-decoder") view=crate::tools::encoding::qr_decoder::QrDecoder />

						// Web
						<Route path=path!("/web/color") view=crate::tools::web::color_converter::ColorConverter />
						<Route path=path!("/web/unit-converter") view=crate::tools::web::unit_converter::UnitConverter />

						// Media
						<Route path=path!("/media/image-converter") view=crate::tools::media::image_converter::ImageConverter />
						<Route path=path!("/media/image-optimizer") view=crate::tools::media::image_optimizer::ImageOptimizer />
						<Route path=path!("/media/bg-remover") view=crate::tools::media::bg_remover::BgRemover />
						<Route path=path!("/media/image-resizer") view=crate::tools::media::image_resizer::ImageResizer />
						<Route path=path!("/media/exif-viewer") view=crate::tools::media::exif_viewer::ExifViewer />

						// Time
						<Route path=path!("/time/timestamp") view=crate::tools::time::timestamp_converter::TimestampConverter />

						// Security
						<Route path=path!("/security/totp-authenticator") view=crate::tools::security::totp_authenticator::TotpAuthenticator />

						// DevOps
						<Route path=path!("/devops/docker-compose") view=crate::tools::devops::docker_compose::DockerCompose />
						<Route path=path!("/devops/chmod-calculator") view=crate::tools::devops::chmod_calculator::ChmodCalculator />
					</Routes>
				</main>
				<Footer />
			</div>
		</Router>
		<ToastContainer />
	}
}

// ── Theme system ───────────────────────────────────────

struct ThemeOption {
	key: &'static str,
	label: &'static str,
	swatch: &'static str,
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
	if let Some(stored) = web_sys::window()
		.and_then(|w| w.local_storage().ok().flatten())
		.and_then(|s| s.get_item("theme").ok().flatten())
	{
		return stored;
	}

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
	let (settings_open, set_settings_open) = signal(false);
	let (theme, set_theme) = signal(initial);
	let (menu_open, set_menu_open) = signal(false);

	let select_theme = move |key: &'static str| {
		apply_theme(key);
		set_theme.set(key.to_string());
		set_menu_open.set(false);
	};

	let theme_icon = move || match theme.get().as_str() {
		"dark" | "oled" => icondata::OcMoonSm,
		"nord" | "catppuccin" | "dracula" | "tokyonight" | "gruvbox" => icondata::OcPaintbrushSm,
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
				// ── Settings dropdown ──
				<div class="theme-dropdown">
					<button
						class="btn-base btn-invisible"
						title="Settings"
						on:click=move |_| set_settings_open.update(|v| *v = !*v)
					>
						<Icon icon=icondata::OcGearSm />
					</button>
					{move || {
						if !settings_open.get() {
							return view! { <span /> }.into_any();
						}

						let settings = use_settings();
						let toast = use_toast();
						let (font_r, font_w) = settings.code_font_size;
						let (auto_r, auto_w) = settings.auto_copy;
						let (wrap_r, wrap_w) = settings.wrap_lines;

						view! {
							<div
								class="fixed inset-0"
								style="z-index: 99;"
								on:mousedown=move |_| set_settings_open.set(false)
							/>
							<div class="settings-menu" style="z-index: 100;">
								// ── Font size ──
								<div>
									<div class="text-xs font-medium mb-2" style="color: var(--fg-muted);">
										"Code font size"
									</div>
									<div class="flex gap-1">
										{[12u32, 13, 14, 16].into_iter().map(|size| {
											view! {
												<button
													class=move || if font_r.get() == size {
														"btn-base btn-sm btn-primary"
													} else {
														"btn-base btn-sm btn-default"
													}
													on:click=move |_| font_w.set(size)
												>
													{size.to_string()}
												</button>
											}
										}).collect::<Vec<_>>()}
									</div>
								</div>

								<div class="settings-divider" />

								// ── Toggles ──
								<div class="settings-row">
									<span>"Auto-copy on generate"</span>
									<Toggle
										checked=Signal::derive(move || auto_r.get())
										set_checked=auto_w
									/>
								</div>
								<div class="settings-row">
									<span>"Wrap long lines"</span>
									<Toggle
										checked=Signal::derive(move || wrap_r.get())
										set_checked=wrap_w
									/>
								</div>

								<div class="settings-divider" />

								// ── Export / Import ──
								<div class="flex gap-2">
									<ExportButton />
									<ImportButton />
								</div>

								// ── Clear data ──
								<button
									class="btn-base btn-sm w-full"
									style="color: var(--danger-fg); border-color: var(--danger-fg);"
									on:click=move |_| {
										if let Some(s) = web_sys::window()
											.and_then(|w| w.local_storage().ok().flatten())
										{
											let _ = s.clear();
											toast.info("All data cleared — reloading");
											if let Some(w) = web_sys::window() {
												let _ = w.location().reload();
											}
										}
									}
								>
									"Clear all data"
								</button>
							</div>
						}
						.into_any()
					}}
				</div>

				// ── Theme dropdown ──
				<div class="theme-dropdown">
					<button
						class="btn-base btn-invisible"
						title="Change theme"
						on:click=move |_| set_menu_open.update(|v| *v = !*v)
					>
						<Icon icon=Signal::derive(theme_icon) />
					</button>
					{move || {
						menu_open.get().then(|| view! {
							// Invisible overlay catches outside clicks
							<div
								class="fixed inset-0"
								style="z-index: 99;"
								on:mousedown=move |_| set_menu_open.set(false)
							/>
							<div class="theme-menu" style="z-index: 100;">
								{THEMES
									.iter()
									.map(|t| {
										let key = t.key;
										let is_active = move || theme.get() == key;
										view! {
											<button
												class=move || if is_active() {
													"theme-menu-item active"
												} else {
													"theme-menu-item"
												}
												on:click=move |_| select_theme(key)
											>
												<span
													class="theme-swatch"
													style=format!("background: {};", t.swatch)
												/>
												{t.label}
												{move || is_active().then(|| view! {
													<span style="margin-left: auto; color: var(--accent-fg);">
														<Icon icon=icondata::OcCheckSm />
													</span>
												})}
											</button>
										}
									})
									.collect::<Vec<_>>()}
							</div>
						})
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
	let cat_count = Category::all().len();

	view! {
		<div>
			// ── Hero ──
			<div class="hero mb-10">
				<h2 class="text-3xl font-bold mb-2">
					<span class="hero-accent">"Zakmes"</span>
				</h2>
				<p class="text-lg mb-4" style="color: var(--fg-muted);">
					"A free, open-source toolkit with "
					<span
						class="tool-counter"
						style=format!("--tool-count: {tool_count}")
					/>
					{format!(" tools across {cat_count} categories — runs entirely in your browser.")}
				</p>
				<div class="flex flex-wrap gap-2 mb-6">
					<span class="hero-feature">
							<Icon icon=icondata::OcCreditCardSm />
							"Free forever"
					</span>
					<span class="hero-feature">
						<Icon icon=icondata::OcShieldCheckSm />
						"No tracking"
					</span>
					<span class="hero-feature">
						<Icon icon=icondata::OcCloudOfflineSm />
						"Your data stays local"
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
	let (active_cat, set_active_cat) = signal::<Option<Category>>(None);
	let (show_favorites, set_show_favorites) = signal(false);

	let show_pills = category_filter.is_none();

	let favorites = use_favorites();
	let (favs_r, favs_w) = favorites.favorites;

	let has_favorites = move || !favs_r.get().is_empty();

	let filtered = move || {
		let q = query.get().to_lowercase();
		let cat = if category_filter.is_some() {
			category_filter
		} else {
			active_cat.get()
		};
		let mut tools = all_tools();

		if show_favorites.get() {
			let favs = favs_r.get();
			tools.retain(|t| favs.iter().any(|id| id.as_str() == t.id));
		} else if let Some(c) = cat {
			tools.retain(|t| t.category == c);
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

	let categories_to_show = move || -> Vec<Category> {
		if show_favorites.get() {
			return Category::all().to_vec();
		}
		match category_filter.or(active_cat.get()) {
			Some(cat) => vec![cat],
			None => Category::all().to_vec(),
		}
	};

	// Builds a single tool card. Defined here so it's shared between the
	// favorites-mode and normal-mode rendering paths without duplication.
	let render_card = move |(i, tool): (usize, &'static ToolMeta)| {
		let tool_id = tool.id;
		let is_fav = Signal::derive(move || favs_r.get().iter().any(|id| id.as_str() == tool_id));
		let on_star = move |ev: leptos::ev::MouseEvent| {
			ev.stop_propagation();
			favs_w.update(|v| {
				if let Some(pos) = v.iter().position(|id| id.as_str() == tool_id) {
					v.remove(pos);
				} else {
					v.push(tool_id.to_string());
				}
			});
		};
		view! {
			<div class="tool-card" style=format!("--i: {i}")>
				<a href={tool.path()} class="tool-card-link">
					<div class="flex items-start gap-3">
						<span class="mt-0.5 shrink-0" style="color: var(--fg-muted);">
							<Icon icon=tool.icon />
						</span>
						<div>
							<div class="font-semibold text-sm" style="color: var(--accent-fg);">
								{tool.name}
							</div>
							<div class="text-xs mt-1 leading-relaxed" style="color: var(--fg-muted);">
								{tool.description}
							</div>
						</div>
					</div>
				</a>
				<button
					class=move || if is_fav.get() { "fav-btn starred" } else { "fav-btn" }
					on:click=on_star
					title=move || {
						if is_fav.get() {
							"Remove from favorites"
						} else {
							"Add to favorites"
						}
					}
				>
					<Icon icon=icondata::LuStar />
				</button>
			</div>
		}
	};

	view! {
		<div>
			{category_filter.map(|cat| view! {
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
			})}

			// ── Search ──
			<div class="search-wrapper mb-4">
				<span class="search-icon">
					<Icon icon=icondata::OcSearchSm />
				</span>
				<input
					class="input-primer search-input"
					type="text"
					placeholder="Search tools..."
					prop:value=move || query.get()
					on:input=move |ev| set_query.set(event_target_value(&ev))
				/>
			</div>

			// ── Category pills (homepage only) ──
			{show_pills.then(|| {
				let all_cats = Category::all();
				view! {
					<div class="flex flex-wrap gap-2 mb-6">
						// Favorites pill — only shown when at least one tool is starred
						{move || has_favorites().then(|| view! {
							<button
								class=move || if show_favorites.get() {
									"category-pill active"
								} else {
									"category-pill"
								}
								on:click=move |_| {
									set_show_favorites.set(true);
									set_active_cat.set(None);
								}
							>
								<Icon icon=icondata::LuStar />
								"Favorites"
							</button>
						})}
						<button
							class=move || {
								if !show_favorites.get() && active_cat.get().is_none() {
									"category-pill active"
								} else {
									"category-pill"
								}
							}
							on:click=move |_| {
								set_show_favorites.set(false);
								set_active_cat.set(None);
							}
						>
							"All"
						</button>
						{all_cats
							.iter()
							.map(|cat| {
								let cat = *cat;
								view! {
									<button
										class=move || {
											if !show_favorites.get() && active_cat.get() == Some(cat) {
												"category-pill active"
											} else {
												"category-pill"
											}
										}
										on:click=move |_| {
											set_show_favorites.set(false);
											set_active_cat.set(Some(cat));
										}
									>
										{cat.label()}
									</button>
								}
							})
							.collect::<Vec<_>>()}
					</div>
				}
			})}

			// ── Tool grid ──
			{move || {
				let tools = filtered();

				if tools.is_empty() {
					return view! {
						<div class="text-center py-16" style="color: var(--fg-muted);">
							<span class="inline-block mb-3" style="opacity: 0.5;">
								<Icon icon=icondata::OcSearchSm width="32" height="32" />
							</span>
							<p class="text-base font-medium">"No tools found"</p>
							<p class="text-sm mt-1">"Try a different search term or category"</p>
						</div>
					}.into_any();
				}

				// Favorites mode: single flat section, no category grouping.
				if show_favorites.get() {
					let count = tools.len();
					return view! {
						<div class="mb-8">
							<div
								class="flex items-center gap-2 mb-3 pb-2"
								style="border-bottom: 1px solid var(--border-default);"
							>
								<span
									class="text-base font-semibold"
									style="color: var(--fg-default);"
								>
									"Favorites"
								</span>
								<span class="badge">{count.to_string()}</span>
							</div>
							<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
								{tools
									.into_iter()
									.enumerate()
									.map(render_card)
									.collect::<Vec<_>>()}
							</div>
						</div>
					}.into_any();
				}

				let cats = categories_to_show();
				view! {
					<div>
						{cats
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
										{(category_filter.is_none()).then(|| view! {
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
										})}

										<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
											{cat_tools
												.into_iter()
												.enumerate()
												.map(render_card)
												.collect::<Vec<_>>()}
										</div>
									</div>
								})
							})
							.collect::<Vec<_>>()}
					</div>
				}.into_any()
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
			"Built with Rust & WebAssembly \u{2022} "
			<a
				href="https://github.com/Hyphonical/Zakmes"
				target="_blank"
				rel="noopener"
				class="no-underline hover:underline"
				style="color: var(--accent-fg);"
			>
				"Source on GitHub"
			</a>
		</footer>
	}
}
