
# Zakmes 🧰

**A pocketknife full of developer tools that runs entirely in your browser.**

No signups, no ads, no API calls, no data leaving your machine. Just open the site, use the tool, close the tab. Built with Rust and WebAssembly because your data is _yours_.

## Table of Contents

- [What's This About?](#whats-this-about)
- [Why Does This Exist?](#why-does-this-exist)
- [Features](#features-)
- [Tool List](#tool-list-)
- [Quick Start](#quick-start-)
- [Self-Hosting](#self-hosting-)
- [MCP Server](#mcp-server-)
- [Adding a Tool](#adding-a-tool-)
- [Feature Flags](#feature-flags-)
- [Architecture](#architecture-)
- [Caveats & Limits](#caveats--limits-)
- [Roadmap](#roadmap-)
- [Tech Stack](#tech-stack)
- [Contributing](#contributing)
- [License](#license)

## What's This About?

Zakmes (Dutch/Flemish for "pocketknife") is a collection of developer, designer, and content tools that all run client-side in your browser. The entire application is written in Rust, compiled to WebAssembly, and served as static files. There is no backend. There is no server processing your data. When you paste JSON into the formatter, it never leaves your browser tab.

Every tool saves your last input to `localStorage` so you don't lose work if you accidentally close the tab. Every tool supports shareable URLs — encode your state into a link and send it to a coworker. Every tool works offline once the page has loaded.

On top of that, Zakmes ships with an [MCP server](#mcp-server-) that exposes every tool to AI assistants. The same Rust functions that power the website are callable by Claude, Cursor, Zed, or any MCP-compatible client. Same logic, two interfaces — a website for humans, an MCP server for LLMs.

## Why Does This Exist?

Because the internet has made simple operations hostile:

1. Google "base64 decode online"
2. Click first result
3. Cookie banner
4. Accept cookies (or spend 45 seconds finding the reject button that's designed to be invisible)
5. Newsletter popup
6. Close popup
7. Scroll past 3 ads
8. Paste my string
9. _"Sign up for free to decode strings longer than 100 characters!"_
10. Close tab in quiet frustration
11. Open a terminal and write a one-liner instead
12. Mass-contemplate the state of the internet

Repeat for JSON formatting, URL encoding, UUID generation, image conversion, diff checking, regex testing, hash computation, JWT decoding, and literally every other trivial operation that takes 0.2ms of compute but somehow requires a SaaS platform with venture capital funding.

These are not hard problems. They don't need a server. They don't need your email address. They don't need to phone home with your data to some analytics dashboard. A few kilobytes of Rust compiled to WebAssembly can do all of this faster than the ad-tracking JavaScript on those sites takes to _load_.

I know I'm not the first person to build a free developer toolkit. [IT-Tools](https://github.com/CorentinTh/it-tools) exists. [CyberChef](https://gchq.github.io/CyberChef/) exists. [DevToys](https://devtoys.app/) exists. They're all good. But none of them are written in Rust, none of them offer an MCP server for AI assistants, and none of them let you compile only the tool categories you need. So here we are.

Zakmes is fast, free, private, and it'll stay that way. I'm not a company. There's no business model. There's no investor asking me to add a paywall. It's just me, some Rust, and a mass-contempt for the modern web.

## Features 🎯

- **🔒 Fully client-side** — Zero network requests after page load. Your data never leaves your browser. Not "we promise we don't store it" — it literally _can't_ leave, because there's no server to send it to.
- **⚡ Rust + WebAssembly** — All computation runs as compiled WASM, not interpreted JavaScript. Faster hashing, faster regex, faster image processing.
- **🤖 MCP server** — Every tool is available as an [MCP](https://modelcontextprotocol.io/) tool for AI assistants. Run `zakmes-mcp` locally and your AI can call any tool programmatically.
- **💾 Auto-save** — Every tool persists your last input to `localStorage`. Close the tab, come back tomorrow, your data is still there.
- **🔗 Shareable URLs** — Encode tool state into a URL and share it with anyone. They'll see exactly what you see.
- **🌙 Dark mode** — Light and dark themes, togglable, persisted to `localStorage`.
- **🔍 Instant search** — Find any tool from the homepage. Searches names, descriptions, and keywords.
- **📦 Self-hostable** — It's just static files. Host on any web server. Docker image included.
- **🧩 Feature-gated** — Build only the tool categories you need with Cargo feature flags. Want just encoding tools? Build with `--features encoding` and nothing else ships.
- **🪶 Lightweight** — The entire application (all tools included) compresses to under 2 MB. That's smaller than most React bundles _without_ any tools.
- **♿ Accessible** — Real DOM elements, real HTML, keyboard navigable, screen reader friendly. Not a canvas.
- **📱 Responsive** — Works on desktop, tablet, and mobile. Some tools are better on a wide screen, but nothing breaks on small screens.

## Tool List 🛠️

### Text

| Tool | Description |
|------|-------------|
| [Diff Viewer](/text/diff) | Side-by-side text comparison with inline change highlighting, word-level and character-level diffs |
| [Text Analyzer](/text/analyzer) | Word count, character count, line count, paragraph count, reading time, letter frequency |
| [Markdown Preview](/text/markdown) | Live markdown-to-HTML rendering with GitHub Flavored Markdown support |

### Data

| Tool | Description |
|------|-------------|
| [JSON Viewer](/data/json) | Format, validate, minify, and tree-view JSON data with syntax highlighting |
| [Data Converter](/data/converter) | Convert between JSON, YAML, TOML, and CSV bidirectionally |
| [UUID Generator](/data/uuid) | Generate v4 (random) and v7 (timestamp-sortable) UUIDs, single or bulk |
| [Hash Generator](/data/hash) | Compute MD5, SHA-256, SHA-512, and BLAKE3 hashes from text input or file upload |

### Encoding

| Tool | Description |
|------|-------------|
| [Base64 Codec](/encoding/base64) | Encode and decode Base64 strings, with file upload support |
| [URL Encoder](/encoding/url) | Percent-encode and decode URLs and URL components |
| [JWT Decoder](/encoding/jwt) | Decode JWT tokens, inspect header and payload, check expiry timestamps |

### Web

| Tool | Description |
|------|-------------|
| [Regex Tester](/web/regex) | Test regex patterns with real-time match highlighting and capture group extraction |
| [Color Converter](/web/color) | Convert between HEX, RGB, and HSL with a visual color picker |
| [Lorem Generator](/web/lorem) | Generate placeholder text with configurable paragraph, sentence, or word count |

### Media

| Tool | Description |
|------|-------------|
| [Image Converter](/media/image) | Convert between PNG, JPEG, and WebP, with resize and quality controls |
| [QR Generator](/media/qr) | Generate QR codes from text or URLs, downloadable as SVG or PNG |

> [!NOTE]
> More tools are added regularly. Video/audio conversion, syntax highlighting, timestamp tools, and more are planned. See the [Roadmap](#roadmap-) for what's coming.

## Quick Start 🚀

### Just Use It

Open **[zakmes.hypho.dev](https://zakmes.hypho.dev)** in your browser. There's nothing to install, nothing to configure, nothing to sign up for.

### Build From Source

If you want to build it yourself, contribute a tool, or self-host:

**Prerequisites:**
- [Rust](https://rustup.rs/) (1.87.0+)
- [Trunk](https://trunkrs.dev/) (`cargo install trunk`)
- [Node.js](https://nodejs.org/) (22+, for Tailwind CSS CLI)
- WASM target (`rustup target add wasm32-unknown-unknown`)

```bash
# Clone
git clone https://github.com/Hyphonical/Zakmes.git
cd Zakmes

# Dev server with hot reload
trunk serve --open
```

This starts a dev server at `http://localhost:8080`. Changes to any `.rs`, `.css`, or `.html` file trigger an automatic rebuild.

For a production build:

```bash
trunk build --release
```

Output goes to `dist/` — an `index.html`, a `.wasm` file, a small JS glue file, and your CSS. These are static files ready to deploy on any web server.

> [!TIP]
> First build takes a few minutes because it compiles the entire Rust dependency tree to WebAssembly. Subsequent builds are fast thanks to incremental compilation.

## Self-Hosting 🐳

Zakmes is just static files. Serve them from literally anything that can serve HTML.

### Docker

```bash
docker pull ghcr.io/hyphonical/zakmes:latest
docker run -p 8080:80 ghcr.io/hyphonical/zakmes:latest
```

Open `http://localhost:8080`.

### Docker Compose

```yaml
services:
  zakmes:
    image: ghcr.io/hyphonical/zakmes:latest
    ports:
      - "8080:80"
    restart: unless-stopped
```

### Custom Builds

Build with only the tool categories you need:

```bash
# Only text and encoding tools — smaller binary, fewer dependencies
trunk build --release --no-default-features --features text,encoding

# Only media tools
trunk build --release --no-default-features --features media
```

See [Feature Flags](#feature-flags-) for all available options.

### Web Server Configuration

The only requirement for any web server is **SPA fallback routing** — all unknown paths must serve `index.html` so client-side routing works.

<details>
<summary><strong>Caddy</strong></summary>

```
zakmes.example.com {
    root * /srv/zakmes
    file_server
    try_files {path} /index.html
    encode gzip
}
```
</details>

<details>
<summary><strong>Nginx</strong></summary>

```nginx
server {
    listen 80;
    server_name zakmes.example.com;
    root /var/www/zakmes;
    index index.html;

    location / {
        try_files $uri $uri/ /index.html;
    }

    gzip on;
    gzip_types application/wasm application/javascript text/css;
}
```
</details>

<details>
<summary><strong>Apache</strong></summary>

```apache
<VirtualHost *:80>
    DocumentRoot /var/www/zakmes

    <Directory /var/www/zakmes>
        FallbackResource /index.html
    </Directory>

    AddEncoding gzip .gz
    AddType application/wasm .wasm
</VirtualHost>
```
</details>

<details>
<summary><strong>Python (quick testing)</strong></summary>

```bash
trunk build --release
cd dist
python -m http.server 8080
```

> [!WARNING]
> Python's built-in server doesn't support SPA fallback. Direct navigation to tool URLs will 404. Use it only for quick testing from the homepage.
</details>

## MCP Server 🤖

Zakmes includes an [MCP](https://modelcontextprotocol.io/) (Model Context Protocol) server that exposes every tool to AI assistants. The same pure Rust functions that power the website are callable programmatically — no browser needed.

### What This Means

Instead of opening a browser, navigating to a tool, pasting input, and copying output, you can ask your AI assistant:

> _"Encode this string to Base64"_
> _"Generate 5 UUIDs"_
> _"What's the SHA-256 hash of this file?"_
> _"Format this JSON"_

And the AI calls the Zakmes MCP tool directly, getting the result in milliseconds.

### Building the MCP Server

```bash
cargo build --release --features mcp --bin zakmes-mcp
```

### Running It

```bash
# List all available tools
./target/release/zakmes-mcp --list

# Start the MCP server (stdio transport)
./target/release/zakmes-mcp
```

### Configuration

<details>
<summary><strong>Claude Desktop</strong></summary>

Add to your `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "zakmes": {
      "command": "/path/to/zakmes-mcp"
    }
  }
}
```
</details>

<details>
<summary><strong>Cursor</strong></summary>

Add to your MCP configuration:

```json
{
  "zakmes": {
    "command": "/path/to/zakmes-mcp"
  }
}
```
</details>

The MCP server runs locally on your machine. Like the website, no data leaves your device.

## Adding a Tool ✏️

Adding a new tool is designed to be the easiest possible contribution. One file of real logic, three lines of registration.

### Step 1: Create the Tool File

Create a new file in `src/tools/`. Here's the complete template — copy an existing tool and modify it:

```rust
// src/tools/my_tool.rs

use leptos::*;
use crate::components::*;
use crate::hooks::*;
use crate::registry::*;

/// Metadata — drives the homepage card, routing, search, and MCP registration.
pub const META: ToolMeta = ToolMeta {
    id: "my-tool",                    // URL slug: /category/my-tool
    name: "My New Tool",              // Display name on card and page
    description: "What it does",      // One-liner shown on homepage card
    icon: "🔧",                       // Emoji shown on card
    category: Category::Encoding,     // Which category section
    keywords: &["search", "terms"],   // Additional search keywords
};

/// Pure logic — no UI, no framework, no browser.
/// This function is reused by the MCP server.
pub fn process(input: &str) -> String {
    input.to_uppercase() // replace with your logic
}

/// UI component — calls the pure logic reactively.
#[component]
pub fn MyTool() -> impl IntoView {
    // State: reads from URL params first, then localStorage, then default
    let (input, set_input) = use_local_storage("my-tool:input", String::new());
    use_query_param("input", set_input.clone());

    // Reactive output: recomputes whenever input changes
    let output = move || {
        let text = input();
        if text.is_empty() {
            return String::new();
        }
        process(&text)
    };

    view! {
        <ToolLayout meta=META>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <InputArea
                    value=input
                    on_change=set_input
                    placeholder="Type or paste here..."
                />
                <OutputArea value=Signal::derive(output)>
                    <CopyButton value=Signal::derive(output) />
                </OutputArea>
            </div>
        </ToolLayout>
    }
}
```

### Step 2: Register It

Three lines across two files:

**In `src/tools/mod.rs`** — add the module:
```rust
pub mod my_tool;
```

**In `src/registry.rs`** — add the metadata to the tool list:
```rust
pub fn all_tools() -> Vec<&'static ToolMeta> {
    vec![
        // ...existing tools...
        &crate::tools::my_tool::META,  // ← add this line
    ]
}
```

**In `src/app.rs`** — add the route:
```rust
<Route path="/encoding/my-tool" view=MyTool />
```

### Step 3: Done

Run `trunk serve`. Your tool is live at `/encoding/my-tool`. It automatically appears on the homepage, in the correct category section, and in search results. If you added a `process()` function, the MCP server picks it up too.

### Available UI Components

Every tool gets these building blocks. Don't reinvent them:

| Component | What It Does |
|-----------|-------------|
| `<ToolLayout meta=META>` | Page wrapper with tool name, description, back button, and share button. Wrap your entire tool in this. |
| `<InputArea value on_change placeholder>` | Styled monospace textarea. Auto-grows. Consistent focus ring and border. |
| `<OutputArea value>` | Read-only output panel. Accepts children for action buttons. |
| `<CopyButton value>` | Copies value to clipboard. Shows "Copied ✓" for 2 seconds, then reverts to "Copy". |
| `<ShareButton>` | Encodes current tool state into URL query params. Copies shareable link to clipboard. |
| `<PillToggle options value on_change>` | Row of toggle buttons for mode switching (encode/decode, format/minify). |
| `<FileDropZone on_file>` | Drag-and-drop zone with click-to-browse fallback. Returns file as raw bytes. |
| `<DownloadButton data filename mime_type>` | Triggers a browser download from in-memory bytes. |
| `<ErrorBanner message>` | Inline error display with warning styling. |

### If Your Tool Needs a New Dependency

If the tool requires a crate not already in `Cargo.toml`, open an issue first. Small, focused crates are usually fine. Large crates (anything that adds >200 KB to the WASM binary) should be discussed — they may need to go behind a feature flag.

## Feature Flags 🧩

Tool categories can be enabled or disabled at compile time using Cargo feature flags. The public site at [zakmes.hypho.dev](https://zakmes.hypho.dev) ships with everything. Self-hosters can slim it down.

| Feature | Tools Included | Heavy Dependencies |
|---------|---------------|--------------------|
| `text` | Diff Viewer, Text Analyzer, Markdown Preview | `similar`, `pulldown-cmark` |
| `data` | JSON Viewer, Data Converter, UUID Generator, Hash Generator | `serde_yaml`, `toml`, `csv`, `uuid`, `sha2`, `blake3` |
| `encoding` | Base64 Codec, URL Encoder, JWT Decoder | `base64`, `urlencoding`, `jsonwebtoken` |
| `web` | Regex Tester, Color Converter, Lorem Generator | `regex`, `palette`, `lipsum` |
| `media` | Image Converter, QR Generator | `image`, `qrcode` |
| `all` | Everything above (default) | All of the above |

```bash
# Build everything (default)
trunk build --release

# Build only specific categories
trunk build --release --no-default-features --features text,data

# Build only encoding tools
trunk build --release --no-default-features --features encoding
```

When a category feature is disabled, its tools are excluded from compilation entirely — they don't exist in the WASM binary, don't appear on the homepage, don't get routes, and add zero weight. The UI adapts automatically because it renders from the registry, and the registry entries are gated with `#[cfg(feature = "...")]`.

> [!NOTE]
> The `text`, `data`, `encoding`, and `web` categories are lightweight. Their dependencies add minimal binary size. Feature flags are most useful for the `media` category (which includes the `image` crate) and future categories like `video` (which will include FFmpeg.wasm).

## Architecture 🏗️

### Web UI

```
┌───────────────────────────────────────────────────────┐
│                      Browser                          │
│                                                       │
│  ┌─────────────┐                                      │
│  │ index.html  │     ┌──────────────────────────────┐ │
│  │ (~2 KB)     │────▶│     zakmes_bg.wasm           │ │
│  └─────────────┘     │                              │ │
│                      │  ┌────────────────────────┐  │ │
│  ┌─────────────┐     │  │  Leptos CSR Framework  │  │ │
│  │ output.css  │     │  │  ├─ Router             │  │ │
│  │ (Tailwind)  │     │  │  ├─ Components         │  │ │
│  └─────────────┘     │  │  └─ Reactive signals   │  │ │
│                      │  └────────────────────────┘  │ │
│                      │  ┌────────────────────────┐  │ │
│                      │  │  Tool logic (pure Rust)│  │ │
│                      │  │  ├─ base64::encode()   │  │ │
│                      │  │  ├─ hash::sha256()     │  │ │
│                      │  │  ├─ json::format()     │  │ │
│                      │  │  └─ ...15 tools        │  │ │
│                      │  └────────────────────────┘  │ │
│                      │  ┌────────────────────────┐  │ │
│                      │  │  Persistence           │  │ │
│                      │  │  ├─ localStorage r/w   │  │ │
│                      │  │  └─ URL param r/w      │  │ │
│                      │  └────────────────────────┘  │ │
│                      └──────────────────────────────┘ │
│                                                       │
│  No server. No API calls. No network after load.      │
└───────────────────────────────────────────────────────┘
```

### MCP Server

```
┌───────────────────────────────────────────────────────┐
│                  User's Machine                       │
│                                                       │
│  ┌──────────────────┐     ┌────────────────────────┐  │
│  │  AI Assistant    │     │  zakmes-mcp binary     │  │
│  │  (Claude, etc.)  │◄───▶│                        │  │
│  └──────────────────┘     │  Same tool functions:  │  │
│         stdio             │  ├─ base64::encode()   │  │
│                           │  ├─ hash::sha256()     │  │
│                           │  ├─ json::format()     │  │
│                           │  └─ ...                │  │
│                           │                        │  │
│                           │  Registry (ToolMeta)   │  │
│                           │  → MCP tool defs       │  │
│                           └────────────────────────┘  │
│                                                       │
│  Same pure Rust functions. Different interface.       │
│  No network. Runs locally.                            │
└───────────────────────────────────────────────────────┘
```

Two frontends, one set of Rust functions. The web UI wraps them in reactive Leptos components. The MCP server wraps them in MCP tool definitions. Adding a tool to `src/tools/` with a `process()` function and a `META` constant makes it available in both interfaces.

### Data Flow

```
User input
  │
  ├─ URL has query params? → Use those (shareable link)
  │     │
  │     └─ Write to localStorage (so it persists after URL is cleared)
  │
  └─ No query params? → Read from localStorage
        │
        └─ Nothing in localStorage? → Use default (empty)
              │
              ▼
        Tool input signal
              │
              ▼
        Pure Rust function (encode, decode, hash, diff, etc.)
              │
              ▼
        Tool output signal → rendered in OutputArea
```

## Caveats & Limits ⚠️

### By Design (will never be added)

- **No server-side tools** — Speed tests, DNS lookups, WHOIS, port scanning, traceroute, and anything else that requires a server will never be in Zakmes. If it can't run in a browser tab, it doesn't belong here.
- **No accounts** — There is nowhere to sign in. State lives in `localStorage` and shareable URLs. Clear your browser data and it's gone.
- **No tracking** — No analytics, no telemetry, no cookies, no fingerprinting. The site doesn't know you exist.

### Technical Limits

| What | Limit | Why |
|------|-------|-----|
| Maximum file size | ~2 GB | Files are read entirely into WASM memory. Browser tabs have limited address space. |
| Large image processing | 50+ megapixels may hang | Image decoding/encoding allocates significant heap memory. |
| Regex flavor | No lookahead/lookbehind | Rust's `regex` crate guarantees linear-time matching, which means no PCRE features like `(?=...)` or `(?<=...)`. |
| JWT signature verification | Decode only | Can inspect header and payload but can't verify signatures without the secret key. |
| Text diff on huge files | 100+ MB may be slow | Both texts must fit in memory and the diff algorithm is O(n×m) worst case. |
| Multithreading | Not available | `SharedArrayBuffer` requires CORS headers that GitHub Pages doesn't set. All computation is single-threaded. |
| Initial page load | 1–3 seconds | The WASM binary must download and compile before anything renders. Subsequent visits are browser-cached. |
| Offline after first load | Works | Once WASM and assets are cached, everything works without internet. Full PWA support planned. |

### Future Video/Audio Tools (v0.5+)

When video tools are added via FFmpeg.wasm:

- 5–20x slower than native FFmpeg (no GPU acceleration in WASM)
- ~2 GB maximum input file size
- FFmpeg.wasm library is ~25 MB, lazy-loaded only when the video tool is opened
- Multithreaded mode has known issues on some Chromium versions
- Will show clear warnings about performance expectations in the UI

## Roadmap 🗺️

- [ ] **v0.1** — Project scaffold, homepage, first 3 tools (JSON Viewer, Base64 Codec, Diff Viewer), dark mode, shared components, deploy to GitHub Pages
- [ ] **v0.2** — Remaining 12 tools, feature flags, Docker image on GHCR, URL sharing, file upload components, CONTRIBUTING guide
- [ ] **v0.3** — MCP server binary, AI assistant integration docs
- [ ] **v0.4** — Time tools (timestamps, cron, timezones), Code tools (syntax highlighting, minifiers), PWA offline support
- [ ] **v0.5** — FFmpeg.wasm video/audio conversion, image resize/crop/EXIF, SVG optimizer
- [ ] **v1.0** — 50+ tools, accessibility audit, performance optimization, mobile polish, custom domain

## Tech Stack

| | |
|---|---|
| **Language** | [Rust](https://www.rust-lang.org/) |
| **UI Framework** | [Leptos](https://leptos.dev/) (CSR mode) |
| **Styling** | [TailwindCSS 4](https://tailwindcss.com/) |
| **Build Tool** | [Trunk](https://trunkrs.dev/) |
| **Compilation Target** | WebAssembly (`wasm32-unknown-unknown`) |
| **WASM Optimization** | [wasm-opt](https://github.com/WebAssembly/binaryen) |
| **CI/CD** | GitHub Actions |
| **Hosting** | GitHub Pages |
| **Container** | Docker + [Caddy](https://caddyserver.com/) |
| **AI Integration** | [Model Context Protocol](https://modelcontextprotocol.io/) (MCP) |

## Contributing

PRs welcome. Zakmes is designed so that adding a tool is the easiest possible contribution:

1. Create one file in `src/tools/` (copy any existing tool as a starting point)
2. Add one `pub mod` line to `src/tools/mod.rs`
3. Add one entry to `src/registry.rs`
4. Add one route to `src/app.rs`
5. Run `trunk serve` to test
6. Open a PR

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full guide, including code style, component usage, and how to add tools that need new dependencies.

If you're not sure whether a tool belongs in Zakmes, open an issue and ask. The general rule: if it can run client-side without a server and solves a real problem that developers encounter regularly, it probably belongs here.

## License

MIT. See [LICENSE](LICENSE).

---

Made with ☕ and Rust