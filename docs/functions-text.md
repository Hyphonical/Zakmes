# Text Tool Functions

## `src/tools/text/text_analyzer.rs`

- `analyze(input: &str) -> TextStats`
  - Computes character, word, line, sentence, and byte counts.
- `TextAnalyzer()`
  - UI wrapper that binds `use_tool_state` input and renders stat cards.

## `src/tools/text/case_converter.rs`

Major transform helpers:

- `to_upper`, `to_lower`, `to_title`, `to_sentence`
- `to_words` (tokenizer used by multi-style transforms)
- `to_camel`, `to_pascal`, `to_snake`, `to_kebab`, `to_constant`, `to_dot`
- `CaseConverter()`
  - Tool UI that selects transform modes and displays output.

## `src/tools/text/diff_viewer.rs`

- `compute_diff(old, new) -> Vec<DiffLine>`
  - Line-level diff via `similar::TextDiff`.
- `diff_stats(lines) -> (added, removed, unchanged)`
  - Summary metrics for rendered diff.
- `read_text_file(file, setter, toast)`
  - Browser `FileReader` text loading into reactive state.
- `blob_url`, `guess_mime`
  - Local helpers for image mode previews.
- `DiffViewer()`
  - Main component supporting text and image compare modes.

## `src/tools/text/lorem_generator.rs`

- `generate_paragraphs(count)`
  - Builds multi-paragraph lorem output.
- `generate_sentences(count)`
  - Constructs sentence-level lorem with capitalization/punctuation normalization.
- `generate_words(count)`
  - Generates fixed word count.
- `LoremGenerator()`
  - UI for mode/count selection and output copy.

## `src/tools/text/markdown_preview.rs`

- `render_markdown(input) -> String`
  - Converts Markdown to HTML using Comrak with GFM extensions.
  - Unsafe raw HTML rendering is disabled.
- `MarkdownPreview()`
  - Editor + live preview panel.

## `src/tools/text/regex_tester.rs`

- `RegexTester()`
  - Compiles pattern, evaluates matches, and reports compile/runtime match state.
  - Uses `regex::Regex` and displays all matches.

## `src/tools/text/string_escape.rs`

- `StringEscape()`
  - Supports escape/unescape modes for JSON, HTML, and URL contexts.
  - JSON mode leverages serde JSON string escaping rules.

## Metadata Constant

Every text module includes `META: ToolMeta` used by catalog/search/routing metadata.
