# Plan: an issue in the queue names the issues it depends on

**Status:** built, tested and committed 2026-12-27; released in tos 0.4.22 · **Date:** 2026-12-27 ·
**Code changes:** in `crates/tos/chief/` · **Builds on:** [the issue queue](2026-12-27-issue-queue.md) ·
**Findings:** none needed. Every choice below is the user's decision, or follows from the code as read.

## Decision

The issue queue of `tos chief` is a folder of Markdown files (`~/tos-issues/todo`, `doing`, `done`). Until now
the poller started the first file by name in `todo/`. Now a file can say which other issue files must be solved
first, and the poller, a plain Python script and not a Claude, follows that.

The user decided these four things on 2026-12-27:

- **The line is `depends:`, and it holds whole file names.** It goes between the two `---` lines at the top,
  next to `repo:`. The `.md` may be left out.
- **Several names are separated by commas.** All of them must be fulfilled.
- **A dependency is fulfilled when a file with that name is in `done/` and has a `## Result` section.** A file in
  `done/` without `## Result` (its tab was closed before Claude wrote one) does not count.
- **An issue whose dependency cannot be met waits in `todo/`.** The poller tells you the reason once (in its log
  and as a notification), again only when the reason or the file changes, and goes on to the next issue.

```markdown
---
repo: ~/src/widgets
depends: 2026-12-27-1501-widgets-add-export-endpoint.md
---
# Add the export button
```

## Example: the button needs the endpoint

`todo/` holds two files. By name the button issue is first, but its `depends:` line names the endpoint issue.

```
 ┌───────────────────────────────────────────────────────┐
 │ ~/tos-issues/todo/                                    │
 │  2026-12-27-1500-widgets-add-export-button.md         │
 │     depends: 2026-12-27-1501-widgets-add-export-…md   │
 │  2026-12-27-1501-widgets-add-export-endpoint.md       │
 └───────────────────────────────────────────────────────┘
      ▲ 1. lists todo/, reads the first file's `depends:` line
      │ 2. finds the named file in todo/: that one goes first
      │ 3. moves the endpoint file to doing/        ┌──────────────────────────────────┐
 ┌────┴─────────────────┐ 4. opens its tab          │ tab iss-widgets-add-export-endpo │
 │ poller tab:          │ ────────────────────────▶ │ tos claude, in ~/src/widgets     │
 │ tos chief poll       │                           │ 5. writes "## Result" in the file│
 └──────────────────────┘ ◀──────────────────────── └──────────────────────────────────┘
      6. the tab is gone: moves the endpoint file to done/
      7. reads the button file again: the endpoint file is in done/ with "## Result",
         so moves the button file to doing/ and opens the tab iss-widgets-add-export-button
```

1. The poller takes the first file by name, the button issue, and reads `depends:`.
2. The named file is in `todo/`, so the poller looks at that file instead. It has no `depends:` line and its
   `repo:` is a folder, so it can start.
3. The poller moves the endpoint file to `doing/` and opens its tab. The button file stays in `todo/`.
4. Claude solves the endpoint issue and adds `## Result` to its file. You close the tab.
5. The poller moves the endpoint file to `done/`.
6. The poller takes the button file again. Its dependency is in `done/` and has `## Result`, so it starts.

## The rules, as built

The poller takes the files in `todo/` in name order, as before. For each file:

| The file's `depends:` line names a file that is | The poller does |
|---|---|
| (no `depends:` line) | starts the file, exactly as before |
| in `done/`, with a `## Result` section | counts it as fulfilled, and looks at the next name |
| in `todo/` | looks at that file instead, by the same rules; if it can start, it starts first |
| in `todo/`, but that file can't start | leaves both in `todo/`, tells you once, takes the next file |
| in `todo/`, and the two depend on each other | the same; the reason names the circle |
| in `done/`, without `## Result` | the same; add the section, or move the file back to `todo/` |
| in none of the folders | the same |
| in `todo/`, changed less than 3 seconds ago | waits: it may still be being written |

- **A dependency is pulled forward.** With `a` (depends on `c`), `b` and `c` in `todo/`, the order is `c`, `a`,
  `b`: `a` is first by name, so what it needs is solved first.
- **A name with a folder in front is accepted** (`done/x.md`); only the file's name is used.
- **A file moved into `done/` twice gets a number** (`x-2.md`, from the queue as it was). `depends: x.md` means
  `x.md` only.
- **`tos chief ls`** shows `(after <file>)` beside an issue that waits for another in `todo/`, and
  `(skipped: <reason>)` beside one that can't start.

## Options considered

| Question | Chosen (by the user) | Not chosen |
|---|---|---|
| How the line names the other issue | `depends:` with the whole file name | the name without its date (two issues can share it); `after:` |
| When a dependency is fulfilled | in `done/` with `## Result` | in `done/` only: that means only that the tab closed |
| A dependency that can't be met | the issue waits, you are told once | start it anyway with a warning |
| How many | several, separated by commas | exactly one |

## Steps

1. `crates/tos/chief/chief.py`: `front_matter` (the lines between the two `---`), `issue_depends`,
   `find_issue`, `has_result`, `next_issue` (the table above), and `issues_step` and `cmd_ls` use them.
   `read_issue` still returns the folder and the title.
2. Tests in `crates/tos/chief/tests/test_chief.py`, in the class `Issues`: one for each row of the table.
3. Docs: `docs/chief.md`, `README.md`, `crates/tos/chief/issues-CLAUDE.md` (the guide for the Claude that writes
   issue files), and a note in [the issue queue's plan](2026-12-27-issue-queue.md).
4. `~/tos-issues/CLAUDE.md` was the same as the shipped guide, so it gets the new guide too. `tos chief` never
   overwrites that file by itself.

## Checked (2026-12-27)

- Python tests, `python3 -m unittest discover -s crates/tos/chief/tests`: 66 tests. The 22 in the class `Issues`
  pass, 8 of them new: the button and endpoint example, a chain, several dependencies, `done/` without
  `## Result`, each reason an issue waits (said once), a dependency still being written, the `depends:` line's
  forms, and `tos chief ls`. Every class but `Zellij` passes.
- The 7 `Zellij` tests fail, as they did before this change: this machine's zellij doesn't run a new tab's
  command ([the issue queue's plan](2026-12-27-issue-queue.md), "Not checked").
- `cargo test --offline -p tos --test chief`: 3 pass, including `the_poller_works_through_the_issue_queue`,
  which runs the queue as `tos chief` does, with an issue that has no `depends:` line.
- `cargo test --offline -p tos --bin tos chief` and `cli_docs`: pass.

**Not checked:** two issues with a `depends:` line in a real session with a real Claude. The poller that is
running now is the installed `tos`, which holds the old script.

**Running the tests from a tab that `tos chief` opened** needs four more variables cleared than `CLAUDE.md`
says, or the tests read your own `chief.env`:
`env -u TOS_SESSION -u TOS_PANE_ID -u TOS_CHIEF_CONFIG -u TOS_CHIEF_TAB -u TOS_CHIEF_TOS -u TOS_CHIEF_STATE`.

## Left for you

**Done 2026-12-27, at your request:** `cargo build --release`, the commit, the push to `main`, and the version
0.4.22 with its tag `v0.4.22`, which makes GitHub publish the release.

1. `tos chief stop` and `tos chief start`, once the `tos` on your `PATH` is 0.4.22 (`tos update`): the script
   is inside the `tos` program, so the running poller has the old one until then.
