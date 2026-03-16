# Zakmes Documentation

This directory documents major functions and modules in the current codebase.

## Contents

- [Core modules and shared runtime](./functions-core.md)
- [Text tool functions](./functions-text.md)
- [Data tool functions](./functions-data.md)
- [Encoding tool functions](./functions-encoding.md)
- [Web + Time tool functions](./functions-web-time.md)
- [Media tool functions](./functions-media.md)
- [DevOps tool functions](./functions-devops.md)

## Scope

The pages in this folder prioritize high-value functions that define behavior, data flow, conversion logic, parsing, and UI orchestration.

Conventions used in docs:

- Component functions are marked as UI entry points.
- Pure helper functions are listed where they materially affect output.
- Route and metadata behavior is described from `src/app.rs` and `src/registry.rs`.
