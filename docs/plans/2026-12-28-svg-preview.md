# Plan: SVG files preview as pictures in the finder

**Status:** built (2026-12-28); the check by hand (step 8) is yours · **Date:** 2026-12-28 · **Issue:**
`~/tos-issues`, `2026-12-28-1656-termos-finder-previews-svg-files.md` · **Finding:**
[which programs can draw an SVG file](../findings/2026-12-28-svg-preview-programs.md) · **Related:**
[PDF preview](2026-11-05-pdf-preview.md) and [video previews](2026-11-07-video-and-office-previews.md) (the same
pattern of separate programs)

## Decision

In the finder, a file whose name ends in `.svg` previews as the picture it draws, the way a `.png` file does.
**A separate program draws it**, as poppler draws PDF pages and ffmpeg reads video frames; no SVG crate is
linked into `tos`.

- **Which program:** `rsvg-convert` (package `librsvg2-bin`; `brew install librsvg` on macOS) if it is
  installed. Otherwise `ffmpeg`, if it was built with librsvg, as Ubuntu's is. Both use the same library, so the
  picture is the same.
  - On the dev machine `rsvg-convert` isn't installed and ffmpeg has librsvg, so SVG previews work there with
    nothing new installed (finding).
- **The picture:** drawn to fit a box of 1600 × 1600 pixels (`Limits::max_image_side`), keeping the SVG's
  shape, **on white**. Then it goes the way of every other picture: kitty, iTerm2 or sixel, or blocks.
  - **Why 1600 and not the SVG's own size:** the finder never enlarges a picture, so the 64 × 64 logo drawn at
    its own size would be a thumbnail in the corner. An SVG has no pixels of its own to stay true to.
  - **Why white:** an SVG's empty parts are transparent and the finder's pictures have no transparency. White is
    what a browser shows behind an SVG file opened on its own, and most icons are dark lines meant for a light
    page. A white drawing with no background of its own won't show; that's the cost.
- **The header:** `svg · 64×64 · 974 B`. The size is the one the file gives itself: its `width` and `height`
  (units turned into pixels at 96 to the inch), or else its `viewBox`. A file that states neither has no size
  in the header.
- **When it can't be drawn, the file's text shows, as it does today,** and the header says why:
  - no program: `svg · as text: drawing it needs rsvg-convert (package librsvg2-bin) · 974 B`
  - a broken file: `svg · as text: XML parse error: … · 974 B`
  - nothing to draw, too slow (10 seconds), or a picture too large: the same, with that reason.

  So nobody loses the preview they have now, and an SVG that is being written, or is broken, can still be read.
- **Cancelling:** moving to another file stops the program within about 10 ms, as for video frames.
- **No new crate, and nothing new to install for the build.**
- **Not done:**
  - `.svgz` (a gzip-compressed SVG) stays as it is today, "binary file".
  - There's no key to see the text of an SVG that drew. (`o` opens it in its default app.) A PDF's `t` is the
    model if that's wanted.
  - A file is an SVG by its name only. An SVG saved as `.xml` stays text.

## How it works, following `site/logo.svg`

`logo.svg` is 974 bytes: `<svg xmlns="…" viewBox="0 0 64 64">`, no `width` or `height`, a purple tile with
round corners clipped by a `clipPath`.

```
┌─ tos server ───────────────────────────────────────────────────┐      ┌─ separate programs ────────────┐
│                                                                │      │                                │
│  ┌ finder (server's main thread) ┐      ┌ finder's worker ───┐ │      │  ┌ rsvg-convert ─────────────┐ │
│  │ the list: logo.svg selected   │ ─1─▶ │ finder_core::      │ ─2──▶  │  │ draws the file to a PNG   │ │
│  │                               │      │   svg_preview      │ ◀─3──  │  └───────────────────────────┘ │
│  │ the preview: the picture and  │ ◀─6─ │                    │ │      │  ┌ ffmpeg (with librsvg) ────┐ │
│  │ "svg · 64×64 · 974 B"         │      │                    │ ─4──▶  │  │ draws the file to a PAM   │ │
│  └───────────────────────────────┘      └────────────────────┘ ◀─5──  │  └───────────────────────────┘ │
└────────────────────────────────────────────────────────────────┘      └────────────────────────────────┘
```

1. **The request.** The arrow key lands on `logo.svg`. `finder_core::detect` says `Kind::Svg`, from the name.
   The finder sends its worker thread a request: the path, the kind, the pane's width and the request's number.
2. **First try: `rsvg-convert`.** The worker runs
   `rsvg-convert -a -w 1600 -h 1600 -b white -f png /home/…/site/logo.svg` through `finder_core::tool::run`,
   which gives it a time limit, a cap on its output and the check that stops it when a newer request is made.
3. **Its answer.** With `rsvg-convert` installed: a PNG, 1600 × 1600, already on white (50 ms in the finding).
   Steps 4 and 5 are skipped. On the dev machine the program isn't there, so the answer is "not found".
4. **Second try: `ffmpeg`.** ffmpeg doesn't know the shape of a file that has only a `viewBox` (finding), so the
   worker first reads the start of the file and finds `viewBox="0 0 64 64"`: 64 × 64, a square, which in the
   box is 1600 × 1600. Then it runs
   `ffmpeg -v error -nostdin -c:v librsvg -width 1600 -height 1600 -keep_ar 0 -i /home/…/site/logo.svg
   -frames:v 1 -f image2pipe -c:v pam -`.
