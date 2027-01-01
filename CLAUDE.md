# CLAUDE.md

## Project

This repo is **termos**, a terminal workspace in Rust. The command is `tos`; it was `tb` until 2026-11-10,
and older docs say `tb`. It has our own multiplexer, finder and poller/webhook daemon, built around a fork of
`alacritty_terminal`. See [docs/plans/2026-11-03-rebuild-plan.md](docs/plans/2026-11-03-rebuild-plan.md).

The zellij prototype it grew from (`finder`, yazi and `preview.py`) moved to **`~/tfinder`** on 2026-11-10.
That folder has its own git repo and `CLAUDE.md`. `tos` keeps its own copy of the prototype's Neovim config
in `crates/tos/nvim/init.lua`. See [docs/plans/2026-11-10-move-prototype-out.md](docs/plans/2026-11-10-move-prototype-out.md).

## Docs workflow (always follow)

### 1. Measure only when necessary

Measure only when **a plan decision depends on a fact you can check and don't already know**. Such facts
include:
- timings and sizes
- versions, licenses and dependency lists
- how a tool actually behaves
- what the current code does

**Don't measure** when nothing depends on it, for example when:
- the user has already decided (scope, priorities, preferences)
- the fact is already recorded in `docs/findings/` and still current
- the change is wording, structure or a small edit
- a rough figure is good enough; label it as an **estimate** instead

When you do measure, record it in **`docs/findings/YYYY-MM-DD-<topic>.md`** with these sections:

- **Question:** what we needed to know, and which decision depends on it.
- **Method:** the exact commands or scripts, plus versions and machine, so it can be re-run.
- **Results:** raw numbers and output, trimmed but not paraphrased.
- **Conclusions:** what it means for the plan, and what is still unknown.

Findings are a record. Don't edit old results; when re-measuring, add a new dated finding.

### 2. Write every plan to docs/plans

Write each plan to **`docs/plans/YYYY-MM-DD-<topic>.md`** before implementing it, not only in chat.

- **Order:** the decision or summary first, then the options considered, then the steps.
- **Sources:** link the findings it relies on (`../findings/...`). Label anything not measured as an **estimate**.
- **Keep it current:** when the plan changes, update the same file and note what changed and when. Don't start a duplicate.

## Explaining (always follow)

This applies to answers in chat and to everything in `docs/`.

- **Walk through an example.** Whenever possible, explain by following one concrete case step by step, such as
  a real file, key press, command or request, rather than describing only the general rule.
- **Draw a diagram in a code block.** Whenever parts are separated or a request travels between them, draw a
  plain-text diagram in a fenced code block.
  - **Logical or physical separation:** boxes for each part, such as processes, threads, crates, sockets or machines.
  - **Request or network flow:** numbered arrows for each hop, labelled with what travels, such as keys, IPC
    messages, HTTP calls or webhooks.

## Rust workspace (termos, command `tos`)

