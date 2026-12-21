# Plan: tos's box lines in the brand colours

**Status:** done, released in tos 0.4.18 (see **Built**, at the end); the README's demos are still to re-record · **Date:** 2026-12-21 · **Asked by:** the user ("could you update the box lines drawn by
tos to the color scheme?") · **Follows:** [the site rebrand](2026-12-21-site-rebrand.md), which took purple
`#4c157d`, cyan `#25b9db` and yellow `#fcc316` from `color_scheme.png`

## Decision

**The lines tos draws around and between panes take the brand colours, as fixed 24-bit colours:**

| Line | Before (ANSI, follows the terminal's theme) | After |
|---|---|---|
| The focused pane's frame | green | **cyan `#25b9db`** |
| The focused pane's frame during a mode (`Ctrl+p` Pane, `Ctrl+t` Tab, Resize, …) | yellow | **yellow `#fcc316`** |
| Other panes' frames, and popups' frames (the finder's menu, "new file") | the terminal's default text colour | **purple `#8e5cd0`**, the brand purple lightened |
| Separators with frames off: next to the focused pane / elsewhere | green / dark grey | **cyan** / **purple `#8e5cd0`** |
| The finder's "delete" question | red | red, unchanged: it's a warning |

- **Titles and labels:**
  - A focused frame's title stays bold in the frame's colour.
  - **An unfocused frame's title and right-hand label keep the terminal's text colour**, and only the lines turn
    purple. `#8e5cd0` is at least 3:1 everywhere, enough for lines but not for text, which wants 4.5:1.
- **Why `#8e5cd0` and not `#4c157d`:** [the frame-colour finding](../findings/2026-12-21-frame-colour-contrast.md)
  shows the brand purple at 1.1 to 1.7:1 on dark terminals, close to invisible. `#8e5cd0` is the only purple tried
  that reaches 3:1 on all eight common backgrounds, dark and light.

Example, a finder tab with its list focused, in Catppuccin Mocha (the demo's theme):

```
┌ ~/bakery ─────────┐┌ snapshot.png ──────── image · 832×480 ┐   ← list frame: cyan, title bold cyan
│ index.html        ││                                        │   ← preview frame: purple #8e5cd0 lines,
│ snapshot.png      ││        (the picture)                   │     title and label in the text colour
└───────────────────┘└────────────────────────────────────────┘
 Ctrl + <p> PANE <t> TAB …                                      ← press Ctrl+p: the list frame turns yellow
```

**Not changed:** the tab bar (green active tab, blue session name) and the status bar's key hints (green). They
aren't box lines. They could follow in the same colours if the user wants.

## Options considered

- **The brand purple `#4c157d` for unfocused lines:** right on light terminals (12:1) but invisible on dark ones,
  where most terminal users are (an **estimate**).
- **Keep ANSI colours, but pick the nearest in the 256-colour palette:** they'd still be fixed colours, only
  coarser, so nothing is gained over 24-bit.
- **Ask the terminal for its background (OSC 11) and switch to darker shades on light themes:** the right fix for
  light terminals, where cyan and yellow are weak (1.4 to 2.3:1). But it's a client-to-server feature of its own:
  a query at attach, a reply to parse, and a timeout for terminals that don't answer. Left for later.
- **Make the colours configurable in `config.kdl`:** not asked for. It could come with the OSC 11 work.

## Steps

1. `crates/tos/src/server/render.rs`: the three colours as named constants, `FOCUS`, `MODE` and `LINE`, with
   where they come from.
   - `draw_frame`: a frame whose style has no colour of its own gets `LINE` lines, and its labels keep the
     terminal's text colour.
   - `draw_separators`: `LINE` and `FOCUS`.
2. `crates/tos/src/server/mod.rs`: the focused frame's accent is `FOCUS`, or `MODE` during a mode.
3. Unit tests: a focused and an unfocused frame's line, title and label colours, and the separators' colours.
4. `cargo build --offline`, `cargo test --workspace --offline`, clippy, `cargo fmt -p tos -p finder-core`.
5. Look at it: tos in Ghostty on a virtual display, as `scripts/demo/record.py` runs it, with a screenshot.
6. Commit on `main`. Pushing is the user's call. The change reaches installed copies with the next release (a
   `v<version>` tag).
7. *(later, with the user's media)* Re-record the README's demos, which show the old green frames.

## Built (2026-12-21)

- **Steps 1 to 3 done:**
  - `render.rs` has `FOCUS`, `MODE` and `LINE`.
  - `draw_frame` gives a style with no colour `LINE` lines and sets its labels to the terminal's text colour
    explicitly. Without that, the labels are written over the lines and took the purple: the first test run caught
    it.
  - `draw_separators` uses `LINE` and `FOCUS`, and `compose` uses `FOCUS` or `MODE`.
  - Four new tests in `render.rs`: a focused frame, an unfocused one, a red one, and the separators.
  - The finder's text dumps and tests pass `FOCUS` where they passed `Color::Green`; their colour isn't shown.
- **Step 4:** `cargo build`, `cargo test --workspace` and clippy with `-D warnings` pass. So does `cargo deny check
  licenses`.
  - The end-to-end tests fail when run from inside a tos pane: `tos attach` says "already inside session 'main'".
    Run with `env -u TOS_SESSION -u TOS_PANE_ID`, and all 52 pass.
- **Step 5, looked at:** tos in Ghostty (104×34 cells, 832×578 pixels) on Xvfb, driven by xdotool as
  `record.py` does. Four screenshots in Catppuccin Mocha:
  - the finder with its list focused: a cyan frame and title; the preview's frame purple, its title and
    "markdown · 49 B" in the text colour
  - `Ctrl+p`: the focused frame turns yellow
  - a split tab: the focused shell's frame cyan, the other purple
  - The lines read clearly on the dark background.
- **In Catppuccin Latte (light):** the cyan focused frame shows, but it's lighter than the purple frame beside it,
  as the finding predicted. Focus still shows through the cyan bold title.
- **Step 6, released:**
  - Pushing `dcf7487` passed CI (check, licences, macOS).
  - "tos 0.4.18" (`8bd1f03`) and the tag `v0.4.18` ran the `Release` workflow (run 50769484387). All four builds
    and the release job succeeded, publishing https://github.com/hugegene/termos/releases/tag/v0.4.18 at
    09:32 UTC: `install.sh`, plus a tarball and `.sha256` for x86_64 and arm64 Linux and Apple Silicon macOS.
  - `releases/latest` points to it.
- **Not done:** step 7, the demos. They need the user's media.
