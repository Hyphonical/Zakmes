use std::sync::atomic::{AtomicU64, Ordering};

use digest::Digest;
use leptos::prelude::*;
use leptos_icons::Icon;
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::*;
use crate::registry::*;
use crate::toast::use_toast;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "totp-authenticator",
	name: "TOTP Authenticator",
	description: "Generate time-based one-time passwords for two-factor authentication",
	icon: icondata::OcShieldSm,
	category: Category::Security,
	keywords: &[
		"totp",
		"2fa",
		"authenticator",
		"otp",
		"security",
		"two-factor",
		"google",
		"authentication",
		"code",
		"token",
	],
	connectivity: Connectivity::Offline,
};

// ── Types ──────────────────────────────────────────────

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
	NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn now_secs() -> u64 {
	(js_sys::Date::now() / 1000.0) as u64
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Algo {
	Sha1,
	Sha256,
	Sha512,
}

impl Algo {
	fn label(self) -> &'static str {
		match self {
			Self::Sha1 => "SHA-1",
			Self::Sha256 => "SHA-256",
			Self::Sha512 => "SHA-512",
		}
	}

	fn key(self) -> &'static str {
		match self {
			Self::Sha1 => "sha1",
			Self::Sha256 => "sha256",
			Self::Sha512 => "sha512",
		}
	}

	fn from_key(k: &str) -> Self {
		match k.to_ascii_uppercase().as_str() {
			"SHA256" | "SHA-256" => Self::Sha256,
			"SHA512" | "SHA-512" => Self::Sha512,
			_ => Self::Sha1,
		}
	}
}

#[derive(Clone)]
struct Account {
	id: u64,
	uri: String,
	label: String,
	issuer: String,
	secret: Vec<u8>,
	algorithm: Algo,
	digits: u32,
	period: u32,
}

// ── Base32 ─────────────────────────────────────────────

fn base32_decode(input: &str) -> Option<Vec<u8>> {
	let mut out = Vec::new();
	let mut buf = 0u64;
	let mut bits = 0u32;

	for b in input.bytes() {
		let val = match b {
			b'A'..=b'Z' => b - b'A',
			b'a'..=b'z' => b - b'a',
			b'2'..=b'7' => b - b'2' + 26,
			b'=' | b' ' | b'\n' | b'\r' => continue,
			_ => return None,
		};
		buf = (buf << 5) | val as u64;
		bits += 5;
		if bits >= 8 {
			bits -= 8;
			out.push((buf >> bits) as u8);
			buf &= (1 << bits) - 1;
		}
	}
	Some(out)
}

// ── HMAC ───────────────────────────────────────────────

fn hmac<D: Digest>(key: &[u8], msg: &[u8], block_size: usize) -> Vec<u8> {
	let mut k = if key.len() > block_size {
		D::digest(key).to_vec()
	} else {
		key.to_vec()
	};
	k.resize(block_size, 0);

	let mut ipad = vec![0x36u8; block_size];
	let mut opad = vec![0x5cu8; block_size];
	for i in 0..block_size {
		ipad[i] ^= k[i];
		opad[i] ^= k[i];
	}

	let mut h = D::new();
	Digest::update(&mut h, &ipad);
	Digest::update(&mut h, msg);
	let inner = h.finalize();

	let mut h = D::new();
	Digest::update(&mut h, &opad);
	Digest::update(&mut h, inner.as_ref());
	h.finalize().to_vec()
}

// ── TOTP ───────────────────────────────────────────────

fn generate_code(account: &Account, time_secs: u64) -> String {
	let counter = time_secs / account.period as u64;
	let msg = counter.to_be_bytes();

	let hash = match account.algorithm {
		Algo::Sha1 => hmac::<Sha1>(&account.secret, &msg, 64),
		Algo::Sha256 => hmac::<Sha256>(&account.secret, &msg, 64),
		Algo::Sha512 => hmac::<Sha512>(&account.secret, &msg, 128),
	};

	let offset = (*hash.last().unwrap_or(&0) & 0x0F) as usize;
	let bin = ((hash.get(offset).copied().unwrap_or(0) as u32 & 0x7F) << 24)
		| ((hash.get(offset + 1).copied().unwrap_or(0) as u32) << 16)
		| ((hash.get(offset + 2).copied().unwrap_or(0) as u32) << 8)
		| (hash.get(offset + 3).copied().unwrap_or(0) as u32);

	let modulo = 10u32.pow(account.digits);
	format!("{:0>width$}", bin % modulo, width = account.digits as usize)
}