- **Layout:**
  - `Cargo.toml` (workspace)
  - `crates/tos`: client, server, finder UI and CLI
  - `crates/finder-core`: listing, file types, preview data
  - `crates/tos/chief`: `tos chief`, a Python script that opens a Claude tab for each pull request that needs
    you, and for each issue in its queue (Markdown files in a folder), one at a time in each repository. It was
    prbot, a repo of its own, until 2026-12-27. `crates/tos/src/chief.rs` puts `chief.py`, `config.example.env` and
    `issues-CLAUDE.md` (the guide the poller copies to the issue queue's folder) inside the program, writes
    them to the data folder and runs the script with `python3`, telling it where the settings are with three
    variables. The script's own command line doesn't carry them, so a restored session types `tos chief ARGS`
    in its place (`chief::typed_command`), and the script, started by its file name, starts again through the
    `tos` named in the file `tos-path` that `tos chief` writes beside it.
    Guide: `docs/chief.md`. Plans: [docs/plans/2026-12-27-chief-in-termos.md](docs/plans/2026-12-27-chief-in-termos.md),
    [docs/plans/2026-12-27-issue-queue.md](docs/plans/2026-12-27-issue-queue.md),
    [docs/plans/2026-12-29-restored-poller-settings.md](docs/plans/2026-12-29-restored-poller-settings.md).
  - `crates/alacritty_terminal`: our fork, unmodified so far; see its `UPSTREAM.md` and record every change there
  - `scripts/`: `install.sh` (the one-line installer) and `package.sh`, used by `.github/workflows/release.yml`.
    Pushing a tag `v<version>` publishes a release on GitHub (`hugegene/termos`, public, MIT).
  - `site/`: the GitHub Pages site (`https://termos.ji-eeo.com/`), one page with the one-line install.
    `.github/workflows/pages.yml` deploys it, copying in `docs/images/social-preview.png`. Its demos are
    the three marketing videos, played from YouTube in the page (see `poster.py` below). It links to Jieeo's
    YouTube channel, Facebook Page and X account (`https://x.com/Jieeo00`), where the videos are posted (on
    X, the first and the third), with three buttons beside "View on GitHub", under the first video and in the
    footer.
  - `scripts/social-preview/`: `render.py` makes `docs/images/social-preview.png`, the site's `og:image` and the
    repo's GitHub preview (uploaded by hand), from a frame of `demo-short.gif`, `site/logo.svg` and `card.html`.
    Re-run it after re-recording the demo or changing the logo.
  - `scripts/demo/chief.py` records `docs/images/chief-demo.gif`, the demo of `tos chief` in `docs/chief.md`: its poller finds a
    pull request and an issue, and opens a Claude tab for each. GitHub is a stand-in inside the script; Claude
    Code is the real one (`--stand-in` replaces it too, to try the tour). Re-run it after changing what the
    poller logs or how its tabs start: `python3 scripts/demo/chief.py`. Plan:
    [docs/plans/2026-12-27-chief-demo-gif.md](docs/plans/2026-12-27-chief-demo-gif.md).
  - `scripts/demo/`: `record.py` records the README's full tour, `docs/images/finder-demo.gif`, with
    `finder-demo.webp` and a short cut, `demo-short.gif` (shown nowhere since 2026-12-28; the social preview
    is made from a frame of it): attach, the finder, Claude Code in a new tab
    writing a plan into `plans/`, a word found and lines copied in the docs pane beside it and pasted into
    Claude, the finder going into `plans/` and out, then each kind of file.
    It leaves out stretches of Claude's work that show your login name, and warns if it showed elsewhere.
    It also draws the captions for `chief.py`: a caption too wide for one line wraps, and that animation's
    caption bar is then two lines high.
    Re-run it after changing what the finder shows or its keys, with the user's media:
    `python3 scripts/demo/record.py --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4
    --image ~/ghibli-video/output/t2v/flying_baby.mp4`.
    `reel.py` makes the marketing video for Facebook Reels and YouTube Shorts, `dist/termos-reel.mp4` (not in
    git): the same recording set-up in a larger terminal, filmed pane by pane, with a Kokoro voice-over, and
    `reel.html` for its captions and its cards (the other agents' commands, and the end card), whose look is
    in `reel.css`. Run it with the
    same `--video` and `--image`; `--take DIR` keeps the recording (now in `dist/termos-reel-take/`), so the words
    and camera can change without recording again. Plan:
    [docs/plans/2026-12-21-reel-and-short.md](docs/plans/2026-12-21-reel-and-short.md).
    `chief_reel.py` makes the second marketing video, `dist/termos-chief-reel.mp4` (not in git), about
    `tos chief`: a tour of its own in `chief.py`'s made-up world, issues first and then a pull request, filmed
    with `reel.py`'s camera and voice. `--take DIR` keeps the recording (now in `dist/termos-chief-reel-take/`),
    and `--stand-in` replaces Claude Code, as in `chief.py`. Plan:
    [docs/plans/2026-12-27-chief-reel.md](docs/plans/2026-12-27-chief-reel.md).
    `diagram_reel.py` makes the third marketing video, `dist/termos-diagram-reel.mp4` (not in git): `tos chief`
    explained as a kitchen, in drawings that move, with the same voice, frame and end card, and no terminal on
    screen. Every order goes on one rail, the chef hands each to a cook, a station cooks one at a time; the
    same picture then gets termos's names (the issue folder, `tos chief`, a `tos claude` tab, a repo), and a
    second drawing adds GitHub's pull requests.
    Nothing is recorded: Chrome draws each frame from `diagram_reel.html`, where each scene's drawing is and
    where its steps are timed to the voice's sentences; the sentences and captions are in the script's `STORY`.
    `--look DIR` writes a picture every half second and no video, to check a change; `--pauses` prints where
    each sentence's pauses are, to time the steps again after changing the words. It was posted on
    2026-12-29, on Facebook and on YouTube, and the site plays it in its "tos chief" section, beside
    the second video. The README shows only the first two videos.
    Plan: [docs/plans/2026-12-28-diagram-reel.md](docs/plans/2026-12-28-diagram-reel.md).
    The first two videos are the demos at the top and under "tos chief" of the README and of the site, by their
    addresses on YouTube: the site plays each in a YouTube player, and the README, which can't hold a player,
    shows a picture of each that is a link. `poster.py` makes those pictures,
    `docs/images/termos-reel-poster.jpg` and `termos-chief-reel-poster.jpg`, from the files in `dist/`. After
    making a video again, run `python3 scripts/demo/poster.py`; after posting it again, change its address in
    `README.md`, `site/index.html` and `docs/chief.md`, because a new upload has a new one. The README's two
    badges "YouTube: Jieeo" and "Facebook: Jieeo" link to the channel and the Page the videos are posted on.
    Plan:
    [docs/plans/2026-12-28-videos-on-readme-and-site.md](docs/plans/2026-12-28-videos-on-readme-and-site.md).
- **Build and test:** `cargo build`, `cargo test --workspace`,
  `cargo clippy --no-deps -p tos -p finder-core --all-targets -- -D warnings`, `cargo deny check licenses`.
  - Format with `cargo fmt -p tos -p finder-core`, never `cargo fmt --all`: that rewraps the
    `alacritty_terminal` fork to our `rustfmt.toml`.
  - Rust lives in `~/.cargo/bin`.
  - Network access from Claude's shell is sandboxed, so build with `--offline`. A new dependency needs the user to
    run `cargo fetch`.
- **Command docs:** `docs/cli/` has a page per command, generated from the clap definitions, so don't edit it
  by hand.
  - After changing a command, its help text or its examples (`after_long_help`), run
    `TOS_UPDATE_DOCS=1 cargo test -p tos --bin tos cli_docs`.
  - The test `cli_docs_are_current` fails until you do.
  - New concepts that span commands (ids, JSON fields, events, config) go in `docs/cli.md`.
- **`tos chief`'s tests:** `python3 -m unittest discover -s crates/tos/chief/tests -v` tests the script from a
  copy in a temporary folder, with throwaway `tos` sessions. `crates/tos/tests/chief.rs` tests it as
  `tos chief` runs it. From a `tos` pane, run both with `env -u TOS_SESSION -u TOS_PANE_ID`.
- **End-to-end tests:** `crates/tos/tests/e2e.rs` runs `tos attach` in a pseudo-terminal and reads the screen back.
  - Tests use their own socket and state folders (`TOS_SOCKET_DIR`, `TOS_STATE_DIR`), never the user's sessions.
  - Socket paths must stay under about 100 bytes, so don't put sockets in the scratchpad.
