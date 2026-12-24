---
name: zap-tui-check
description: Use when a change touches Zap's TUI (src/ui/) or anything it displays, when reproducing a TUI bug, or when asked to run, try, or screenshot Zap. Drives the real binary in tmux against a local stub server, isolated from the user's ~/.zap.
---

# Zap TUI check

UI code has no unit tests in this project, so a UI change is verified by driving
the real app and reading the screen. `scripts/tui.sh` (next to this file) does
that from any shell. It needs `tmux` and `python3`.

Run it from the repository root:

```bash
T=.agents/skills/zap-tui-check/scripts/tui.sh
bash $T start               # build, start stub server, open Zap, print the screen
bash $T keys j Enter        # send keys (tmux names: Enter Tab Escape Up Down), print the screen
bash $T wait "200 OK"       # poll up to 10 s for text; exits 1 if it never appears
bash $T screen              # print the screen again
bash $T colors              # same, with ANSI codes: panel focus shows only as border colour
bash $T stop                # close everything and delete the temporary data
```

`COLS=60 ROWS=15 bash $T start` opens a small terminal.

## Isolation

The script points both `HOME` and `ZAP_HOME` at `target/tui-check/home`. Launch
Zap through it, because running the binary directly reads and writes the user's
real `~/.zap/`. For one-off CLI commands:
`HOME="$PWD/target/tui-check/home" ./target/debug/zap list` (after `start`).

## Fixtures

Environment `dev` defines `host` and `token`; press `e` to select it. Requests
that use `{{host}}` fail until it is selected, which is also the error-state test.

| Request | Shows |
|---|---|
| `echo-get` | JSON echo of method, path, headers and body, with `{{token}}` in a header |
| `echo-post` | the same, with `{{token}}` in the body |
| `slow` | 3 s response, for the loading state |
| `long` | 200 numbered lines plus one very wide line, for scrolling and wrapping |
| `error-500` | a 500 response |

The list order may differ between launches. Read the screen to find the
selected row (`>>`) before pressing Enter.

## What to check

1. The changed behaviour, on screen.
2. The states it can meet: no response yet, loading, error, long content.
3. A small terminal (60x15) if layout changed.
4. Quit with `q`: the screen shows `zap exit: 0`. Another code or a panic message is a failure.

Report the screen text you saw for each check. If `tmux` cannot run in your
sandbox, say the TUI was not verified and list the keys for the user to try.
Finish with `stop`.