5. **Its answer.** A PAM picture with transparency, 1600 × 1600 (30 ms in the finding). The worker puts it on
   white: ffmpeg's colours are already multiplied by their alpha, so each channel is `colour + (255 − alpha)`.
   - An ffmpeg without librsvg answers `Unknown decoder 'librsvg'`. That, or no ffmpeg at all, means no program
     can draw SVG, and the worker reads the file's text instead, with the reason for the header.
6. **The view.** The worker sends the finder the picture and the header `svg · 64×64 · 974 B`. The finder draws
   it as it draws a PNG.

If the arrow moves on before step 3 or 5 answers, the request's number is no longer the newest, `tool::run`
kills the program, and the worker sends nothing.

## Options considered

| | A separate program (**chosen**) | The `resvg` crate, linked in |
|---|---|---|
| **Needs installing** | `rsvg-convert`, or an ffmpeg with librsvg. Without them: the text, as now. | nothing |
| **New crates** | none | resvg, usvg, tiny-skia, fontdb and what they bring; about 30 crates is an **estimate** |
| **Licences** | the programs stay separate | Apache-2.0 OR MIT, BSD-3-Clause, MIT for the four checked (finding); the rest **unknown** |
| **Binary size** | unchanged | **unknown**; 2–3 MB more is an **estimate** |
| **A slow or stuck file** | the program is killed when you move on, or after 10 s | runs to the end on the worker thread; later previews wait |
| **A crash in the drawing code** | the program dies; the preview says so | takes the server down, with every pane |
| **Can be built today** | yes | no: the crates aren't in the local registry, and `cargo fetch` is yours to run |

- **Why the separate program:** it's the pattern PDFs and videos already follow, for the same reasons (a stuck
  one is killed, a crash can't take down the server), it adds nothing to the build, and it works on the dev
  machine as it is.
- **What it costs:** on a machine with neither program, SVG files show as text until one is installed. macOS is
  likely such a machine until `brew install librsvg`: whether Homebrew's ffmpeg has librsvg is **unknown**.
- **If you'd rather have it built in:** `finder_core::svg::draw` is the only function that would change. The
  kind, the header, the fall-back to text and the tests stay.
- **Other programs, not used:**
  - **ImageMagick's `convert`** drew the logo wrong with its own SVG code (finding). With `rsvg-convert`
    installed it would hand the file to that, which we then run ourselves.
  - **Inkscape** takes seconds to start (an **estimate**, not measured).
  - **`qlmanage` on macOS** (Quick Look) could draw SVGs with nothing installed. It can't be tried from the dev
    machine, so it's left for someone with a Mac.
- **Only one program, not two:**
  - *Only `rsvg-convert`:* simpler (no reading of the file's size, no putting on white), but then nothing draws
    on the dev machine until a package is installed.
  - *Only ffmpeg:* nothing for machines whose ffmpeg has no librsvg.

## Steps

1. **`finder-core`: the kind.** `Kind::Svg` (label `svg`), for the extension `svg`, in `detect`.
2. **`finder-core/src/svg.rs`:**
   - `own_size`: the size an SVG gives itself, from the first 64 KB of the file, with `quick-xml` (already a
     dependency).
   - `draw`: `rsvg-convert`, else `ffmpeg`, as in the walk-through; messages trimmed of the file's path and of
     ffmpeg's `[librsvg @ 0x…]`.
3. **`finder-core`: the preview.** `svg_preview`, the picture or the text with the reason. `Preview::Text` gains
   `note`, and `Preview::Image` holds its size as `Option`, for an SVG that states none.
4. **`tos`: the worker** asks for `svg_preview` with the check that stops it; the view shows the note in the
   header; the preview's key hints are the text's when an SVG shows as text.
5. **Tests:** the size reader, the fit, the white background; drawing with each program (skipped, saying so,
   when it isn't installed); a missing program, an ffmpeg without the decoder and a stuck program (stand-ins);
   the fall-back to text; one end-to-end test of the finder on a folder with an SVG; and one that the six
   picture types that previewed before (`png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`) still do.
6. **CI:** install `librsvg2-bin` on Ubuntu and `librsvg` on macOS, so both programs are tested.
7. **Docs:** `README.md` (Images, optional programs), `scripts/release-README.md`.
8. **By hand (yours):** `tos finder ~/termos/site`, move to `logo.svg`: the drawn logo, and
   `svg · 64×64 · 974 B`. On a `.png`, `.jpg`, `.gif`, `.webp` or `.bmp` file: as before.

## What was checked (2026-12-28)

- **The issue's own check, with the built `tos`:** a throwaway session, `tos finder ~/termos/site`, one `j` to
  `logo.svg`, in a pseudo-terminal that says it speaks kitty's image protocol. The header read
  `svg · 64×64 · 974 B`, and the one picture the server sent, decoded from the kitty escape sequence, is the
  logo: the purple tile with round corners on white, the prompt, the cursor and the waves. On this machine that
  went through ffmpeg (step 4 of the walk-through).
- **The tests, in three set-ups:** with `rsvg-convert` (from the unpacked package of the finding) and ffmpeg;
  with ffmpeg only, as the machine is; and with neither on `PATH`, where the previews are text with
  `as text: drawing it needs rsvg-convert (package librsvg2-bin)`. All pass in each.
- **`cargo test --workspace`**, `cargo clippy` for Linux and for `aarch64-apple-darwin`, and `cargo fmt`: clean.
- **Not checked:** a Mac, and a real ffmpeg built without librsvg (a stand-in says its words).

## Changes

- **2026-12-28:** written and built the same day.
