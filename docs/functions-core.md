# Core Modules and Shared Runtime

This page documents major non-tool functions that define app behavior, routing, persistence, shared UI, and browser interop.

## Entry and App Shell

### `src/main.rs`

- `main()`
  - Initializes panic hook (`console_error_panic_hook`), WASM logger, and mounts the Leptos app to `<body>`.

### `src/app.rs`

- `App() -> impl IntoView`
  - Root component.
  - Provides global toaster/settings context.
  - Defines all category and tool routes.
- `get_initial_theme() -> String`
  - Reads saved theme from `localStorage`; falls back to system preference (`matchMedia`) and then `light`.
- `apply_theme(theme: &str)`
  - Sets `data-theme` on the document root and persists theme to `localStorage`.
- `Nav() -> impl IntoView`
  - Header UI with settings panel, theme switcher, and GitHub link.
- `HomePage() -> impl IntoView`
  - Hero + tool catalog landing page.
- `CategoryPage() -> impl IntoView`
  - Dynamic category route (`/:category`), maps slug to `Category`.
- `Catalog(category_filter: Option<Category>) -> impl IntoView`
  - Search/filter + grouped tool cards.
- `NotFound() -> impl IntoView`
  - 404 page.
- `Footer() -> impl IntoView`
  - Global footer.

## Registry and Metadata

### `src/registry.rs`

- `Category::slug(&self) -> &'static str`
  - Stable URL slug used in paths.
- `Category::label(&self) -> &'static str`
  - Human-readable category name for UI.
- `Category::all() -> &'static [Category]`
  - Ordered category list used for catalog rendering.
- `Category::from_slug(slug: &str) -> Option<Self>`
  - Converts route slug to enum variant.
- `ToolMeta::path(&self) -> String`
  - Generates final route `/{category}/{id}`.
- `all_tools() -> Vec<&'static ToolMeta>`
  - Central catalog of all tools used by search and cards.

## Shared State and Settings

### `src/hooks.rs`

- `use_tool_state<T>(key, default_val) -> (ReadSignal<T>, WriteSignal<T>)`
  - Bidirectional state persistence hook.
  - Read order: URL query param -> localStorage -> default.
  - Write behavior: syncs to localStorage and URL query string (for short values).

### `src/settings.rs`

- `provide_settings()`
  - Initializes app-level settings signals from localStorage and provides them via context.
- `use_settings() -> AppSettings`
  - Accessor for shared settings context.
- Internal helpers:
  - `read_local(key)` / `write_local(key, val)` localStorage wrappers.

## Toast System

### `src/toast.rs`

- `Toaster::push(kind, message)`
  - Adds toast and schedules auto-dismiss after 4 seconds.
- `Toaster::info/success/warning/error(...)`
  - Convenience wrappers for typed toasts.
- `provide_toaster()` / `use_toast()`
  - Context provider + accessor.
- `ToastContainer()`
  - Renders active toasts.
- `ToastItem(...)`
  - Per-toast UI with icon styling and manual dismiss.

## Shared Utility Functions

### `src/util.rs`

- `blob_url(bytes, mime) -> Result<String, String>`
  - Creates object URL from bytes for preview/download links.
- `trigger_download(bytes, filename, mime)`
  - Programmatically downloads byte data in browser.
- `format_bytes(n) -> String`
  - Friendly B/KB/MB size formatter.
- `image_dimensions(bytes) -> Option<(u32, u32)>`
  - Decodes image dimensions from bytes.
- `guess_mime(filename) -> &'static str`
  - Extension-to-MIME helper for image-related tools.

## Reusable UI Components

### `src/components.rs`

Major reusable component entry points:

- `ToolLayout(meta, children)` breadcrumb + heading shell per tool.
- `InputPanel(...)` standardized text input panel.
- `OutputPanel(...)` standardized output panel.
- `CopyButton(value)` clipboard action + success toast.
- `SegmentedControl(options, value, set_value)` compact mode switcher.
- `ValueRow(...)` labeled output row with optional prefix/copy.
- `FileDropZone(on_file, ...)` drag-drop / click-to-upload file input.
- `Checkbox`, `Slider`, `Toggle` shared form controls.
- `ImagePreview`, `ImageCompare`, `DownloadButton`, `ProgressBar` media-focused reusable widgets.