fn format_code(code: &str) -> String {
	let mid = code.len() / 2;
	format!("{}\u{2009}{}", &code[..mid], &code[mid..])
}

// ── URI parsing ────────────────────────────────────────

fn url_decode(s: &str) -> String {
	js_sys::decode_uri_component(s)
		.ok()
		.and_then(|v| v.as_string())
		.unwrap_or_else(|| s.to_string())
}

fn parse_uri(uri: &str) -> Result<Account, String> {
	let uri = uri.trim();
	if !uri.starts_with("otpauth://totp/") {
		return if uri.starts_with("otpauth://hotp/") {
			Err("HOTP is not supported, only TOTP".into())
		} else {
			Err("Expected an otpauth://totp/ URI".into())
		};
	}
	let rest = &uri["otpauth://totp/".len()..];
	let (label_part, query) = rest.split_once('?').ok_or("Missing parameters in URI")?;

	let label_full = url_decode(label_part);
	let mut secret_raw = None;
	let mut issuer = None;
	let mut algorithm = Algo::Sha1;
	let mut digits = 6u32;
	let mut period = 30u32;

	for param in query.split('&') {
		let (k, v) = param.split_once('=').unwrap_or((param, ""));
		match k.to_ascii_lowercase().as_str() {
			"secret" => secret_raw = Some(v.to_string()),
			"issuer" => issuer = Some(url_decode(v)),
			"algorithm" => algorithm = Algo::from_key(v),
			"digits" => digits = v.parse().unwrap_or(6),
			"period" => period = v.parse().unwrap_or(30),
			_ => {}
		}
	}

	let secret_b32 = secret_raw.ok_or("Missing secret parameter")?;
	let secret = base32_decode(&secret_b32).ok_or("Invalid Base32 secret")?;
	if secret.is_empty() {
		return Err("Secret is empty".into());
	}

	let (resolved_issuer, resolved_label) = if let Some(iss) = issuer {
		let lbl = label_full
			.strip_prefix(&format!("{iss}:"))
			.or_else(|| label_full.strip_prefix(&format!("{iss}: ")))
			.unwrap_or(&label_full)
			.trim()
			.to_string();
		(
			iss,
			if lbl.is_empty() {
				label_full.clone()
			} else {
				lbl
			},
		)
	} else if let Some((iss, acc)) = label_full.split_once(':') {
		(iss.trim().to_string(), acc.trim().to_string())
	} else {
		(String::new(), label_full)
	};

	Ok(Account {
		id: next_id(),
		uri: uri.to_string(),
		label: resolved_label,
		issuer: resolved_issuer,
		secret,
		algorithm,
		digits,
		period,
	})
}

fn build_uri(
	secret_b32: &str,
	label: &str,
	issuer: &str,
	algo: Algo,
	digits: u32,
	period: u32,
) -> String {
	let path = if issuer.is_empty() {
		label.to_string()
	} else {
		format!("{issuer}:{label}")
	};
	format!(
		"otpauth://totp/{path}?secret={}&issuer={issuer}&algorithm={}&digits={digits}&period={period}",
		secret_b32.to_ascii_uppercase(),
		algo.key().to_ascii_uppercase(),
	)
}

// ── Persistence ────────────────────────────────────────

const STORAGE_KEY: &str = "zakmes_totp_accounts";

