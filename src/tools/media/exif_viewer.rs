use leptos::prelude::*;
use leptos_icons::Icon;

use crate::components::*;
use crate::registry::*;
use crate::util;

// ── Metadata ───────────────────────────────────────────

pub static META: ToolMeta = ToolMeta {
	id: "exif-viewer",
	name: "EXIF Viewer / Remover",
	description: "View and strip EXIF metadata from JPEG and PNG images",
	icon: icondata::OcInfoSm,
	category: Category::Media,
	keywords: &[
		"exif", "metadata", "privacy", "jpeg", "png", "strip", "remove", "camera", "gps",
		"location", "photo",
	],
	connectivity: Connectivity::Offline,
};

// ── Types ──────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContainerFormat {
	Jpeg,
	Png,
}

impl ContainerFormat {
	fn label(self) -> &'static str {
		match self {
			Self::Jpeg => "JPEG",
			Self::Png => "PNG",
		}
	}

	fn mime(self) -> &'static str {
		match self {
			Self::Jpeg => "image/jpeg",
			Self::Png => "image/png",
		}
	}

	fn ext(self) -> &'static str {
		match self {
			Self::Jpeg => "jpg",
			Self::Png => "png",
		}
	}
}

#[derive(Clone)]
struct ExifEntry {
	section: &'static str,
	tag_name: String,
	value: String,
}

// ── Byte helpers ───────────────────────────────────────

fn ru16(d: &[u8], o: usize, le: bool) -> Option<u16> {
	let b = [*d.get(o)?, *d.get(o + 1)?];
	Some(if le {
		u16::from_le_bytes(b)
	} else {
		u16::from_be_bytes(b)
	})
}

fn ru32(d: &[u8], o: usize, le: bool) -> Option<u32> {
	let b = [*d.get(o)?, *d.get(o + 1)?, *d.get(o + 2)?, *d.get(o + 3)?];
	Some(if le {
		u32::from_le_bytes(b)
	} else {
		u32::from_be_bytes(b)
	})
}

fn ru16be(d: &[u8], o: usize) -> Option<u16> {
	ru16(d, o, false)
}

fn ru32be(d: &[u8], o: usize) -> Option<u32> {
	ru32(d, o, false)
}

// ── Format detection ───────────────────────────────────

fn detect_format(data: &[u8]) -> Result<ContainerFormat, String> {
	if data.len() < 8 {
		return Err("File too small".into());
	}
	if data[0] == 0xFF && data[1] == 0xD8 {
		Ok(ContainerFormat::Jpeg)
	} else if data.starts_with(b"\x89PNG\r\n\x1a\n") {
		Ok(ContainerFormat::Png)
	} else {
		Err("Unsupported format (expected JPEG or PNG)".into())
	}
}

// ── JPEG container ─────────────────────────────────────

const EXIF_HEADER: &[u8] = b"Exif\x00\x00";

fn jpeg_exif_raw(data: &[u8]) -> Option<&[u8]> {
	if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
		return None;
	}
	let mut pos = 2usize;
	while pos + 1 < data.len() {
		if data[pos] != 0xFF {
			return None;
		}
		while pos + 1 < data.len() && data[pos + 1] == 0xFF {
			pos += 1;
		}
		let marker = *data.get(pos + 1)?;
		if marker == 0xD9 || marker == 0xDA {
			return None;
		}
		if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
			pos += 2;
			continue;
		}
		let len = ru16be(data, pos + 2)? as usize;
		if len < 2 || pos + 2 + len > data.len() {
			return None;
		}
		if marker == 0xE1 && len >= 8 {
			let payload = &data[pos + 4..pos + 2 + len];
			if payload.starts_with(EXIF_HEADER) {
				return Some(&payload[6..]);
			}
		}
		pos = pos + 2 + len;
	}
	None
}

