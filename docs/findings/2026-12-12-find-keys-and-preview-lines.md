# Which keys are free for finding text, and what text the finder's preview and the docs pane draw

## Question

On 2026-12-12 the user asked: "on finder preview and doc plane, can i search for a word". Two decisions in
[the plan](../plans/2026-12-12-find-in-preview-and-docs.md) depend on what the code does today:

- **Which keys to use:** which of `/`, `?`, `n`, `N` and `Ctrl+f` are already taken in the finder's preview, in
  the docs pane, and in copy mode, the one place `tos` already searches.
- **What to search:** whether both panes draw a file as lines that the search can scan and highlight, and what
  those lines leave out.

## Method

In `~/termos` at commit `3628cb9`, on Linux 6.8.0, 2026-12-12. Read from the code:

```
grep -n "KeyCode::Char('/')\|Char('n')\|Char('N')\|Char('?')\|'f') if ctrl" \
  crates/tos/src/server/copy.rs crates/tos/src/server/finder/mod.rs crates/tos/src/docsview.rs
sed -n 1259,1284p crates/tos/src/server/finder/mod.rs     # the preview's keys
grep -n 'const KEYS' crates/tos/src/docsview.rs              # the docs pane's letters
sed -n 65,153p crates/tos/src/server/finder/view.rs         # what each kind of preview turns into
sed -n 175,188p crates/tos/src/server/finder/view.rs        # code: the line-number gutter
grep -n -A 12 'impl Default for Limits' crates/finder-core/src/lib.rs
```

## Results

**Keys:**

| Key | Copy mode (`server/copy.rs`) | Finder's file list | Finder's preview | Docs pane |
|---|---|---|---|---|
| `/` | search forward (a regex) | filter by name | **unused** | filter the files by path, title and text |
| `?` | search backward | unused | unused | unused |
| `n` / `N` | next / previous match | unused | **unused** | **unused** (a note says "isn't a key here") |
| `Ctrl+f` | page down | unused | unused | unused |
| `Esc` | leave copy mode | clear the filter | clear a selection, else focus the list | clear a selection, else close the open file, else clear the filter |

The docs pane's letters: `const KEYS: &str = "qvVjkgGfxty/ ";`.

**What both panes draw:** a `Vec<Line>` of styled text, scrolled by a line index.
- **The finder's preview** keeps them in `View::body` (`Body::Lines`), or for a PDF's text in `PdfView::lines`.
  Pictures, video frames and a PDF's pages are images (`Body::Image`), with no text.
- **The docs pane** renders each file with the finder's `markdown()` at the pane's width and caches the lines.
- **Selecting text** (`server/finder/select.rs`) already works on these lines in both panes. It uses
  `(line, display column)` points and a highlight drawn over the buffer after the text.
- **Markdown, HTML, Word and PowerPoint** are wrapped at the pane's width, so a phrase can be split across two
  lines. **Code** isn't wrapped: long lines run past the pane's edge.
- **Code lines** start with a gutter, `{:>digits$} │ ` (`digits + 3` columns), which selecting already skips.
- **Limits** (`finder_core::Limits::default()`): text files are read up to `max_bytes: 2 << 20` (2 MiB). CSV
  files and sheets show up to `max_rows: 2000` rows. PDF text loads `pdf_text_pages: 100` pages at a time, as
  you scroll.

## Conclusions

- **`/`, `n` and `N` are free in the finder's preview,** and mean find, next and previous in copy mode, so the
  preview can use them as they are.
- **In the docs pane, `/` is taken** by the search across files built earlier on 2026-12-12; `n` and `N` are free.
  The plan builds on that `/` rather than adding a second search key.
- **One piece of code can find and highlight in both panes,** as `select.rs` does for selecting: both draw the
  same kind of lines.
- **What this won't find:** a phrase wrapped onto the next line, code past the first 2 MiB, and PDF text that
  hasn't loaded yet.
- **Still unknown:** how long finding takes on a 2 MiB file. Finding runs once per typed letter and once per new
  file, not on every draw, so this was not measured. The guess is a few milliseconds (an **estimate**).
