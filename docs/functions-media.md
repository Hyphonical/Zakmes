# Media Tool Functions

## `src/tools/media/image_converter.rs`

- `convert_image(input, target) -> Result<Vec<u8>, String>`
  - Decodes source bytes and re-encodes to target format.
  - Includes ICO-specific size handling (max 256 px).
- `to_image_format(key) -> image::ImageFormat`
- `mime_for(key) -> &'static str`
- `detect_input_format(bytes) -> &'static str`
- `ImageConverter()`
  - Upload -> format selection -> conversion -> preview/download workflow.

## `src/tools/media/image_optimizer.rs`

Core enums:

- `ResolvedFormat` (`Jpeg`, `Png`, `WebP`)
- `PngCompLevel` (`Fast`, `Default`, `Best`)
- `PngFilter` (`NoFilter`, `Sub`, `Up`, `Average`, `Paeth`)

Major functions:

- `detect_format(input) -> Result<ResolvedFormat, String>`
- `decode(input) -> Result<DynamicImage, String>`
- `encode(img, format, jpeg_quality, png_comp, png_filter) -> Result<Vec<u8>, String>`
  - Dispatches to format-specific encoders.
- `encode_jpeg`, `encode_png`, `encode_webp`
  - Format-level encoder implementations.
- `ImageOptimizer()`
  - UI for quality/compression tuning and size comparison.

## `src/tools/media/image_resizer.rs`

- `resize_image(input, width, height, mode, filter) -> Result<Vec<u8>, String>`
  - Supports fit/exact/fill strategies and multiple resampling filters.
  - Encodes output as PNG.
- `ImageResizer()`
  - Handles file loading, aspect-ratio lock, presets, live preview, and download.

## `src/tools/media/bg_remover.rs`

WASM bridge:

- JS imports:
  - `detect_device()`
  - `bg_remove(blob, model, progress_cb)`

Rust helpers:

- `bytes_to_blob(bytes, mime) -> Result<web_sys::Blob, String>`
  - Converts byte buffer into browser Blob for model input.

UI/flow:

- `BgRemover()`
  - Upload image, pick model, run async removal, track progress state, and expose result download.

## Metadata Constant

Each media module defines `META: ToolMeta`.
