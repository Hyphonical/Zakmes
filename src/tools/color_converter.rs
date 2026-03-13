use leptos::prelude::*;

use crate::components::*;
use crate::registry::*;

pub const META: ToolMeta = ToolMeta {
    id: "color",
    name: "Color Converter",
    description: "Convert colors between HEX, RGB, and HSL formats",
    icon: "🎨",
    category: Category::Web,
    keywords: &["color", "hex", "rgb", "hsl", "convert", "picker", "css"],
};

// ── Pure logic ────────────────────────────────────────────

pub struct ColorInfo {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub fn parse_color(input: &str) -> Result<ColorInfo, String> {
    let input = input.trim();

    let (r, g, b) = if let Some(hex) = input.strip_prefix('#') {
        parse_hex(hex)?
    } else if input.starts_with("rgb") {
        parse_rgb(input)?
    } else if input.starts_with("hsl") {
        parse_hsl_to_rgb(input)?
    } else if input.len() == 6 && input.chars().all(|c| c.is_ascii_hexdigit()) {
        parse_hex(input)?
    } else {
        return Err("Enter a color as #hex, rgb(...), or hsl(...)".to_string());
    };

    let (h, s, l) = rgb_to_hsl(r, g, b);

    Ok(ColorInfo {
        hex: format!("#{:02x}{:02x}{:02x}", r, g, b),
        rgb: format!("rgb({r}, {g}, {b})"),
        hsl: format!("hsl({h}, {s}%, {l}%)"),
        r,
        g,
        b,
    })
}

fn parse_hex(hex: &str) -> Result<(u8, u8, u8), String> {
    let hex = hex.trim_start_matches('#');
    let expanded = match hex.len() {
        3 => {
            let chars: Vec<char> = hex.chars().collect();
            format!(
                "{0}{0}{1}{1}{2}{2}",
                chars[0], chars[1], chars[2]
            )
        }
        6 => hex.to_string(),
        _ => return Err("Invalid hex: use 3 or 6 digits".to_string()),
    };
    let r = u8::from_str_radix(&expanded[0..2], 16).map_err(|_| "Invalid hex".to_string())?;
    let g = u8::from_str_radix(&expanded[2..4], 16).map_err(|_| "Invalid hex".to_string())?;
    let b = u8::from_str_radix(&expanded[4..6], 16).map_err(|_| "Invalid hex".to_string())?;
    Ok((r, g, b))
}

fn parse_rgb(input: &str) -> Result<(u8, u8, u8), String> {
    let inner = input
        .trim_start_matches("rgba(")
        .trim_start_matches("rgb(")
        .trim_end_matches(')');
    let parts: Vec<&str> = inner.split([',', ' ']).filter(|s| !s.is_empty()).collect();
    if parts.len() < 3 {
        return Err("Invalid rgb: use rgb(r, g, b)".to_string());
    }
    let r: u8 = parts[0].trim().parse().map_err(|_| "Invalid R value".to_string())?;
    let g: u8 = parts[1].trim().parse().map_err(|_| "Invalid G value".to_string())?;
    let b: u8 = parts[2].trim().parse().map_err(|_| "Invalid B value".to_string())?;
    Ok((r, g, b))
}

fn parse_hsl_to_rgb(input: &str) -> Result<(u8, u8, u8), String> {
    let inner = input
        .trim_start_matches("hsla(")
        .trim_start_matches("hsl(")
        .trim_end_matches(')');
    let parts: Vec<&str> = inner.split([',', ' ']).filter(|s| !s.is_empty()).collect();
    if parts.len() < 3 {
        return Err("Invalid hsl: use hsl(h, s%, l%)".to_string());
    }
    let h: f64 = parts[0].trim().trim_end_matches("deg").parse().map_err(|_| "Invalid H".to_string())?;
    let s: f64 = parts[1].trim().trim_end_matches('%').parse().map_err(|_| "Invalid S".to_string())? / 100.0;
    let l: f64 = parts[2].trim().trim_end_matches('%').parse().map_err(|_| "Invalid L".to_string())? / 100.0;

    let (r, g, b) = hsl_to_rgb(h, s, l);
    Ok((r, g, b))
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s == 0.0 {
        let v = (l * 255.0).round() as u8;
        return (v, v, v);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let h = h / 360.0;
    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 { t += 1.0; }
    if t > 1.0 { t -= 1.0; }
    if t < 1.0 / 6.0 { return p + (q - p) * 6.0 * t; }
    if t < 1.0 / 2.0 { return q; }
    if t < 2.0 / 3.0 { return p + (q - p) * (2.0 / 3.0 - t) * 6.0; }
    p
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u16, u16) {
    let r = r as f64 / 255.0;
    let g = g as f64 / 255.0;
    let b = b as f64 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;

    if (max - min).abs() < f64::EPSILON {
        return (0, 0, (l * 100.0).round() as u16);
    }

    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if (max - r).abs() < f64::EPSILON {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < f64::EPSILON {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };

    ((h * 60.0).round() as u16, (s * 100.0).round() as u16, (l * 100.0).round() as u16)
}

// ── Component ─────────────────────────────────────────────

#[component]
pub fn ColorConverter() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    let parsed = move || {
        let text = input.get();
        if text.trim().is_empty() {
            return None;
        }
        Some(parse_color(&text))
    };

    view! {
        <ToolLayout
            category=META.category.label()
            category_slug=META.category.slug()
            name=META.name
            description=META.description
        >
            <TextInput
                label="Color"
                placeholder="#1f6feb or rgb(31, 111, 235) or hsl(215, 80%, 52%)"
                value=input
                set_value=set_input
            />

            <div class="mt-4">
                {move || match parsed() {
                    None => view! {
                        <div class="panel">
                            <div class="panel-header"><span>"Output"</span></div>
                            <div
                                class="p-6 text-center text-[14px]"
                                style="background: var(--page-bg-inset); color: var(--fg-muted);"
                            >
                                "Enter a color above to see conversions"
                            </div>
                        </div>
                    }.into_any(),
                    Some(Err(e)) => {
                        let msg = e.clone();
                        view! { <Flash variant=FlashVariant::Danger>"⚠ " {msg}</Flash> }.into_any()
                    },
                    Some(Ok(info)) => {
                        let hex = info.hex.clone();
                        let rgb = info.rgb.clone();
                        let hsl = info.hsl.clone();
                        let preview_bg = hex.clone();

                        let hex_sig = Signal::derive({ let v = hex.clone(); move || v.clone() });
                        let rgb_sig = Signal::derive({ let v = rgb.clone(); move || v.clone() });
                        let hsl_sig = Signal::derive({ let v = hsl.clone(); move || v.clone() });

                        view! {
                            <div class="flex flex-col gap-3">
                                // Preview
                                <div
                                    class="h-20 rounded-[6px]"
                                    style=format!(
                                        "background: {preview_bg}; border: 1px solid var(--border-default);"
                                    )
                                />

                                // Values
                                <div class="panel">
                                    <div class="panel-header">
                                        <span>"HEX"</span>
                                        <CopyButton value=hex_sig />
                                    </div>
                                    <div
                                        class="font-mono text-[13px] p-3"
                                        style="background: var(--page-bg-inset); color: var(--fg-default);"
                                    >
                                        {hex}
                                    </div>
                                </div>
                                <div class="panel">
                                    <div class="panel-header">
                                        <span>"RGB"</span>
                                        <CopyButton value=rgb_sig />
                                    </div>
                                    <div
                                        class="font-mono text-[13px] p-3"
                                        style="background: var(--page-bg-inset); color: var(--fg-default);"
                                    >
                                        {rgb}
                                    </div>
                                </div>
                                <div class="panel">
                                    <div class="panel-header">
                                        <span>"HSL"</span>
                                        <CopyButton value=hsl_sig />
                                    </div>
                                    <div
                                        class="font-mono text-[13px] p-3"
                                        style="background: var(--page-bg-inset); color: var(--fg-default);"
                                    >
                                        {hsl}
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    },
                }}
            </div>
        </ToolLayout>
    }
}