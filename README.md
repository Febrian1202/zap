# Zap

Zap is an HTTP client for the terminal. You edit a request, send it, and read the response on one screen, and your saved requests stay in plain JSON files on your own machine. There is no account and no cloud sync.

I started it to learn Rust by building something I would use every day, because Postman kept eating memory just to send a few requests. It is still young, so expect changes.

![Zap with a saved login request open and its JSON response below](docs/images/zap.png)

The interface text and messages are in Indonesian. The [key list](#keys) below explains every action in English.

## Install

You need Rust 1.88 or newer and a C compiler. Development and CI use Rust 1.100.1 on Linux.

```bash
git clone https://github.com/Febrian1202/zap.git
cd zap
cargo install --path . --locked
```

This puts `zap` in `~/.cargo/bin`.

To copy responses to the clipboard on Linux, install `wl-clipboard` on Wayland, or `xclip` or `xsel` on X11. macOS and Windows use their built-in `pbcopy` and `clip`, but I have not tested those two yet.

## Send your first request

Run `zap` to open the full screen. The cursor starts in the URL bar:

1. Type `https://jsonplaceholder.typicode.com/todos/1` and press `Enter`.
2. The response appears in the lower panel. Press `Shift+Tab` to move there and scroll with `j` and `k`.
3. Press `Ctrl+S`, type a name, and press `Enter` to save the request.
4. Press `Ctrl+C` to quit.

## Use it from the command line

`req` sends a request without opening the full screen:

```bash
zap req GET https://jsonplaceholder.typicode.com/todos/1
```

Add headers with `-H` (as many as you need) and a body with `-d`:

```bash
zap req POST https://jsonplaceholder.typicode.com/posts \
  -H "Content-Type: application/json" \
  -d '{"title": "hello"}'
```

`save` stores the last request you sent with `req`. If the name is already taken, it replaces that request:

```bash
zap save create-post
```

`list` shows what you have saved, and `run` sends a saved request again:

```bash
zap list
zap run create-post
```

The full screen and the command line share the same saved requests.

## Environments and variables

Put values that change between servers, along with your secrets, in `~/.zap/environment.json`. Zap reads this file but has no screen for editing it, so create it yourself:

```json
[
  {
    "name": "dev",
    "vars": {
      "host": "https://jsonplaceholder.typicode.com",
      "token": "secret-token"
    }
  }
]
```

Then write `{{name}}` in the URL, headers, query, body, or auth fields, and choose the environment with `-e`:

```bash
zap req GET '{{host}}/todos/1' -H 'Authorization: Bearer {{token}}' -e dev
zap save todo
zap run todo -e dev
```

In the full screen, press `Ctrl+E` to choose the environment. If a variable is missing, Zap names it and does not send the request.

## Keys

These work from every part of the screen:

| Key | Action |
|---|---|
| `Ctrl+J` | Send the request on screen, saved or not |
| `Ctrl+S` | Save |
| `Ctrl+N` | New request |
| `Ctrl+T` | Choose the method |
| `Ctrl+E` | Choose the environment |
| `Tab` / `Shift+Tab` | Next or previous part of the screen |
| `Esc` | Stop waiting for a response |
| `Ctrl+C` | Quit |

These depend on where you are:

| Where | Key | Action |
|---|---|---|
| URL bar | `Enter` | Send |
| Collection | `j` / `k` or `Down` / `Up` | Select a request |
| Collection | `Enter` | Open the selected request |
| Collection | `d` | Delete it, after you confirm with `y` |
| Collection | `r` | Rename it |
| Request tabs | `h` / `l` or `Left` / `Right` | Switch between Headers, Body, Query, and Auth |
| Request tabs | `Enter` | Go into the open tab |
| Headers and Query | `Enter` | Next cell |
| Headers and Query | `Ctrl+D` | Delete the row |
| Auth, first row | `h` / `l` or `Left` / `Right` | Choose no auth, Basic, or Bearer |
| Response | `j` / `k` or `Down` / `Up` | Scroll |
| Response | `h` / `l` or `Left` / `Right` | Switch between Body and Headers |
| Collection, Request tabs, or Response | `y` | Copy the whole open response tab |

In popups, `Enter` accepts, `Esc` cancels, and lists move with `j` and `k`.

A `*` after the request name means it has unsaved changes. Before Zap discards them, it asks: `s` saves, `b` discards, and `Esc` cancels.

Zap needs a terminal of at least 60x15. Below 80x24 it shows one panel at a time, and `Tab` moves between them.

## Where your data lives

Zap keeps three files in `~/.zap/`:

| File | Contents |
|---|---|
| `request.json` | Saved requests |
| `environment.json` | Environments and their variables |
| `history.json` | The last request sent with `zap req` |

Set `ZAP_HOME` to use another folder:

```bash
ZAP_HOME=./api-requests zap list
```

All three are plain text, and that includes any token or password you type into them. Keep secrets in `environment.json` and refer to them as `{{token}}`, so they stay out of `request.json`. On Linux and macOS, `chmod 600 ~/.zap/*.json` keeps other users on the machine from reading them, and Zap preserves those permissions when it saves.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`python3 scripts/measure.py` measures startup time, key response, scrolling, and memory on the release build. The plans and tickets in `docs/` are in Indonesian.