fn jpeg_strip_exif(data: &[u8]) -> Result<Vec<u8>, String> {
	if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
		return Err("Invalid JPEG".into());
	}
	let mut out = Vec::with_capacity(data.len());
	out.extend_from_slice(&data[..2]);
	let mut pos = 2usize;

	while pos + 1 < data.len() {
		if data[pos] != 0xFF {
			out.extend_from_slice(&data[pos..]);
			break;
		}
		let seg_start = pos;
		while pos + 1 < data.len() && data[pos + 1] == 0xFF {
			pos += 1;
		}
		if pos + 1 >= data.len() {
			out.extend_from_slice(&data[seg_start..]);
			break;
		}
		let marker = data[pos + 1];
		if marker == 0xD9 || marker == 0xDA {
			out.extend_from_slice(&data[seg_start..]);
			break;
		}
		if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
			out.extend_from_slice(&data[seg_start..pos + 2]);
			pos += 2;
			continue;
		}
		if pos + 3 >= data.len() {
			out.extend_from_slice(&data[seg_start..]);
			break;
		}
		let len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
		let seg_end = pos + 2 + len;
		if len < 2 || seg_end > data.len() {
			out.extend_from_slice(&data[seg_start..]);
			break;
		}
		let is_exif = marker == 0xE1
			&& len >= 8
			&& data
				.get(pos + 4..pos + 10)
				.is_some_and(|h| h == EXIF_HEADER);
		if !is_exif {
			out.extend_from_slice(&data[seg_start..seg_end]);
		}
		pos = seg_end;
	}
	Ok(out)
}

// ── PNG container ──────────────────────────────────────

const PNG_SIG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn png_exif_raw(data: &[u8]) -> Option<&[u8]> {
	if !data.starts_with(PNG_SIG) {
		return None;
	}
	let mut pos = 8usize;
	while pos + 12 <= data.len() {
		let len = ru32be(data, pos)? as usize;
		if pos + 12 + len > data.len() {
			break;
		}
		if &data[pos + 4..pos + 8] == b"eXIf" {
			return Some(&data[pos + 8..pos + 8 + len]);
		}
		pos += 12 + len;
	}
	None
}

fn png_strip_exif(data: &[u8]) -> Result<Vec<u8>, String> {
	if !data.starts_with(PNG_SIG) {
		return Err("Invalid PNG".into());
	}
	let mut out = Vec::with_capacity(data.len());
	out.extend_from_slice(&data[..8]);
	let mut pos = 8usize;

	while pos + 12 <= data.len() {
		let len = ru32be(data, pos).ok_or("Truncated PNG chunk")? as usize;
		let total = 12 + len;
		if pos + total > data.len() {
			break;
		}
		if &data[pos + 4..pos + 8] != b"eXIf" {
			out.extend_from_slice(&data[pos..pos + total]);
		}
		pos += total;
	}
	Ok(out)
}

// ── TIFF/IFD parser ────────────────────────────────────

const FMT_SIZES: [usize; 13] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8];

fn parse_tiff(raw: &[u8]) -> Vec<ExifEntry> {
	let mut out = Vec::new();
	if raw.len() < 8 {
		return out;
	}
	let le = match [raw[0], raw[1]] {
		[0x49, 0x49] => true,
		[0x4D, 0x4D] => false,
		_ => return out,
	};
	if ru16(raw, 2, le) != Some(0x002A) {
		return out;
	}
	if let Some(off) = ru32(raw, 4, le) {
		parse_ifd(raw, off as usize, le, "Image", &mut out, 0);
	}
	out
}