fn load_accounts() -> Vec<Account> {
	web_sys::window()
		.and_then(|w| w.local_storage().ok().flatten())
		.and_then(|ls| ls.get_item(STORAGE_KEY).ok().flatten())
		.map(|data| {
			data.lines()
				.filter(|l| !l.is_empty())
				.filter_map(|uri| parse_uri(uri).ok())
				.collect()
		})
		.unwrap_or_default()
}

fn save_accounts(accounts: &[Account]) {
	if let Some(ls) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
		let data = accounts
			.iter()
			.map(|a| a.uri.as_str())
			.collect::<Vec<_>>()
			.join("\n");
		let _ = ls.set_item(STORAGE_KEY, &data);
	}
}

// ── UI Component ───────────────────────────────────────

const MODE_OPTIONS: &[(&str, &str)] = &[("uri", "Paste URI"), ("manual", "Manual")];
const ALGO_OPTIONS: &[(&str, &str)] = &[
	("sha1", "SHA-1"),
	("sha256", "SHA-256"),
	("sha512", "SHA-512"),
];
const DIGITS_OPTIONS: &[(&str, &str)] = &[("6", "6 digits"), ("8", "8 digits")];

#[component]
pub fn TotpAuthenticator() -> impl IntoView {
	let (accounts, set_accounts) = signal(load_accounts());
	let (tick, set_tick) = signal(now_secs());
	let (show_add, set_show_add) = signal(false);

	let (add_mode, set_add_mode) = signal("uri".to_string());
	let (add_uri, set_add_uri) = signal(String::new());
	let (add_secret, set_add_secret) = signal(String::new());
	let (add_label, set_add_label) = signal(String::new());
	let (add_issuer, set_add_issuer) = signal(String::new());
	let (add_algo, set_add_algo) = signal("sha1".to_string());
	let (add_digits, set_add_digits) = signal("6".to_string());
	let (add_error, set_add_error) = signal(String::new());

	let cb = Closure::wrap(Box::new(move || {
		set_tick.set(now_secs());
	}) as Box<dyn Fn()>);
	let interval_id = web_sys::window()
		.unwrap()
		.set_interval_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 1000)
		.unwrap_or(0);
	cb.forget();

	on_cleanup(move || {
		if let Some(w) = web_sys::window() {
			w.clear_interval_with_handle(interval_id);
		}
	});

	Effect::new(move |_| {
		save_accounts(&accounts.get());
	});

	let clear_form = move || {
		set_add_uri.set(String::new());
		set_add_secret.set(String::new());
		set_add_label.set(String::new());
		set_add_issuer.set(String::new());
		set_add_algo.set("sha1".to_string());
		set_add_digits.set("6".to_string());
		set_add_error.set(String::new());
	};

	let on_submit = move |_| {
		let result = if add_mode.get() == "uri" {
			let uri = add_uri.get();
			if uri.trim().is_empty() {
				Err("Paste an otpauth:// URI".into())
			} else {
				parse_uri(&uri)
			}
		} else {
			let raw = add_secret.get();
			let raw = raw.trim().to_string();
			if raw.is_empty() {
				return set_add_error.set("Secret is required".into());
			}
			match base32_decode(&raw) {
				Some(secret) if !secret.is_empty() => {
					let label = add_label.get();
					let issuer = add_issuer.get();
					let algo = Algo::from_key(&add_algo.get());
					let digits: u32 = add_digits.get().parse().unwrap_or(6);
					let uri = build_uri(&raw, &label, &issuer, algo, digits, 30);
					Ok(Account {
						id: next_id(),
						uri,
						label,
						issuer,
						secret,
						algorithm: algo,
						digits,
						period: 30,
					})
				}
				_ => Err("Invalid Base32 secret".into()),
			}
		};

		match result {
			Ok(account) => {
				set_accounts.update(|list| list.push(account));
				clear_form();
				set_show_add.set(false);
			}
			Err(e) => set_add_error.set(e),
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				// ── Account list ──
				{move || {
					let list = accounts.get();
					let t = tick.get();

					if list.is_empty() && !show_add.get() {
						return view! {
							<div class="panel">
								<div class="p-8 text-center flex flex-col items-center gap-2">
									<span style="color: var(--fg-muted); font-size: 2rem;">
										<Icon icon=icondata::OcShieldSm />
									</span>
									<p class="text-sm" style="color: var(--fg-muted);">
										"No accounts yet. Add one to start generating codes."
									</p>
								</div>
							</div>
						}
						.into_any();
					}

					view! {
						<div class="flex flex-col gap-3">
							{list
								.iter()
								.map(|acc| {
									let id = acc.id;
									let period = acc.period as u64;
									let current = generate_code(acc, t);
									let next = generate_code(acc, t + period);
									let elapsed = t % period;
									let remaining = period - elapsed;
									let pct = remaining as f64 / period as f64 * 100.0;
									let bar_color = if remaining <= 5 {
										"var(--danger-fg)"
									} else {
										"var(--accent-fg)"
									};

									let display_name = if acc.issuer.is_empty() {
										acc.label.clone()
									} else {
										acc.issuer.clone()
									};
									let display_sub = if !acc.issuer.is_empty() && !acc.label.is_empty() {
										Some(acc.label.clone())
									} else {
										None
									};
									let algo_badge = (acc.algorithm != Algo::Sha1)
										.then(|| acc.algorithm.label().to_string());

									let current_raw = current.clone();
									let current_fmt = format_code(&current);
									let next_fmt = format_code(&next);

									view! {
										<div class="panel">
											<div class="panel-header">
												<div class="flex flex-col min-w-0">
													<div class="flex items-center gap-2">
														<span
															class="font-medium truncate"
															style="color: var(--fg-default);"
														>
															{display_name}
														</span>
														{algo_badge.map(|badge| view! {
															<span
																class="text-[10px] px-1.5 py-0.5 rounded font-mono shrink-0"
																style="background: var(--neutral-muted); color: var(--fg-muted);"
															>
																{badge}
															</span>
														})}
													</div>
													{display_sub.map(|sub| view! {
														<span
															class="text-xs truncate"
															style="color: var(--fg-muted);"
														>
															{sub}
														</span>
													})}
												</div>
												<button
													class="btn-base btn-invisible btn-sm shrink-0"
													title="Remove account"
													on:click=move |_| {
														set_accounts.update(|list| {
															list.retain(|a| a.id != id);
														});
													}
												>
													<Icon icon=icondata::OcTrashSm />
												</button>
											</div>
											<div class="p-4 flex flex-col gap-3">
												<div class="flex items-end justify-between gap-4">
													<button
														class="font-mono text-2xl font-semibold tracking-[0.2em] cursor-pointer rounded px-2 py-1 -ml-2 hover:bg-[var(--neutral-muted)] transition-colors"
														style="color: var(--fg-default); background: none; border: none;"
														title="Click to copy"
														on:click={
															let code = current_raw.clone();
															move |_| {
																if let Some(w) = web_sys::window() {
																	let _ = w.navigator().clipboard().write_text(&code);
																}
																use_toast().success("Copied to clipboard");
															}
														}
													>
														{current_fmt}
													</button>
													<div class="flex flex-col items-end gap-0.5 shrink-0">
														<span
															class="text-[10px] uppercase tracking-wider font-medium"
															style="color: var(--fg-muted);"
														>
															"next"
														</span>
														<span
															class="font-mono text-sm"
															style="color: var(--fg-muted);"
														>
															{next_fmt}
														</span>
													</div>
												</div>
												<div class="flex items-center gap-2">
													<div
														class="flex-1 rounded-full overflow-hidden"
														style="height: 4px; background: var(--border-default);"
													>
														<div
															class="rounded-full h-full"
															style=format!(
																"width: {pct:.0}%; background: {bar_color};"
															)
														/>
													</div>
													<span
														class="text-xs font-mono tabular-nums w-6 text-right"
														style=format!("color: {bar_color};")
													>
														{format!("{remaining}s")}
													</span>
												</div>
											</div>
										</div>
									}
								})
								.collect::<Vec<_>>()}
						</div>
					}
					.into_any()
				}}

				// ── Add section ──
				{move || {
					if !show_add.get() {
						return view! {
							<button
								class="btn-base btn-default w-full"
								on:click=move |_| {
									clear_form();
									set_show_add.set(true);
								}
							>
								<Icon icon=icondata::OcPlusSm />
								"Add Account"
							</button>
						}
						.into_any();
					}

					view! {
						<div class="panel">
							<div class="panel-header">
								<span>"Add Account"</span>
								<button
									class="btn-base btn-invisible btn-sm"
									on:click=move |_| set_show_add.set(false)
								>
									<Icon icon=icondata::OcXSm />
								</button>
							</div>
							<div class="p-4 flex flex-col gap-4">
								<SegmentedControl
									options=MODE_OPTIONS.to_vec()
									value=add_mode
									set_value=set_add_mode
								/>

								{move || {
									if add_mode.get() == "uri" {
										view! {
											<div class="flex flex-col gap-1">
												<label
													class="text-xs font-medium"
													style="color: var(--fg-muted);"
												>
													"otpauth:// URI"
												</label>
												<input
													type="text"
													class="w-full font-mono text-sm p-2 rounded"
													style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
													placeholder="otpauth://totp/..."
													spellcheck="false"
													prop:value=move || add_uri.get()
													on:input=move |ev| {
														set_add_uri.set(event_target_value(&ev));
														set_add_error.set(String::new());
													}
												/>
											</div>
										}
										.into_any()
									} else {
										view! {
											<div class="flex flex-col gap-3">
												<div class="flex flex-col gap-1">
													<label
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Secret (Base32) *"
													</label>
													<input
														type="text"
														class="w-full font-mono text-sm p-2 rounded"
														style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
														placeholder="JBSWY3DPEHPK3PXP"
														spellcheck="false"
														prop:value=move || add_secret.get()
														on:input=move |ev| {
															set_add_secret
																.set(event_target_value(&ev));
															set_add_error.set(String::new());
														}
													/>
												</div>
												<div class="flex flex-col gap-1">
													<label
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Label"
													</label>
													<input
														type="text"
														class="w-full text-sm p-2 rounded"
														style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
														placeholder="user@example.com"
														prop:value=move || add_label.get()
														on:input=move |ev| {
															set_add_label
																.set(event_target_value(&ev));
														}
													/>
												</div>
												<div class="flex flex-col gap-1">
													<label
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Issuer"
													</label>
													<input
														type="text"
														class="w-full text-sm p-2 rounded"
														style="background: var(--page-bg); color: var(--fg-default); border: 1px solid var(--border-default);"
														placeholder="GitHub"
														prop:value=move || add_issuer.get()
														on:input=move |ev| {
															set_add_issuer
																.set(event_target_value(&ev));
														}
													/>
												</div>
												<div class="flex flex-col gap-1">
													<span
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Algorithm"
													</span>
													<SegmentedControl
														options=ALGO_OPTIONS.to_vec()
														value=add_algo
														set_value=set_add_algo
													/>
												</div>
												<div class="flex flex-col gap-1">
													<span
														class="text-xs font-medium"
														style="color: var(--fg-muted);"
													>
														"Digits"
													</span>
													<SegmentedControl
														options=DIGITS_OPTIONS.to_vec()
														value=add_digits
														set_value=set_add_digits
													/>
												</div>
											</div>
										}
										.into_any()
									}
								}}

								{move || {
									let e = add_error.get();
									if !e.is_empty() {
										view! {
											<div
												class="p-2 rounded text-sm"
												style="background: var(--danger-subtle); color: var(--danger-fg);"
											>
												{e}
											</div>
										}
										.into_any()
									} else {
										view! { <span /> }.into_any()
									}
								}}

								<button class="btn-base btn-primary w-full" on:click=on_submit>
									<Icon icon=icondata::OcPlusSm />
									"Add Account"
								</button>
							</div>
						</div>
					}
					.into_any()
				}}
			</div>
		</ToolLayout>
	}
}
