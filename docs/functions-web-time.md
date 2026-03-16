# Web and Time Tool Functions

## `src/tools/web/color_converter.rs`

- `hex_to_rgb(hex) -> Option<Rgb>`
  - Parses 6-digit hex color input.
- `rgb_to_hex(c) -> String`
- `rgb_to_hsl(c) -> Hsl`
- `rgb_to_hsv(c) -> Hsv`
- `format_rgb`, `format_hsl`, `format_hsv`
  - User-facing display string helpers.
- `ColorConverter()`
  - Color picker + freeform hex input + derived format outputs.

## `src/tools/web/unit_converter.rs`

- `UnitCategory` enum
  - Includes lookup helpers: `all`, `key`, `label`, `from_key`, `units`, `default_from`, `default_to`.
- `convert_unit(value, from, to, category) -> Option<f64>`
  - Main conversion engine (factor-based, with temperature special-case).
- `convert_temperature(value, from, to) -> f64`
  - Celsius normalization pipeline for temperature conversions.
- `format_result(val) -> String`
  - Human-friendly number formatting with precision/scientific fallback.
- `UnitConverter()`
  - Category-aware UI with unit selectors, swap, and formatted result.

## `src/tools/time/timestamp_converter.rs`

- `TimestampConverter()`
  - Accepts Unix seconds/milliseconds or RFC3339 date strings.
  - Derives seconds, milliseconds, ISO-8601, RFC-2822 outputs.
  - Includes quick-set "Now" action.

## Metadata Constant

Each module includes `META: ToolMeta` for registry/routing.
