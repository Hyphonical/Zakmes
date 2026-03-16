use digest::Digest;
use leptos::prelude::*;
use leptos_icons::Icon;
use std::sync::Arc;

use crate::components::{FileDropZone, InputPanel, SegmentedControl, ToolLayout, ValueRow};
use crate::hooks::use_tool_state;
use crate::registry::{Category, Connectivity, ToolMeta};
use crate::util::format_bytes;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "hash",
	name: "Hash Generator",
	description: "Generate cryptographic hashes and checksums from text or files",
	icon: icondata::OcShieldLockSm,
	category: Category::Data,
	keywords: &[
		"hash",
		"md5",
		"sha",
		"sha256",
		"sha512",
		"sha3",
		"blake",
		"checksum",
		"digest",
		"ripemd",
		"whirlpool",
		"tiger",
		"sm3",
	],
	connectivity: Connectivity::Offline,
};

// ── Pure logic ─────────────────────────────────────────

fn hash_hex<D: Digest>(input: &[u8]) -> String {
	D::digest(input)
		.iter()
		.map(|b| format!("{:02x}", b))
		.collect()
}

fn hash_blake3(input: &[u8]) -> String {
	blake3::hash(input).to_hex().to_string()
}

#[derive(Clone, Copy, PartialEq)]
enum Security {
	Secure,
	Theoretical,
	Broken,
}

impl Security {
	fn label(self) -> &'static str {
		match self {
			Security::Secure => "Secure",
			Security::Theoretical => "Theoretical weakness",
			Security::Broken => "Broken — avoid for security",
		}
	}

	fn color(self) -> &'static str {
		match self {
			Security::Secure => "var(--success-fg)",
			Security::Theoretical => "var(--attention-fg)",
			Security::Broken => "var(--danger-fg)",
		}
	}
}

struct HashAlgo {
	name: &'static str,
	group: &'static str,
	security: Security,
	compute: fn(&[u8]) -> String,
}

const ALGORITHMS: &[HashAlgo] = &[
	// ── SHA-2 ─────────────────────────────────────
	HashAlgo {
		name: "SHA-224",
		group: "SHA-2",
		security: Security::Secure,
		compute: hash_hex::<sha2::Sha224>,
	},
	HashAlgo {
		name: "SHA-256",
		group: "SHA-2",
		security: Security::Secure,
		compute: hash_hex::<sha2::Sha256>,
	},
	HashAlgo {
		name: "SHA-384",
		group: "SHA-2",
		security: Security::Secure,
		compute: hash_hex::<sha2::Sha384>,
	},
	HashAlgo {
		name: "SHA-512",
		group: "SHA-2",
		security: Security::Secure,
		compute: hash_hex::<sha2::Sha512>,
	},
	// ── SHA-3 / Keccak ────────────────────────────
	HashAlgo {
		name: "SHA3-224",
		group: "SHA-3",
		security: Security::Secure,
		compute: hash_hex::<sha3::Sha3_224>,
	},
	HashAlgo {
		name: "SHA3-256",
		group: "SHA-3",
		security: Security::Secure,
		compute: hash_hex::<sha3::Sha3_256>,
	},
	HashAlgo {
		name: "SHA3-384",
		group: "SHA-3",
		security: Security::Secure,
		compute: hash_hex::<sha3::Sha3_384>,
	},
	HashAlgo {
		name: "SHA3-512",
		group: "SHA-3",
		security: Security::Secure,
		compute: hash_hex::<sha3::Sha3_512>,
	},
	// ── BLAKE ─────────────────────────────────────
	HashAlgo {
		name: "BLAKE2b-512",
		group: "BLAKE",
		security: Security::Secure,
		compute: hash_hex::<blake2::Blake2b512>,
	},
	HashAlgo {
		name: "BLAKE2s-256",
		group: "BLAKE",
		security: Security::Secure,
		compute: hash_hex::<blake2::Blake2s256>,
	},
	HashAlgo {
		name: "BLAKE3",
		group: "BLAKE",
		security: Security::Secure,
		compute: hash_blake3,
	},
	// ── Other secure ──────────────────────────────
	HashAlgo {
		name: "RIPEMD-160",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<ripemd::Ripemd160>,
	},
	HashAlgo {
		name: "Whirlpool",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<whirlpool::Whirlpool>,
	},
	HashAlgo {
		name: "Tiger",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<tiger::Tiger>,
	},
	HashAlgo {
		name: "SM3",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<sm3::Sm3>,
	},
	HashAlgo {
		name: "Grøstl-256",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<groestl::Groestl256>,
	},
	HashAlgo {
		name: "Grøstl-512",
		group: "Other",
		security: Security::Secure,
		compute: hash_hex::<groestl::Groestl512>,
	},
	// ── Theoretical weakness ──────────────────────
	HashAlgo {
		name: "Streebog-256",
		group: "GOST",
		security: Security::Theoretical,
		compute: hash_hex::<streebog::Streebog256>,
	},
	HashAlgo {
		name: "Streebog-512",
		group: "GOST",
		security: Security::Theoretical,
		compute: hash_hex::<streebog::Streebog512>,
	},
	// ── Broken ────────────────────────────────────
	HashAlgo {
		name: "MD5",
		group: "Legacy",
		security: Security::Broken,
		compute: hash_hex::<md5::Md5>,
	},
	HashAlgo {
		name: "SHA-1",
		group: "Legacy",
		security: Security::Broken,
		compute: hash_hex::<sha1::Sha1>,
	},
];