fn parse_ifd(
	raw: &[u8],
	offset: usize,
	le: bool,
	section: &'static str,
	out: &mut Vec<ExifEntry>,
	depth: u8,
) {
	if depth > 4 || offset + 2 > raw.len() {
		return;
	}
	let count = match ru16(raw, offset, le) {
		Some(c) => c as usize,
		None => return,
	};
	let mut pos = offset + 2;

	for _ in 0..count {
		if pos + 12 > raw.len() {
			break;
		}
		let tag = match ru16(raw, pos, le) {
			Some(t) => t,
			None => break,
		};
		let fmt = ru16(raw, pos + 2, le).unwrap_or(0) as usize;
		let cnt = ru32(raw, pos + 4, le).unwrap_or(0) as usize;

		match tag {
			0x8769 => {
				if let Some(off) = ru32(raw, pos + 8, le) {
					parse_ifd(raw, off as usize, le, "Exif", out, depth + 1);
				}
			}
			0x8825 => {
				if let Some(off) = ru32(raw, pos + 8, le) {
					parse_ifd(raw, off as usize, le, "GPS", out, depth + 1);
				}
			}
			_ => {
				if let Some(value) = resolve_and_format(raw, pos, fmt, cnt, le) {
					out.push(ExifEntry {
						section,
						tag_name: tag_name(tag, section),
						value,
					});
				}
			}
		}
		pos += 12;
	}
}

fn resolve_and_format(
	raw: &[u8],
	entry_pos: usize,
	fmt: usize,
	count: usize,
	le: bool,
) -> Option<String> {
	if fmt == 0 || fmt >= FMT_SIZES.len() {
		return None;
	}
	let unit = FMT_SIZES[fmt];
	let total = count.checked_mul(unit)?;
	let data = if total <= 4 {
		raw.get(entry_pos + 8..entry_pos + 12)?
	} else {
		let off = ru32(raw, entry_pos + 8, le)? as usize;
		raw.get(off..off.checked_add(total)?)?
	};
	format_value(data, fmt, count, le)
}

fn format_value(data: &[u8], fmt: usize, count: usize, le: bool) -> Option<String> {
	match fmt {
		2 => {
			let end = count.min(data.len());
			let s = String::from_utf8_lossy(&data[..end]);
			Some(s.trim_end_matches('\0').to_string())
		}
		1 | 6 => {
			if count == 1 {
				Some(data[0].to_string())
			} else if count <= 8 {
				let v: Vec<_> = data.iter().take(count).map(|b| b.to_string()).collect();
				Some(v.join(", "))
			} else {
				Some(format!("{count} bytes"))
			}
		}
		7 => {
			let end = count.min(data.len());
			if count <= 48
				&& data[..end]
					.iter()
					.all(|&b| b.is_ascii_graphic() || b == b' ' || b == 0)
			{
				let s: String = data[..end]
					.iter()
					.filter(|&&b| b != 0)
					.map(|&b| b as char)
					.collect();
				if !s.is_empty() {
					return Some(s);
				}
			}
			Some(format!("{count} bytes"))
		}
		3 | 8 => format_ints(data, count, 2, le),
		4 | 9 => format_ints(data, count, 4, le),
		5 | 10 => format_rationals(data, count, le),
		_ => Some(format!("{count} value(s)")),
	}
}

fn format_ints(data: &[u8], count: usize, width: usize, le: bool) -> Option<String> {
	if count > 8 {
		return Some(format!("{count} values"));
	}
	let vals: Vec<String> = (0..count)
		.filter_map(|i| {
			let off = i * width;
			if width == 2 {
				ru16(data, off, le).map(|v| v.to_string())
			} else {
				ru32(data, off, le).map(|v| v.to_string())
			}
		})
		.collect();
	Some(vals.join(", "))
}

fn format_rationals(data: &[u8], count: usize, le: bool) -> Option<String> {
	if count > 4 {
		return Some(format!("{count} rationals"));
	}
	let vals: Vec<String> = (0..count)
		.filter_map(|i| {
			let off = i * 8;
			let n = ru32(data, off, le)?;
			let d = ru32(data, off + 4, le)?;
			Some(if d == 0 {
				format!("{n}/0")
			} else if d == 1 {
				n.to_string()
			} else if n % d == 0 {
				(n / d).to_string()
			} else {
				format!("{n}/{d}")
			})
		})
		.collect();
	Some(vals.join(", "))
}

