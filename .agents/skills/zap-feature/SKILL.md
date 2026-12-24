---
name: zap-feature
description: Use when adding, changing, or planning a feature in Zap, starting a roadmap phase, or fixing a bug that changes behaviour in src/core/ or src/ui/. Covers the scope gate, core-before-UI order, storage-test safety, and the definition of done.
---

# Zap feature work

## 1. Scope gate

Read the Non-Goals and the relevant phase in `docs/zap-prd-roadmap.md`.

- The request is a non-goal: say which one and ask before writing code.
- It belongs to a later phase or needs a new crate: say so, and name the simplest version that avoids it.
- Otherwise continue. Pick one goal; note other problems you find instead of fixing them along the way.

Done when you can name the phase the work belongs to, or the user has approved the exception.

## 2. Core first

Put anything that works without a screen in `src/core/`: parsing, storage,
requests, conversions. Write its tests in the same file, one normal case and at
least one error case, and get them passing before touching `src/ui/`.

Errors return `Result<_, ZapError>`. Where nearby code still panics or returns
an empty default on failure, new code follows `docs/zap-development-rules.md`,
not its neighbours.

### Storage tests: check the override first

The rules require tests to redirect storage with `ZAP_HOME`. Confirm the code
honours it:

```bash
grep -rn 'ZAP_HOME' src/
```

No match means setting it does nothing and the test would write to the user's
real `~/.zap/`. In that case make the storage path overridable first, as its own
change, or test a function that takes the path as an argument.

Prefer the path argument in unit tests anyway: tests run in parallel threads and
share environment variables, and `std::env::set_var` is `unsafe` in edition 2024.
Files in `tests/` can only import Zap if `src/lib.rs` exists.

## 3. UI

`src/ui/` holds state, key handling and drawing, and calls core. Requests block,
so send them from a worker thread and return the result over the channel, as the
event loop already does. Show errors as readable text in the panel.

Verify with the `zap-tui-check` skill
(`.agents/skills/zap-tui-check/SKILL.md`).

## 4. Done

All of these, run after the last edit:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- New public functions in `core/` have a `///` comment and a test.
- `src/core/` imports nothing from `ratatui`, `crossterm` or `crate::ui`.
- If keys or commands changed, `README.md` matches.
- If a command failed or a check was skipped, the report says so.

Leave the work uncommitted unless the user asked for a commit.
