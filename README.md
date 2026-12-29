<a href="https://termos.ji-eeo.com/"><img src="site/logo.svg" alt="termos logo" width="96"></a>

# termos: a terminal OS

[![Latest release](https://img.shields.io/github/v/release/hugegene/termos)](https://github.com/hugegene/termos/releases/latest)
[![MIT license](https://img.shields.io/github/license/hugegene/termos)](LICENSE)
![Linux and macOS on Apple Silicon](https://img.shields.io/badge/runs%20on-Linux%20%C2%B7%20macOS%20%28Apple%20Silicon%29-4c157d)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-orange)
[![Videos on YouTube: the Jieeo channel](https://img.shields.io/badge/YouTube-Jieeo-ff0000?logo=youtube&logoColor=white)](https://www.youtube.com/@Jieeo000)
[![Videos on Facebook: the Jieeo Page](https://img.shields.io/badge/Facebook-Jieeo-0866ff?logo=facebook&logoColor=white)](https://www.facebook.com/jiee000)

**Drop all desktop apps, use `tos`.**

termos (`tos`), short for terminal OS, is a terminal workspace with a terminal file finder built in. It does the
jobs of your file manager, your file viewers and tmux: browse and preview files, find and copy what's in them,
keep sessions alive through reboots, and run AI coding agents side by side, all in one program. Its `tos chief` opens a Claude tab for each
pull request that needs you and for each task in your own queue.

<p align="center">
  <a href="https://www.youtube.com/shorts/ywo8SPe5G3o"><img src="docs/images/termos-reel-poster.jpg" width="360" alt="A video on YouTube, 54 seconds, with a voice-over: termos as the workspace for Claude Code. tos claude starts Claude Code, which writes a plan into a folder, plans; the plan opens in the docs pane beside it, where a few lines are selected and pasted back into Claude's prompt; tos finder opens the finder in a new tab, which goes into the folder, where the plan is previewed, and out again; the arrow moves down a web page, a video, a Word file, a spreadsheet, a PDF and a picture, each previewed; a slash filters the list by name; in a preview, a word is found and a PDF's pages are turned"></a>
  <br>
  <a href="https://www.youtube.com/shorts/ywo8SPe5G3o"><b>▶ Watch the video on YouTube</b></a> (54 seconds, with a voice-over)
</p>

```bash
curl -fsSL https://github.com/hugegene/termos/releases/latest/download/install.sh | sh
tos attach           # start a session, or go back to the one running
                     # then Ctrl+t, f opens the finder on the folder you're in
```

<details>
<summary><b>Watch the full tour</b> (a minute and a half, with every key shown)</summary>

![tos: attaching from a shell and opening a finder tab; tos claude in a new tab writing a plan into a folder, plans, which opens in the docs pane on the right; in the docs pane, / finds a word of the plan, v, j and y copy the lines of that step, and Ctrl+Shift+v pastes them into Claude's prompt; back in the finder, the arrow keys go into the folder, where the plan is previewed, rendered, and out again; then the finder previews a web page as formatted text, a video frame, a Word document, a spreadsheet and its second sheet, Markdown, a PDF's text and pages, a CSV as a grid with cells selected and copied, and a picture](docs/images/finder-demo.gif)

</details>

## Instead of…

| Instead of | In `tos` |
|---|---|
| Finder, Files or Explorer | `tos finder`: browse, filter, rename, copy a path, move to the trash, `o` opens in its app |
| A PDF reader | a PDF's text, or its pages as images, with zoom |
| An image viewer | real images in Ghostty, kitty, WezTerm, iTerm2 and xterm (with sixel) |
| A video player, for a look | its length, size and a frame; `o` plays it |
| A text editor, to read and copy | code, Markdown and HTML shown formatted: `/` finds a word, `v` selects lines, `y` copies them |
| Excel or Numbers, for a quick look | spreadsheets and CSV as tables, with a grid to select and copy cells |
| Word or PowerPoint, for reading | documents and slides shown as Markdown |
| tmux or zellij | tabs, splits and sessions that come back after a reboot, with zellij's keys (tmux's are opt-in) |

Some jobs still need the app: the finder shows files and doesn't change them. `o` opens a file in its app, and
`tos edit FILE` opens it in an editor in a new pane.

## Why termos?

termos began as zellij, yazi and a preview script glued together. It's now one program with one set of keys
(zellij's): the multiplexer and the finder share a session, so your tabs, splits and the finder's folder come
back after a reboot. Everything is scriptable through one command line, so extensions are plain programs in any
language.

## AI agents side by side

Run Claude Code, Codex or any other agent in a tab, and keep the finder open next to it. The files it writes
appear in the finder straight away, previewed: find a word in one, select a few lines and paste them back to
the agent. Sessions keep running when you close the
window, so an agent can work while you're away, and `tos` takes you back to it.

Start it as `tos claude` (or `tos codex`, `tos agy`, `tos agent`, `tos grok`, `tos gemini`), and each Markdown
file it writes in its folder, such as a plan, opens in a docs pane on the right of its tab, above the
repository's other Markdown files. `tos` also asks the agent to explain with diagrams and worked examples
([how](docs/cli.md#agents-and-the-docs-pane)).

## tos chief: Claude tabs for your pull requests and issues

`tos chief` hands work to Claude without you starting each session ([guide](docs/chief.md)). Its poller runs in a
tab of its own, watches two things, and opens a Claude tab for each piece of work it finds:

- **GitHub, every minute:** a pull request that needs you. Your review is requested, the author replied to your
  review, reviewers commented on your own pull request, or you were mentioned. Claude starts in your clone of the
  repository, and waits for you before posting or pushing.
- **A folder of issues, every 5 seconds:** one Markdown file for each task, written by you or by Claude, naming
  the folder to work in, and the issues to solve before it, if any. Issues for different folders are solved at
  the same time, and issues for the same folder one at a time: the next one starts when you close the tab.

<p align="center">
  <a href="https://www.youtube.com/shorts/DG4FdkNvbkk"><img src="docs/images/termos-chief-reel-poster.jpg" width="360" alt="A video on YouTube, 47 seconds, with a voice-over: tos chief start opens the poller's tab, where its log shows; a Claude started in ~/tos-issues is told two tasks and writes them down as issue files, one of which opens beside it; the poller opens a Claude tab for the first issue, where Claude solves it; closing that tab starts the next issue in a new tab; then a review is requested on pull request 2 and the poller opens the tab rev-2, where Claude reviews it and waits before posting"></a>
  <br>
  <a href="https://www.youtube.com/shorts/DG4FdkNvbkk"><b>▶ Watch the video on YouTube</b></a> (47 seconds, with a voice-over)
</p>

```bash
tos chief init     # writes ~/.config/termos/chief.env: set REPO_DIRS (your clones) and ISSUES_DIR (the issue folder)
tos chief start    # the poller, in a tab of the session you type it in
```

It comes with `tos`, and needs Python 3.9 or newer, the [GitHub CLI](https://cli.github.com) logged in, and
Claude Code.

## Install

```bash
curl -fsSL https://github.com/hugegene/termos/releases/latest/download/install.sh | sh
```

It installs `tos` for you alone, without sudo, on Linux (x86_64 or arm64) and on Macs with Apple Silicon.
Upgrade with `tos update`.

<details>
<summary><b>Details:</b> where it runs, what it changes, upgrading, optional programs</summary>

- **Where it runs:** Linux on x86_64 or arm64 with glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, RHEL 9+),
  and Macs with Apple Silicon.
- **Where it goes:** `~/.local/bin/tos`, without sudo. `TOS_INSTALL_DIR=<folder>` picks another folder, and
  `TOS_VERSION=0.2.0` a particular version. Run it again to upgrade.
- **PATH:** if that folder isn't on your `PATH`, it adds it to your shell's startup file, once. That's
  `~/.zshrc`, `~/.bashrc` (`~/.bash_profile` on macOS), fish's `conf.d/termos.fish`, else `~/.profile`.
  `TOS_NO_MODIFY_PATH=1` skips this and prints the line instead.
- **What it checks:** the download's SHA-256, and that `tos` runs, before it replaces anything.
- **Upgrading:** `tos update`. Each version lives in `~/.local/share/termos/versions/`, `~/.local/bin/tos`
  links to the current one, and the one before is kept. Sessions show a note in the status bar when a newer
  release is out (at most one check a day; `TOS_NO_UPDATE_CHECK=1` turns it off). A running session keeps the
  version that started it: `tos restart`, typed in one of its panes, ends it and brings it back in the same
  terminal on the new version, with its tabs and panes restored.
- **Optional programs:** Neovim (for `tos edit` and editing the scrollback; without it, nano), poppler (PDF),
  ffmpeg (video previews), rsvg-convert (SVG pictures, where ffmpeg can't draw them), mpv
  (playing videos) and gio or trash.
  `tos` names the package when one is missing.

</details>

## Sessions

```
 your terminal window              background (keeps running)
┌───────────────────┐  1 keys    ┌───────────────────────────────┐
│ tos (client)      │──────────▶ │ tos server, session "main"     │
│                   │ ◀──────────│  tab 1: shell │ shell          │
└───────────────────┘  2 screen  │  tab 2: finder                 │
                                 └───────────────────────────────┘
 close the window or detach: the server keeps your shells running; `tos` reconnects
```

Session commands are **zellij's**, with the same names, aliases and flags:

```bash
tos attach work           # or: tos a work, tos -s work; starts "work" if needed (-c is accepted)
tos attach -b work        # start it in the background without attaching
tos attach --forget work  # forget its saved layout and start fresh
tos attach -f work        # when restoring, run the commands that were running
tos list-sessions         # or: tos ls; -s names only, -r reversed
tos kill-session work     # or: tos k work; keeps the layout for next time
tos restart               # not zellij's: end this session and start it again, on the tos you typed
tos delete-session work   # or: tos d work; forgets the saved layout (-f also ends a running session)
tos kill-all-sessions     # or: tos ka; -y skips the question
tos delete-all-sessions   # or: tos da; -y skips the question, -f also ends and forgets running ones
```

Unlike zellij, plain `tos` returns to "main" instead of starting a new session with a random name.

**Sessions come back.** `tos kill`, Ctrl+q, a crash or a reboot keeps the session's layout: tabs, splits, names,
folders and finder state. Attaching again restores it. A command that was running is typed at the prompt
without Enter. Where `tos claude` was running, the conversation that tab had opens again by itself, and the
poller of `tos chief` starts again by itself.
`tos ls` shows saved sessions, and `tos delete NAME` forgets one.

## Keys and mouse

Inside a session the keys are **zellij's** (your `~/.config/zellij/config.kdl` bindings), and each pane has a
frame like zellij's:

| Keys | Mode and what it does |
|---|---|
| `Ctrl+p` | **pane:** arrows/`hjkl` focus, `n` new, `d` down, `r` right, `x` close, `f` fullscreen, `z` frames, `c` rename |
| `Ctrl+t` | **tab:** arrows switch, `n` new, `x` close, `r` rename, `1`–`9`, `Tab` last, `s` sync, `b` break out, `f` finder, `d` docs pane |
| `Ctrl+n` | **resize:** arrows/`hjkl` grow that side, `HJKL` shrink it, `+` `-` |
| `Ctrl+h` | **move:** arrows/`hjkl` swap the pane with its neighbour, `n` `p` |
| `Ctrl+s` | **scroll:** `↓↑` `d` `u` `PgDn` `PgUp`, `s` search (`n` `p` `c` `w` `o`), `e` edit in the editor, `v` select with vi keys. In an editor tos started, `Ctrl+s` saves instead |
| `Ctrl+o` | **session:** `d` detach |
| `Ctrl+g` | **lock:** all keys go to the program until `Ctrl+g` again |
| `Ctrl+q` | quit: ends the session (asks first) |
| `Alt+n`, `Alt+arrows`, `Alt+=`/`Alt+-`, `Alt+i`/`Alt+o` | new pane, focus, resize, move the tab |

`Esc` or `Enter` leaves a mode; `?` in any mode shows all keys. Not in `tos` yet: floating, stacked and pinned
panes, swap layouts, pane groups and zellij's plugins.

`Ctrl+b` goes to the program, as in a plain terminal. For tmux's keys (`Ctrl+b`, then `c` `%` `"` `,` `[` `o`
`n` `p` `z` `x` `d`, plus `f` finder), add zellij's binding to `~/.config/termos/config.kdl`; see
[key bindings](docs/cli.md#key-bindings-configtermosconfigkdl).

Programs that ask for the kitty keyboard protocol get it, so modified keys reach them unchanged. For example,
Shift+Enter in Claude Code, Codex, Cursor's CLI or `agy` adds a line instead of sending the prompt. This needs a
terminal that speaks the protocol too, such as Ghostty or kitty. Ghostty on Linux keeps Ctrl+Enter for
fullscreen; to pass it on, add `keybind = ctrl+enter=unbind` to its config.

- **Mouse:** click to focus, click tabs (a tab's `×` closes it), drag the lines between panes to resize, wheel
  to scroll back, drag to select and copy (OSC 52).

## Terminal file finder

- **Moving:** the arrows move; `←` and `→` move focus between the file list and the preview, and up and into
  folders. `Enter` in the list does what `→` does. `[` `]` page through a preview. `/` filters, `.` hides hidden
  files (shown by default).
- **No editing:** the finder shows files and never changes what's in one. `o` opens a file in its default app.
  `tos edit FILE` opens it in an editor in a new pane: Neovim, where `Ctrl+s` saves and `Ctrl+e` closes; without
  Neovim, nano; without nano, your `$VISUAL` or `$EDITOR`, else `vi`. `TOS_EDITOR` picks any editor.
- **Finding a word:** `/` in the preview finds in it as you type, highlighting every match; `Enter` keeps them,
  `n` and `N` go to the next and previous, and `Esc` clears them. Case is ignored. The docs pane does the same in
  its open file.
- **Copying:** drag over a preview to select text; letting go copies it, and `Ctrl+c` copies it again. `v`
  selects whole lines from the keyboard: `j`/`k` extend, `y` or `Ctrl+c` copies, `Esc` cancels. It starts at the
  line `/` found, if that line is on screen, else at the first line on screen: find a word, then copy from there.
  A code file's line numbers aren't copied, and Markdown copies as shown.
- **Opening in an app:** `o` opens any file or folder in its default app (`xdg-open`, or `open` on macOS), on the
  screen of the terminal you pressed it in.
- **The menu:** right-click a file, or press `m`, to rename it, copy its name or path, make a new file or folder
  next to it, or delete it (to the trash; where there's no trash it asks first). Right-click empty space, or an
  empty folder, for just New file and New folder.

**Images** show for real in terminals that support kitty, iTerm2 or sixel images (Ghostty, kitty,
WezTerm, iTerm2, xterm with sixel), and as coloured blocks elsewhere. Force one with
`TOS_IMAGES=kitty|iterm2|sixel|blocks`. Enter in a `.csv`/`.tsv` preview opens the **grid**, a table to move
around in: arrows move, `v` (or `V` for whole rows, or a mouse drag) selects a range of cells, and `y` or `Ctrl+c`
copies it as tab-separated text, which spreadsheet apps paste as cells. `q` or `Ctrl+e` closes it. The grid
doesn't change the file.

**SVG files** show as the picture they draw, on white. This needs `rsvg-convert`
(`sudo apt install librsvg2-bin`, or `brew install librsvg` on macOS), or an ffmpeg built with librsvg, as
Ubuntu's is. With neither, or when the file is broken, an SVG shows as its text, and the preview's header says why.

**PDFs** in the finder show their text; `t` shows each page as an image (`+`/`-` zoom, `0` fit width), and `t`
again goes back to the text. `[` `]` page in both. This needs poppler (`sudo apt install poppler-utils`, or
`brew install poppler` on macOS).

**Videos** show their length, size and a frame from 10% of the way in, which needs ffmpeg
(`sudo apt install ffmpeg`, or `brew install ffmpeg`). `o` plays one in your default video player, as it opens
any file; with no default set, in mpv (`sudo apt install mpv`), or else ffplay. Attached over SSH without X
forwarding, there's nowhere to show it.

**Spreadsheets** (`.xlsx`, `.xlsm`, `.xlsb`, `.xls`, `.ods`) show their first sheet as a table, with formulas'
last values and dates as `2026-11-07`; `[` `]` in the preview change sheet. `Enter` in the preview opens the
sheet in the grid, where you can select and copy cells.
**Word** (`.docx`) and **PowerPoint** (`.pptx`) files show as Markdown: headings, lists, tables, bold and italic,
and a section per slide. Old `.doc` and `.ppt` files aren't read.

**Links** in a Markdown preview can be clicked: the finder shows the linked file, and `Backspace` goes back.

## Extending

**Extending `tos`** works through the same command line, from any language; there are no plugins. See
[docs/cli.md](docs/cli.md) for the overview and [docs/cli/](docs/cli/README.md) for a page per command.

`tos chief` is built this way: a Python script inside `tos` that drives it through these same commands.

The commands an extension uses:

```bash
tos action new-pane -d right -- make test    # zellij's actions, names and flags; prints terminal_7
tos action list-tabs -j                      # JSON with zellij's fields
tos subscribe -f json                        # events: tabs and panes opening, closing, exiting, …
tos action set-status --id ci "build ✓"      # text in the status bar; clicks arrive as events
tos run -- htop                              # also: tos edit FILE, tos watch NAME
```

Keys can run commands. Add zellij-style `bind` blocks to `~/.config/termos/config.kdl`, for example
`tab { bind "p" { Run "tos" "chief" "ls"; SwitchToMode "Normal"; } }`. A zellij script ports by changing
`zellij` to `tos` and `ZELLIJ_*` to `TOS_*`.

## Development

- **Build:** `cargo build --release` gives `target/release/tos`. `CLAUDE.md` lists the tests and checks.
- **Demo:** `python3 scripts/demo/record.py` records the full tour above again, on a virtual display:
  `docs/images/finder-demo.gif` and `finder-demo.webp`, and a short cut of it, `demo-short.gif`, which the
  link-preview picture is made from. `--video` and `--image`
  choose what the video and picture steps show. The Claude part needs Claude Code signed in; `--no-claude` leaves
  it out, and the script writes the plan itself. See `docs/plans/2026-11-13-finder-demo-gif.md` for what else it needs.
- **Videos:** the two videos linked above are made by `scripts/demo/reel.py` and `scripts/demo/chief_reel.py`,
  and are posted on YouTube. `python3 scripts/demo/poster.py` makes their pictures above from them. See
  `docs/plans/2026-12-28-videos-on-readme-and-site.md`.
- **Release:** set `version` in `Cargo.toml`, commit, then push a tag `v<version>`.
  `.github/workflows/release.yml` builds each target with `scripts/package.sh` and publishes the release
  with `scripts/install.sh`. See `docs/plans/2026-11-09-distribution.md`.

## License

MIT, see [LICENSE](LICENSE). `crates/alacritty_terminal` is a fork of Alacritty's terminal crate and stays
under its own license, Apache-2.0 ([crates/alacritty_terminal/LICENSE-APACHE](crates/alacritty_terminal/LICENSE-APACHE)).
