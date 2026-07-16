# Zap Agent Instructions

## Architecture & Project Goals
- **Zap** is a lightweight HTTP client built in Rust, aimed at terminal users (TUI alternative to Postman).
- **Core Principle:** Separate core logic (HTTP requests, storage) from the UI layer. Build and test logic independently before wrapping it in a TUI.
- **Async:** Use `reqwest::blocking` intentionally to avoid async complexity. **DO NOT introduce `async`/`await` or Tokio.**
- **Tech Stack:** `reqwest::blocking` for HTTP, `serde`/`serde_json` for serialization, `clap` (transitional for CLI testing), and soon `ratatui` + `crossterm` for the TUI.
- **Data Storage:** User data (requests, environments) MUST go in `~/.zap/*.json`. Use the `dirs` crate to resolve the home directory cross-platform.
- **No Abstractions (YAGNI):** Write straightforward, procedural code. Do not build traits, generics, extensible middleware, or custom widget engines for "future use".

## Directory Structure
- **Phase 0-2 (Current State):** Keep it flat. Place all code directly in `src/` (e.g., `src/request.rs`, `src/response.rs`). Do NOT create a `ui/` folder yet.
- **Phase 3+ (TUI Integration):** Move logic to `src/core/` and UI to `src/ui/`.
  - **Strict Boundary:** `src/core/` MUST NOT import `ratatui` or `crossterm`. The core logic must have no concept of a screen or keyboard. `src/ui/` may call `src/core/`.
- **Git:** Commit `Cargo.lock` to source control (binary crate convention).

## Constraints & Non-Goals
Do NOT attempt to implement these features:
- Async runtime / concurrency
- Mouse support in TUI
- Complex theming / custom color schemes
- Plugin systems, cloud sync, or collaboration features
- GraphQL, WebSocket, or gRPC support
- Automated Auth flows (OAuth2, etc.)

## Required Reading
- `docs/zap-prd-roadmap.md`: The strict source of truth for features and constraints. Always check the current phase before implementing anything or proposing features.
- `docs/zap-folder-structure.md`: Rules for when and how to expand the file structure.

## Verification
- Run tests: `cargo test`
- Core logic MUST be testable via `cargo test` without running the TUI.