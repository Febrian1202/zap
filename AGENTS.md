# Agent Instructions

This file contains high-signal guidelines to help coding agents navigate the Zap repository effectively.

## Architecture & Project Goals
- **Zap** is a lightweight HTTP client built in Rust, aimed at terminal users (TUI alternative to Postman).
- **Core Principle:** Separate core logic (requests, storage) from the UI layer. Build and test logic independently before wrapping it in a TUI.
- **Async:** Use `reqwest::blocking` intentionally to avoid async complexity. **DO NOT introduce `async`/`await` or Tokio.**

## Tech Stack
- **HTTP Client:** `reqwest` (blocking)
- **Serialization:** `serde`, `serde_json`
- **CLI/Arguments:** `clap` (`zap req`, `save`, `list`, `run`; no subcommand opens the TUI)
- **TUI Framework:** `ratatui` + `crossterm`
- **Errors:** `thiserror`
- **Path Resolution:** `dirs` (for `~/.zap/`)
- **Dev/Testing:** `tempfile`

## Directory Structure
Roadmap phases 0-6 are implemented. Phase 7 is building a Posting-style workspace step by step. Remaining work is in `docs/tickets/`, and the target screens are in `docs/wireframes/`.
- `src/core/`: requests, responses, storage, environments, JSON checks, `ZapError`.
- `src/ui/`: app state (`app.rs`), worker threads and messages (`event.rs`), event loop and keys (`mod.rs`), drawing (`view.rs`), text field (`input.rs`), name/value table (`pairs.rs`), body editor (`body.rs`, on `ratatui-textarea`), auth fields (`auth.rs`), and line wrapping (`wrap.rs`).
- `src/cli.rs`, `src/main.rs`: command-line arguments and entry point.
- `scripts/measure.py`: measures the release build against the speed and memory limits in the roadmap.
- **Strict Boundary:** `src/core/` MUST NOT import `ratatui` or `crossterm`. The UI layer may call the core layer, never the reverse.

## Coding Standards & Rust Practices
- **No panics:** DO NOT use `.unwrap()` or `.expect()` in production code (`core/` or `ui/`). Use `thiserror` for propagating `ZapError` (in `src/core/error.rs`).
- **Ownership:** Use `&str` for function parameters and `String` for struct fields.
- **Structs:** Add `#[derive(Debug)]` to all structs by default.
- **YAGNI (Traits):** Do not create abstract traits before having 2+ concrete implementations.

## Verification & Testing Workflow
- **Formatting & Linting:** You MUST run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before considering a task done.
- **Unit Tests:** Every public function in `core/` MUST have at least one unit test in the same file using `#[cfg(test)] mod tests`. Do NOT unit test `ui/` code.
- **Integration Tests:** Tests modifying the filesystem MUST use `tempfile` and override the `ZAP_HOME` environment variable. NEVER touch the user's real `~/.zap/` directory during tests.
- **Network Tests:** Tests making real HTTP requests must be marked with `#[ignore]`. Run them manually with `cargo test -- --ignored`.

## Important Constraints (Non-Goals)
Do NOT attempt to implement: Async runtime/concurrency, TUI mouse support, complex theming, plugin systems, GraphQL/WebSocket/gRPC, or automated auth flows.

## Skills
Project skills live in `.agents/skills/<name>/SKILL.md`. If your harness does not load them automatically, open the file when its case applies:
- `.agents/skills/zap-feature/SKILL.md`: before adding, changing, or planning a feature.
- `.agents/skills/zap-tui-check/SKILL.md`: to run Zap or verify any change visible in the TUI.
- `.agents/skills/rust-best-practices/SKILL.md`: when writing or reviewing Rust. From `apollographql/skills` at `7bb6475`.
- `.agents/skills/ratatui-tui/SKILL.md`: when writing or reviewing code in `src/ui/`. From `blacktop/dotfiles` (`ai/skills/ratatui-tui`) at `53785ba`. It has no licence, so it is git-ignored and may be missing from a fresh clone.

The last two are general guides, and this project's rules win over them. In Zap:
- Use the synchronous event loop with worker threads and `std::sync::mpsc`, and skip their async and Tokio sections.
- Return `ZapError`, not `anyhow` or `color-eyre`.
- Wrap text with Ratatui's `Paragraph::wrap` before considering the `textwrap` crate.
- Do not copy their project templates into this repository.

`.claude/skills/` holds symlinks to the same folders for Claude Code. Edit only the files in `.agents/skills/`, and add a symlink for each new skill.

## Required Reading
- `docs/tickets/`: The remaining work, one file per ticket. Start a `ready-for-agent` ticket only when every ticket in its "Blocked by" line is `done`. When finished, tick its criteria and set its status to `done`.
- `docs/zap-prd-roadmap.md`: The single source of truth for the project roadmap, features, and non-goals. Refer to this before proposing new features.
- `docs/zap-folder-structure.md`: Rules for when and how to expand the file structure.
- `docs/zap-development-rules.md`: Strict rules for testing, linting, and coding conventions.