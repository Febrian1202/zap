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
bash $T keys Tab j Enter    # send keys (tmux names: Enter Tab BTab Escape Up Down C-j), print the screen
bash $T wait "200 OK"       # poll up to 10 s for text; exits 1 if it never appears
bash $T screen              # print the screen again
bash $T colors              # same, with ANSI codes, for checking colours
bash $T clipboard           # print what `y` copied
bash $T stop                # close everything and delete the temporary data
```

`COLS=60 ROWS=15 bash $T start` opens a small terminal. Below 80x24 only the focused panel
is drawn, and below 60x15 only a message. 60x15 is the smallest size `start` can open.

Send `Escape` in its own `keys` call. Followed directly by another key, it reads as Alt.

## Keys

| Key | tmux name | Action |
|---|---|---|
| `Tab` / `Shift+Tab` | `Tab` / `BTab` | move focus: URL bar, Collection, Request tabs, tab content, Response |
| `Enter` | `Enter` | in Collection: open the selected request, without sending it |
| `Ctrl+J` | `C-j` | send the opened request, from any focus. `Enter` in the URL bar does the same |
| `Ctrl+S` | `C-s` | save. An unnamed request asks for a name first |
| `Ctrl+N` | `C-n` | new empty request |
| `Ctrl+E` | `C-e` | choose the environment |
| `Ctrl+T` | `C-t` | choose the method |
| `h` / `l` | `h` / `l` | change tab in Request or Response. On the first row of Auth: change the auth type |
| `Enter` | `Enter` | on the Request tabs: enter the tab content. In Auth: next field. In the table: name, value, next row. In the editor: new line, so leave it with `Tab` or `Shift+Tab` |
| `d` / `r` | `d` / `r` | in Collection: delete (then `y` confirms) or rename the selected request |
| `y` | `y` | outside text fields: copy the whole active Response tab |
| `Ctrl+D` | `C-d` | in the table: delete the row |
| `Esc` | `Escape` | close the popup, or stop waiting |
| `Ctrl+C` | `C-c` | quit |

A `*` after the request name marks unsaved edits. Opening another request, `Ctrl+N` and
`Ctrl+C` then ask first: `s` saves, `b` discards, `Esc` cancels.

Focus starts in the URL bar with an empty, unnamed request. Every letter typed there
goes into the URL, so press `Tab` before using `j`, `k`, `h` or `l`. To send `echo-get`: `keys C-e j Enter`
selects `dev`, `keys Tab` moves to Collection, where `echo-get` is selected
first, then `keys Enter C-j`. The focused panel has `>` before its title, and
the active tab is in brackets.

## Isolation

The script points both `HOME` and `ZAP_HOME` at `target/tui-check/home`. Launch
Zap through it, because running the binary directly reads and writes the user's
real `~/.zap/`. For one-off CLI commands:
`HOME="$PWD/target/tui-check/home" ./target/debug/zap list` (after `start`).

The script also puts stand-ins for `wl-copy`, `xclip`, `xsel` and `pbcopy` first in
`PATH`. They write to a file that `clipboard` prints, so `y` never touches the user's
clipboard. To see the missing-tool message, start with a `PATH` that has none of them:
`CLIPBOARD_PATH=/nonexistent bash $T start`.

## Fixtures

Environment `dev` defines `host` and `token`; press `Ctrl+E` to select it. Requests
that use `{{host}}` fail until it is selected, which is also the error-state test.

| Request | Shows |
|---|---|
| `echo-get` | JSON echo of method, path, headers and body, with `{{token}}` in a header |
| `echo-post` | the same, with `{{token}}` in the body |
| `slow` | 3 s response, for the loading state |
| `long` | 200 numbered lines plus one very wide line, for scrolling and wrapping |
| `error-500` | a 500 response |

The list is sorted by name: `echo-get`, `echo-post`, `error-500`, `long`, `slow`.

## Speed

`python3 scripts/measure.py` builds the release binary and measures startup, key response,
scrolling and memory against the limits in the roadmap. It takes about 10 seconds and exits
with 1 if a limit is exceeded. Run it when a change could affect drawing or startup, with
nothing else heavy running.

## What to check

1. The changed behaviour, on screen.
2. The states it can meet: no response yet, loading, error, long content.
3. 80x24, 120x34 and a small terminal (60x15) if layout changed.
4. Quit with `Ctrl+C` (then `b` if there are unsaved edits): the screen shows `zap exit: 0`. Another code or a panic message is a failure.

Report the screen text you saw for each check. If `tmux` cannot run in your
sandbox, say the TUI was not verified and list the keys for the user to try.
Finish with `stop`.