// ── UI ─────────────────────────────────────────────────

#[component]
pub fn HashGenerator() -> impl IntoView {
	let (mode, set_mode) = use_tool_state("hash_mode", "text".to_string());
	let (input, set_input) = use_tool_state("hash_input", String::new());
	let (file_data, set_file_data) = signal::<Option<(String, Arc<Vec<u8>>)>>(None);

	// Unified byte source: text bytes in text mode, file bytes in file mode.
	let hash_bytes: Signal<Arc<Vec<u8>>> = Signal::derive(move || {
		if mode.get() == "file" {
			file_data
				.get()
				.map(|(_, b)| b)
				.unwrap_or_else(|| Arc::new(vec![]))
		} else {
			Arc::new(input.get().into_bytes())
		}
	});

	view! {
		<ToolLayout meta=&META>
			<SegmentedControl
				options=vec![("text", "Text"), ("file", "File")]
				value=mode
				set_value=set_mode
			/>
			<div class="mt-3">
				{move || {
					if mode.get() == "file" {
						view! {
							<div>
								{move || match file_data.get() {
									None => view! {
										<FileDropZone
											on_file=Callback::new(move |(name, bytes)| {
												set_file_data.set(Some((name, Arc::new(bytes))));
											})
										/>
									}.into_any(),
									Some((name, bytes)) => view! {
										<div
											class="flex items-center gap-3 px-3 py-2 rounded-md"
											style="background: var(--page-bg-subtle); border: 1px solid var(--border-default);"
										>
											<span style="color: var(--fg-muted);">
												<Icon icon=icondata::LuFile />
											</span>
											<span
												class="text-sm font-medium flex-1 truncate"
												style="color: var(--fg-default);"
											>
												{name}
											</span>
											<span class="text-xs font-mono shrink-0" style="color: var(--fg-muted);">
												{format_bytes(bytes.len())}
											</span>
											<button
												class="btn-base btn-invisible btn-sm shrink-0"
												title="Clear file"
												on:click=move |_| set_file_data.set(None)
											>
												<Icon icon=icondata::OcXSm />
											</button>
										</div>
									}.into_any(),
								}}
							</div>
						}.into_any()
					} else {
						view! {
							<InputPanel
								label="Input"
								placeholder="Type or paste text to hash..."
								value=input
								set_value=set_input
							/>
						}.into_any()
					}
				}}
			</div>
			<div class="panel mt-4">
				<div class="panel-header">
					<span>"Hashes"</span>
					<span class="text-xs" style="color: var(--fg-muted);">
						{ALGORITHMS.len().to_string()} " algorithms"
					</span>
				</div>
				<div>
					{ALGORITHMS
						.iter()
						.enumerate()
						.map(|(i, algo)| {
							let is_first_in_group = i == 0 || ALGORITHMS[i - 1].group != algo.group;
							let compute = algo.compute;
							let value = Signal::derive(move || {
								let bytes = hash_bytes.get();
								if bytes.is_empty() {
									String::new()
								} else {
									compute(bytes.as_slice())
								}
							});

							view! {
								{if is_first_in_group {
									Some(view! {
										<div
											class="flex items-center gap-2 px-3 py-2"
											style="background: var(--page-bg-subtle);"
										>
											<span
												class="inline-block w-2 h-2 rounded-full"
												style=format!("background: {};", algo.security.color())
											/>
											<span class="text-xs font-semibold" style="color: var(--fg-default);">
												{algo.group}
											</span>
											<span class="text-xs" style=format!("color: {};", algo.security.color())>
												{algo.security.label()}
											</span>
										</div>
									})
								} else {
									None
								}}
								<ValueRow label=algo.name value=value label_width="110px" />
							}
						})
						.collect::<Vec<_>>()}
				</div>
			</div>
		</ToolLayout>
	}
}