// ── Tag names ──────────────────────────────────────────

fn tag_name(tag: u16, section: &str) -> String {
	let name: &str = match section {
		"GPS" => match tag {
			0x0000 => "Version ID",
			0x0001 => "Latitude Ref",
			0x0002 => "Latitude",
			0x0003 => "Longitude Ref",
			0x0004 => "Longitude",
			0x0005 => "Altitude Ref",
			0x0006 => "Altitude",
			0x0007 => "Time Stamp",
			0x0008 => "Satellites",
			0x0009 => "Status",
			0x000A => "Measure Mode",
			0x000B => "DOP",
			0x000C => "Speed Ref",
			0x000D => "Speed",
			0x000E => "Track Ref",
			0x000F => "Track",
			0x0010 => "Img Direction Ref",
			0x0011 => "Img Direction",
			0x0012 => "Map Datum",
			0x001D => "Date Stamp",
			_ => "",
		},
		"Exif" => match tag {
			0x829A => "Exposure Time",
			0x829D => "F-Number",
			0x8822 => "Exposure Program",
			0x8827 => "ISO Speed",
			0x9000 => "Exif Version",
			0x9003 => "Date/Time Original",
			0x9004 => "Date/Time Digitized",
			0x9101 => "Components Config",
			0x9102 => "Compressed Bits/Pixel",
			0x9201 => "Shutter Speed",
			0x9202 => "Aperture",
			0x9203 => "Brightness",
			0x9204 => "Exposure Bias",
			0x9205 => "Max Aperture",
			0x9206 => "Subject Distance",
			0x9207 => "Metering Mode",
			0x9208 => "Light Source",
			0x9209 => "Flash",
			0x920A => "Focal Length",
			0x9214 => "Subject Area",
			0x927C => "Maker Note",
			0x9286 => "User Comment",
			0xA000 => "FlashPix Version",
			0xA001 => "Color Space",
			0xA002 => "Pixel X Dimension",
			0xA003 => "Pixel Y Dimension",
			0xA005 => "Interop IFD Pointer",
			0xA20E => "Focal Plane X Res",
			0xA20F => "Focal Plane Y Res",
			0xA210 => "Focal Plane Res Unit",
			0xA217 => "Sensing Method",
			0xA300 => "File Source",
			0xA301 => "Scene Type",
			0xA302 => "CFA Pattern",
			0xA401 => "Custom Rendered",
			0xA402 => "Exposure Mode",
			0xA403 => "White Balance",
			0xA404 => "Digital Zoom Ratio",
			0xA405 => "Focal Length (35mm)",
			0xA406 => "Scene Capture Type",
			0xA407 => "Gain Control",
			0xA408 => "Contrast",
			0xA409 => "Saturation",
			0xA40A => "Sharpness",
			0xA420 => "Image Unique ID",
			0xA430 => "Camera Owner",
			0xA431 => "Body Serial Number",
			0xA432 => "Lens Specification",
			0xA433 => "Lens Make",
			0xA434 => "Lens Model",
			0xA435 => "Lens Serial Number",
			_ => "",
		},
		_ => match tag {
			0x0100 => "Image Width",
			0x0101 => "Image Height",
			0x0102 => "Bits Per Sample",
			0x0103 => "Compression",
			0x0106 => "Photometric Interp",
			0x010E => "Image Description",
			0x010F => "Make",
			0x0110 => "Model",
			0x0111 => "Strip Offsets",
			0x0112 => "Orientation",
			0x0115 => "Samples Per Pixel",
			0x0116 => "Rows Per Strip",
			0x0117 => "Strip Byte Counts",
			0x011A => "X Resolution",
			0x011B => "Y Resolution",
			0x011C => "Planar Config",
			0x0128 => "Resolution Unit",
			0x0131 => "Software",
			0x0132 => "Date/Time",
			0x013B => "Artist",
			0x0201 => "Thumbnail Offset",
			0x0202 => "Thumbnail Length",
			0x0213 => "YCbCr Positioning",
			0x8298 => "Copyright",
			_ => "",
		},
	};
	if name.is_empty() {
		format!("Tag 0x{tag:04X}")
	} else {
		name.to_string()
	}
}

