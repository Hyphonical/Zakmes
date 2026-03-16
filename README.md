# Zakmes

A browser-first developer toolbox written in Rust + WebAssembly.

Zakmes runs fully client-side: no backend, no account, no telemetry pipeline. It ships as static files and currently contains 26 tools across 7 categories.

## What Is In This Repo

- Leptos SPA (client-side routing)
- Rust tool implementations grouped by domain in `src/tools/`
- Shared UI components and state hooks
- Tailwind CSS build via Trunk pre-build hooks
- PWA assets (`manifest.json`, `sw.js`)

## Current Tool Catalog

Source of truth is `src/registry.rs` and route declarations in `src/app.rs`.

### Text

| Name | Route | Module |
|---|---|---|
| Text Analyzer | `/text/text-analyzer` | `src/tools/text/text_analyzer.rs` |
| Case Converter | `/text/case` | `src/tools/text/case_converter.rs` |
| Diff Viewer | `/text/diff` | `src/tools/text/diff_viewer.rs` |
| Lorem Ipsum Generator | `/text/lorem` | `src/tools/text/lorem_generator.rs` |
| String Escape / Unescape | `/text/string-escape` | `src/tools/text/string_escape.rs` |
| Regex Tester | `/text/regex` | `src/tools/text/regex_tester.rs` |
| Markdown Preview | `/text/markdown-preview` | `src/tools/text/markdown_preview.rs` |

### Data

| Name | Route | Module |
|---|---|---|
| JSON Viewer | `/data/json` | `src/tools/data/json_viewer.rs` |
| UUID Generator | `/data/uuid` | `src/tools/data/uuid_generator.rs` |
| Hash Generator | `/data/hash` | `src/tools/data/hash_generator.rs` |
| Data Converter | `/data/serialization-converter` | `src/tools/data/serialization_converter.rs` |

### Encoding

| Name | Route | Module |
|---|---|---|
| Base64 Encode / Decode | `/encoding/base64` | `src/tools/encoding/base64_codec.rs` |
| URL Encoder / Decoder | `/encoding/url` | `src/tools/encoding/url_encoder.rs` |
| JWT Decoder | `/encoding/jwt` | `src/tools/encoding/jwt_decoder.rs` |
| Number Base Converter | `/encoding/base-converter` | `src/tools/encoding/number_base_converter.rs` |
| Password Generator | `/encoding/password` | `src/tools/encoding/password_generator.rs` |
| QR Code Generator | `/encoding/qr-generator` | `src/tools/encoding/qr_generator.rs` |

### Web

| Name | Route | Module |
|---|---|---|
| Color Converter | `/web/color` | `src/tools/web/color_converter.rs` |
| Unit Converter | `/web/unit-converter` | `src/tools/web/unit_converter.rs` |

### Media

| Name | Route | Module |
|---|---|---|
| Image Converter | `/media/image-converter` | `src/tools/media/image_converter.rs` |
| Image Optimizer | `/media/image-optimizer` | `src/tools/media/image_optimizer.rs` |
| Background Remover | `/media/bg-remover` | `src/tools/media/bg_remover.rs` |
| Image Resizer | `/media/image-resizer` | `src/tools/media/image_resizer.rs` |

### Time

| Name | Route | Module |
|---|---|---|
| Unix Timestamp | `/time/timestamp` | `src/tools/time/timestamp_converter.rs` |

### DevOps

| Name | Route | Module |
|---|---|---|
| Docker <-> Compose | `/devops/docker-compose` | `src/tools/devops/docker_compose.rs` |
| Chmod Calculator | `/devops/chmod-calculator` | `src/tools/devops/chmod_calculator.rs` |

## Project Structure

```text
.
|- Cargo.toml
|- index.html
|- input.css
|- manifest.json
|- sw.js
|- src/
|  |- main.rs
|  |- app.rs
|  |- registry.rs
|  |- components.rs
|  |- hooks.rs
|  |- settings.rs
|  |- toast.rs
|  |- util.rs
|  `- tools/
|     |- mod.rs
|     |- text/
|     |- data/
|     |- encoding/
|     |- web/
|     |- media/
|     |- time/
|     `- devops/
|- public/
|- style/
|  `- output.css
`- .trunk.toml
```

## Architecture Overview

- Entry point: `src/main.rs`
- App shell + routes: `src/app.rs`
- Tool metadata and categories: `src/registry.rs`
- Reusable controls/layout: `src/components.rs`
- Persistent per-tool state (URL + localStorage): `src/hooks.rs`
- Global app settings context: `src/settings.rs`
- Toast notifications: `src/toast.rs`
- File/blob helpers: `src/util.rs`

Each tool module provides:

- `META: ToolMeta` for catalog/search/category metadata
- A Leptos component exported as the tool view
- Optional pure helper functions used by the UI

## Development

### Prerequisites

- Rust 1.88+
- `wasm32-unknown-unknown` target
- Trunk
- Node.js + npx (required for Tailwind pre-build hook in `.trunk.toml`)

### Setup

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

### Run locally

```bash
trunk serve --open
```

Default dev URL: `http://127.0.0.1:8080`

### Production build

```bash
trunk build --release
```

Build output is written to `dist/`.

## Styling Pipeline

Trunk runs this pre-build hook (see `.trunk.toml`):

```bash
npx @tailwindcss/cli -i input.css -o style/output.css --minify
```

Theme tokens and component styling live in `input.css`.

## Documentation

Additional implementation docs are in `docs/`:

- `docs/index.md`
- `docs/functions-core.md`
- `docs/functions-text.md`
- `docs/functions-data.md`
- `docs/functions-encoding.md`
- `docs/functions-web-time.md`
- `docs/functions-media.md`
- `docs/functions-devops.md`

## License

MIT. See `LICENSE`.
