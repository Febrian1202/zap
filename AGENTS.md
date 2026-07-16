# OpenCode Agents Instructions

This file contains high-signal guidelines to help OpenCode agents navigate the Zap repository effectively.

## Architecture & Project Goals
- **Zap** is a lightweight HTTP client built in Rust, aimed at terminal users (TUI alternative to Postman).
- **Core Principle:** Separate core logic (requests, storage) from the UI layer. Build and test logic independently before wrapping it in a TUI.
- **Async:** Use `reqwest::blocking` intentionally to avoid async complexity. **DO NOT introduce `async`/`await` or Tokio.**

## Tech Stack
- **HTTP Client:** `reqwest` (blocking)
- **Serialization:** `serde`, `serde_json`
- **CLI/Arguments:** `clap` (transitional)
- **TUI Framework (Upcoming):** `ratatui` + `crossterm`
- **Errors:** `thiserror`
- **Path Resolution:** `dirs` (for `~/.zap/`)
- **Dev/Testing:** `tempfile`

## Directory Structure
- **Phase 0-2 (Current State):** Keep it flat in `src/` (e.g., `src/request.rs`, `src/response.rs`). Do NOT create a `ui/` folder yet.
- **Phase 3+ (TUI Integration):** Move logic to `src/core/` and UI to `src/ui/`.
  - **Strict Boundary:** `src/core/` MUST NOT import `ratatui` or `crossterm`. The UI layer may call the core layer, never the reverse.

## Coding Standards & Rust Practices
- **No panics:** DO NOT use `.unwrap()` or `.expect()` in production code (`core/` or `ui/`). Use `thiserror` for propagating `ZapError` (in `src/error.rs`).
- **Ownership:** Use `&str` for function parameters and `String` for struct fields.
- **Structs:** Add `#[derive(Debug)]` to all structs by default.
- **YAGNI (Traits):** Do not create abstract traits before having 2+ concrete implementations.

## Verification & Testing Workflow
- **Formatting & Linting:** You MUST run `cargo fmt` and `cargo clippy -- -D warnings` before considering a task done.
- **Unit Tests:** Every public function in `core/` MUST have at least one unit test in the same file using `#[cfg(test)] mod tests`. Do NOT unit test `ui/` code.
- **Integration Tests:** Tests modifying the filesystem MUST use `tempfile` and override the `ZAP_HOME` environment variable. NEVER touch the user's real `~/.zap/` directory during tests.
- **Network Tests:** Tests making real HTTP requests must be marked with `#[ignore]`. Run them manually with `cargo test -- --ignored`.

## Important Constraints (Non-Goals)
Do NOT attempt to implement: Async runtime/concurrency, TUI mouse support, complex theming, plugin systems, GraphQL/WebSocket/gRPC, or automated auth flows.

## Required Reading
- `docs/zap-prd-roadmap.md`: The single source of truth for the project roadmap, features, and non-goals. Refer to this before proposing new features.
- `docs/zap-folder-structure.md`: Rules for when and how to expand the file structure.
- `docs/zap-development-rules.md`: Strict rules for testing, linting, and coding conventions.