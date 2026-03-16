# Data Tool Functions

## `src/tools/data/json_viewer.rs`

- `format_json(input) -> Result<String, String>`
  - Parse + pretty-print JSON.
- `minify_json(input) -> Result<String, String>`
  - Parse + compact JSON output.
- `validate_json(input) -> String`
  - Returns human-readable validity message.
- `JsonViewer()`
  - UI that switches between format/minify/validate modes.

## `src/tools/data/serialization_converter.rs`

- `SerFormat` enum (`Json`, `Yaml`, `Toml`)
- `SerFormat::from_key`, `SerFormat::label`
- `convert(input, from, to) -> Result<String, String>`
  - Main conversion API.
  - Pipeline: parse source -> intermediate `serde_json::Value` -> serialize target.
- Internal converters:
  - `parse_to_ir(...)`
  - `serialize_from_ir(...)`
- `SerializationConverter()`
  - UI with source/target selectors and swap action.

## `src/tools/data/uuid_generator.rs`

- `generate_v4() -> String`
  - Random UUID v4.
- `generate_v7() -> String`
  - Time-ordered UUID v7.
- `UuidGenerator()`
  - Single and bulk generation UI with persisted version/count settings.

## `src/tools/data/hash_generator.rs`

- `hash_hex<D: Digest>(input) -> String`
  - Generic digest function producing lowercase hex.
- `hash_blake3(input) -> String`
  - BLAKE3 helper.
- `Security::label()` / `Security::color()`
  - UI metadata for algorithm safety annotations.
- `HashGenerator()`
  - Computes multiple algorithm outputs from one input and groups by family/security.

## Metadata Constant

Every data module includes `META: ToolMeta` for listing and routing.