// ── UI Component ───────────────────────────────────────

#[component]
pub fn ExifViewer() -> impl IntoView {
	let (orig_size, set_orig_size) = signal(0usize);
	let (input_name, set_input_name) = signal(String::new());
	let (format, set_format) = signal(None::<ContainerFormat>);
	let (entries, set_entries) = signal(Vec::<ExifEntry>::new());
	let (stripped, set_stripped) = signal(Vec::<u8>::new());
	let (stripped_size, set_stripped_size) = signal(0usize);
	let (preview_url, set_preview_url) = signal(String::new());
	let (error, set_error) = signal(String::new());

	let has_file = move || format.get().is_some();
	let has_exif = move || !entries.get().is_empty();

	let on_file = Callback::new(move |(name, bytes): (String, Vec<u8>)| {
		set_input_name.set(name);
		set_orig_size.set(bytes.len());

		match detect_format(&bytes) {
			Ok(fmt) => {
				set_format.set(Some(fmt));

				let old = preview_url.get_untracked();
				if !old.is_empty() {
					let _ = web_sys::Url::revoke_object_url(&old);
				}
				if let Ok(url) = util::blob_url(&bytes, fmt.mime()) {
					set_preview_url.set(url);
				}

				let raw = match fmt {
					ContainerFormat::Jpeg => jpeg_exif_raw(&bytes),
					ContainerFormat::Png => png_exif_raw(&bytes),
				};
				set_entries.set(raw.map(parse_tiff).unwrap_or_default());

				match match fmt {
					ContainerFormat::Jpeg => jpeg_strip_exif(&bytes),
					ContainerFormat::Png => png_strip_exif(&bytes),
				} {
					Ok(clean) => {
						set_stripped_size.set(clean.len());
						set_stripped.set(clean);
					}
					Err(e) => {
						set_stripped_size.set(0);
						set_stripped.set(Vec::new());
						set_error.set(e);
						return;
					}
				}
				set_error.set(String::new());
			}
			Err(e) => {
				set_error.set(e);
				set_format.set(None);
				set_entries.set(Vec::new());
				set_stripped.set(Vec::new());
				set_stripped_size.set(0);
			}
		}
	});

	let on_download = move |_| {
		let bytes = stripped.get();
		if bytes.is_empty() {
			return;
		}
		let fmt = format.get().unwrap_or(ContainerFormat::Jpeg);
		let name = input_name.get();
		let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name);
		let filename = format!("{stem}_clean.{}", fmt.ext());
		util::trigger_download(&bytes, &filename, fmt.mime());
	};

	let savings_text = move || {
		let orig = orig_size.get();
		let out = stripped_size.get();
		if orig == 0 || out == 0 {
			return String::new();
		}
		if out < orig {
			let pct = (1.0 - out as f64 / orig as f64) * 100.0;
			format!("{:.1}% smaller", pct)
		} else {
			"Same size".into()
		}
	};

	let savings_color = move || {
		if stripped_size.get() < orig_size.get() {
			"color: var(--success-fg);"
		} else {
			"color: var(--fg-muted);"
		}
	};

	view! {
		<ToolLayout meta=&META>
			<div class="flex flex-col gap-4">

				<FileDropZone
					on_file=on_file
					accept="image/jpeg,image/png".to_string()
					label="Drop a JPEG or PNG image here".to_string()
				/>

				{move || {
					let e = error.get();
					if !e.is_empty() {
						view! {
							<div
								class="p-3 rounded text-sm"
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

				{move || {
					if !has_file() {
						return view! { <span /> }.into_any();
					}

					let fmt = format.get().unwrap_or(ContainerFormat::Jpeg);

					view! {
						<div class="flex flex-col gap-4">

							// Preview
							<div class="panel">
								<div class="panel-header">
									<span>{fmt.label()}</span>
									<span
										class="text-xs font-mono"
										style="color: var(--fg-muted);"
									>
										{move || util::format_bytes(orig_size.get())}
									</span>
								</div>
								<div
									class="p-4 flex justify-center"
									style="background: var(--page-bg); min-height: 120px;"
								>
									<img
										src=move || preview_url.get()
										class="max-w-full max-h-48 object-contain"
										alt="Preview"
									/>
								</div>
							</div>

							// Metadata table
							<div class="panel">
								<div class="panel-header">
									<span>"EXIF Metadata"</span>
									<span
										class="text-xs"
										style="color: var(--fg-muted);"
									>
										{move || {
											let n = entries.get().len();
											if n == 0 {
												"No entries".to_string()
											} else {
												format!("{n} entries")
											}
										}}
									</span>
								</div>

								{move || {
									let items = entries.get();
									if items.is_empty() {
										view! {
											<div
												class="p-4 text-sm"
												style="color: var(--fg-muted);"
											>
												"No EXIF metadata found in this image."
											</div>
										}
										.into_any()
									} else {
										view! {
											<div style="overflow-x: auto;">
												<table class="w-full text-sm">
													<thead>
														<tr style="border-bottom: 1px solid var(--border-default);">
															<th
																class="text-left px-4 py-2 font-medium"
																style="color: var(--fg-muted);"
															>
																"Section"
															</th>
															<th
																class="text-left px-4 py-2 font-medium"
																style="color: var(--fg-muted);"
															>
																"Tag"
															</th>
															<th
																class="text-left px-4 py-2 font-medium"
																style="color: var(--fg-muted);"
															>
																"Value"
															</th>
														</tr>
													</thead>
													<tbody>
														{items
															.into_iter()
															.map(|e| {
																view! {
																	<tr style="border-bottom: 1px solid var(--border-default);">
																		<td
																			class="px-4 py-2 whitespace-nowrap"
																			style="color: var(--fg-muted);"
																		>
																			{e.section}
																		</td>
																		<td
																			class="px-4 py-2 whitespace-nowrap font-mono"
																			style="color: var(--fg-default);"
																		>
																			{e.tag_name}
																		</td>
																		<td
																			class="px-4 py-2 break-all"
																			style="color: var(--fg-default);"
																		>
																			{e.value}
																		</td>
																	</tr>
																}
															})
															.collect::<Vec<_>>()}
													</tbody>
												</table>
											</div>
										}
										.into_any()
									}
								}}
							</div>

							// Strip + download
							{move || {
								if !has_exif() {
									return view! { <span /> }.into_any();
								}
								view! {
									<div class="panel">
										<div class="panel-header">
											<span>"Strip EXIF"</span>
										</div>
										<div class="p-4 flex items-center justify-between">
											<div class="flex flex-col gap-1">
												<span
													class="text-sm font-mono"
													style="color: var(--fg-default);"
												>
													{move || {
														format!(
															"{} \u{2192} {}",
															util::format_bytes(orig_size.get()),
															util::format_bytes(stripped_size.get()),
														)
													}}
												</span>
												<span
													class="text-xs font-semibold"
													style=savings_color
												>
													{savings_text}
												</span>
											</div>
											<button
												class="btn-base btn-primary btn-sm"
												on:click=on_download
												disabled=move || stripped_size.get() == 0
											>
												<Icon icon=icondata::OcDownloadSm />
												"Download"
											</button>
										</div>
									</div>
								}
								.into_any()
							}}
						</div>
					}
					.into_any()
				}}
			</div>
		</ToolLayout>
	}
}
