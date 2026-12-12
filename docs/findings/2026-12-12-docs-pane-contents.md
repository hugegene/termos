# What the docs pane lists in this repository, and what `/` finds

## Question

On 2026-12-12 the user asked whether the docs pane lists every `.md` file in every folder and whether it shows
other kinds of files. They also said a file is hard to find when you don't know what to type after `/`. Three
decisions in [the plan](../plans/2026-12-12-docs-pane-back-and-search.md) depend on what this repository holds:

- whether to list other file types;
- whether generated pages crowd the list, so a view by folder would help;
- whether `/` should also search titles and text, and whether that is cheap enough to run on every key.

## Method

In `~/termos` at commit `e7c5ea2`, on Linux 6.8.0, 2026-12-12.

The docs pane lists what `git ls-files -z --cached --others --exclude-standard` returns and keeps `.md` and
`.markdown` (`markdown_files` in `crates/tos/src/docsview.rs`). These commands run the same listing:

```
git ls-files -z --cached --others --exclude-standard | tr '\0' '\n' \
  | sed -n 's/.*\.\([A-Za-z0-9]*\)$/\1/p' | sort | uniq -c | sort -rn
git ls-files '*.md' | wc -l
git ls-files '*.md' | xargs cat | wc -c
git ls-files '*.md' | xargs -n1 dirname | sort | uniq -c | sort -rn
git ls-files -z --cached --others --exclude-standard | tr '\0' '\n' | grep -E '\.(txt|pdf|html|docx|xlsx)$'
git grep -il clipboard -- '*.md' | wc -l
```

For `/`, a Python copy of its test (the typed letters appear in the path in order, case ignored, as
`subsequence_span` in `crates/finder-core/src/lib.rs`), run over the 187 Markdown paths. It counts the matches;
it doesn't rank them.

## Results

```
files by type (tracked, plus new ones .gitignore doesn't ignore):
  187 md · 137 json · 71 rs · 45 recording · 17 txt · 12 py · 9 toml · 4 sh · 4 pdf · 3 yml · 3 mp4
  2 xlsx · 2 lock · 2 jsonl · 2 html · 2 gif · 2 docx · 1 xml · 1 xls · 1 xcu

Markdown: 187 files, 918,803 bytes

Markdown by folder:
   62 docs/cli/action
   54 docs/findings
   40 docs/plans
   24 docs/cli
    3 crates/alacritty_terminal
    2 .
    1 scripts
    1 docs

the other document-like files (.txt .pdf .html .docx .xlsx):
  crates/finder-core/tests/data/: locked.docx locked.pdf locked.xlsx office.docx office.html scanned.pdf
                                  sheet.xlsx truncated.pdf two-pages.pdf
  docs/findings/data/2026-11-03-phone/: 16 .txt screen dumps (40x18-editor-files.txt, …)
  site/index.html, site/robots.txt

/ today, files whose path has the letters in order:
  clipboard → 0 of 187
  selecting → 0
  copy      → 5
  plans     → 42

Markdown files whose text has "clipboard": 16
the title of docs/plans/2026-11-21-preview-select-copy.md: "# Selecting and copying text in the finder's preview"
```

## Conclusions

- **86 of the 187 files (46%) are generated command pages** under `docs/cli/` and `docs/cli/action/`. Listed
  newest first in one flat list, they sit among the plans and findings.
- **None of the other document-like files here is meant for reading.** They are test files, recorded screens and
  the web site. Listing `.txt`, `.pdf` and `.html` would add 27 entries of noise in this repository. Other
  repositories may differ; that is unknown.
- **`/` can't find a file by a word that is only in its title or text.** "clipboard" is in 16 files and in no
  path. "selecting" is the first word of the title of `docs/plans/2026-11-21-preview-select-copy.md`, but not in
  its path.
- **All the Markdown here is under 1 MB,** so searching it in memory on each key should be cheap. That is an
  **estimate**; it wasn't timed. Inside a git repository the list has no cap, so a repository with far more
  Markdown is the open case.

## After building (2026-12-12)

**Question:** whether searching every file's text on each key typed after `/` is fast enough, which the plan
assumed as an estimate.

**Method:** a throwaway unit test (not kept) in `crates/tos/src/docsview.rs`, run once with
`cargo test --offline --release -p tos --bin tos look_at_this_repository -- --ignored --nocapture`. It listed this
repository's Markdown with `markdown_files`, typed `/clipboard` and timed `Texts::search` with its own cache empty, so
it read every file (the operating system had likely cached them already). Same machine and repository, now with
189 Markdown files.

**Results:**

```
text search: 3.080139ms
/clipboard▏ · 0 of 189 · 18 in the text · Enter opens · Esc
```

**Conclusions:** reading and searching all 189 files once takes about 3 ms, so the search thread keeps up with
typing here. Later searches use the cached text. A repository with far more Markdown is still untimed.
