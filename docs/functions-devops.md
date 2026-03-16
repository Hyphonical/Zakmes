# DevOps Tool Functions

## `src/tools/devops/chmod_calculator.rs`

- `parse_octal(input) -> Option<u16>`
  - Validates/decodes octal permission values up to `0o777`.
- `symbolic_string(perms) -> String`
  - Converts bitmask to symbolic `rwxr-xr-x` style output.
- `octal_digit(perms, group) -> u16`
  - Returns a single owner/group/other octal digit.
- `describe(perms) -> String`
  - Human-readable permission explanation.
- `ChmodCalculator()`
  - Matrix UI for permission toggling, presets, and command output.

## `src/tools/devops/docker_compose.rs`

Tokenizer/parsing core:

- `normalize_continuations(input) -> String`
  - Joins shell continuation lines (`\` + newline).
- `tokenize(input) -> Vec<String>`
  - Shell-like tokenizer with quote/escape handling.
- `parse_run(input) -> Result<DockerRunConfig, String>`
  - Parses `docker run` style commands to structured config.
- `parse_long(...)`, `parse_short(...)`
  - Long/short flag handlers into `DockerRunConfig`.

Run -> Compose path:

- `run_to_compose(input) -> Result<String, String>`
  - Top-level composerize transform.
- `resolve_mounts(cfg)`
  - Normalizes mount/volume semantics.
- `emit_compose(cfg) -> String`
  - Emits Compose YAML text.

Compose -> Run path:

- `compose_to_run(yaml) -> Result<String, String>`
  - Top-level reverse transform.
- `svc_to_run(name, svc) -> Result<String, String>`
  - Service-level command emitter.

Formatting/extraction helpers (major):

- `extract_ports`, `extract_volumes`, `extract_str_list`
- `str_or_list`, `scalar_to_string`
- `fmt_run(parts)`
- `sanitize_svc_name(name)`

UI:

- `DockerCompose()`
  - Two-way conversion interface for command and YAML workflows.

## Metadata Constant

Both DevOps modules define `META: ToolMeta` and are listed in `src/registry.rs`.
