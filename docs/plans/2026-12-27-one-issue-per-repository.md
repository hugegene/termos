# Plan: the issue queue solves issues for different repositories at the same time

**Status:** built and tested; not committed, not released · **Date:** 2026-12-27 ·
**Code changes:** `crates/tos/chief/chief.py` (`issue_plan`, `issues_step`, `next_issue`, `cmd_ls`) ·
**Builds on:** [the issue queue](2026-12-27-issue-queue.md), [issue dependencies](2026-12-27-issue-dependencies.md) ·
**Findings:** none. Nothing here depended on a measurement: the user decided what is wanted, and the facts
about the code were read from `chief.py`.

## Decision

The issue queue of `tos chief` used to solve one issue at a time, whatever folder each issue named on its
`repo:` line. Now the poller opens a tab for **every issue in `todo/` whose folder has no issue being solved**,
so issues for different folders are solved at the same time, each by its own `tos claude`. Two issues for the
same folder are never in `doing/` together.

Everything else about the queue is as it was: the order is by file name, a `depends:` line is honoured, closing
a tab is what says "done", and issue tabs don't count toward `MAX_JOBS`.

Four choices the user had not made. Each is the smallest change; say so if you want another.

| Question | Chosen | Not chosen, and why |
|---|---|---|
| What counts as the same repository | The same folder on the `repo:` line, after `~`, `.`, `..` and symbolic links are resolved (`os.path.realpath`). `~/termos` and `/home/hugegene/termos` are the same. | **Any folder inside one git repository, or a git worktree of it:** needs a `git` call for each file on every look (every 5 seconds), and a worktree is exactly how two Claudes can work on one repository safely, so treating worktrees as one would forbid the safe case. |
| A limit on how many issues are solved at once | None: one tab for each folder that has an issue waiting. | **A setting such as `MAX_ISSUES`:** nobody asked for it, and the number of folders you write issues for is already small. It is one line in `issue_plan` to add later. |
| An issue that waits for its `depends:` issue in another folder | It **keeps its folder's place**: a later issue for the same folder waits behind it. | **Letting the later issue go first:** the order within a folder would stop being the order of the names, which is the rule the queue has had from the start. |
| Two issues whose tab names are the same (`iss-` and the first 24 characters of the name) | The second waits for the first, even when their folders differ. | **Longer or numbered tab names:** the tab's name is how the poller knows that an issue is still being solved, and a tab that is already open can't be renamed safely. Waiting costs nothing and is rare. |

## Example

`doing/` is empty, and `todo/` holds three files:

```
2026-12-27-1600-termos-fix-the-help-text.md      repo: ~/termos
2026-12-27-1601-claude-plugins-add-a-logo.md     repo: ~/claude-plugins
2026-12-27-1602-termos-rename-a-command.md       repo: ~/termos
```

```
 ┌──────────────────┐  1. reads todo/ in name order                ┌────────────────────────┐
 │ poller tab:      │ ───────────────────────────────────────────▶ │ ~/tos-issues           │
 │ tos chief poll   │  2. moves …-fix-the-help-text.md to doing/   │  todo/  doing/  done/  │
 │                  │  3. moves …-add-a-logo.md to doing/          │                        │
 │                  │ ───────────────────────────────────────────▶ │                        │
 │                  │  6. moves …-fix-the-help-text.md to done/,   │                        │
 │                  │     and …-rename-a-command.md to doing/      │                        │
 │                  │ ───────────────────────────────────────────▶ └────────────────────────┘
 │                  │
 │                  │  2. opens the tab     ┌──────────────────────────────────────────────┐
 │                  │ ────────────────────▶ │ tab iss-termos-fix-the-help-text             │
 │                  │  5. sees it is closed │ tos claude in ~/termos                       │
 │                  │ ◀──────────────────── └──────────────────────────────────────────────┘
 │                  │  3. opens the tab     ┌──────────────────────────────────────────────┐
 │                  │ ────────────────────▶ │ tab iss-claude-plugins-add-a-logo            │
 │                  │                       │ tos claude in ~/claude-plugins               │
 │                  │                       └──────────────────────────────────────────────┘
 │                  │  6. opens the tab     ┌──────────────────────────────────────────────┐
 │                  │ ────────────────────▶ │ tab iss-termos-rename-a-command              │
 └──────────────────┘                       │ tos claude in ~/termos                       │
                                            └──────────────────────────────────────────────┘
```

1. The poller reads `todo/` in name order.
2. The help-text issue is for `~/termos`, and nothing is being solved there. The poller moves it to `doing/`
   and opens its tab.
3. In the same look, the logo issue is for `~/claude-plugins`, which is free too. It moves to `doing/` and gets
   its tab.
4. The rename issue is for `~/termos`, where the help-text issue is being solved. It stays in `todo/`.
   `tos chief ls` shows it with `(after 2026-12-27-1600-termos-fix-the-help-text.md)`. Nothing is logged and no
   notification is sent: waiting is not an error.
5. You say "close the tab" in the help-text issue's tab. The logo issue's tab is still open.
6. Within 5 seconds the poller sees that the tab is gone, moves the help-text issue to `done/`, and, because
   `~/termos` is now free, moves the rename issue to `doing/` and opens its tab.

## How it works

`issue_plan` (new) goes through `todo/` once and says, for each file, one of three things. Both the poller
(`issues_step`) and `tos chief ls` use it, so `ls` shows what the poller will do.

- **start**, and which issue: the file itself, or first an issue its `depends:` line names.
- **wait**, and for which issue: one in `doing/`, or one earlier in `todo/`.
- **skip**, and why: it can't start (no `repo:` line, a dependency that can't be met). Only this is logged and
  notified, once, as before.

It keeps a table of which issue has each folder. The issues in `doing/` have theirs from the start. An issue
that starts takes its folder; an issue that waits takes its own folder too, if it is free, which is what keeps
the order within a folder.

Two things changed around it:

- `next_issue` used to raise an error, "it depends on …, which is being solved", when a dependency was in
  `doing/`. Only `tos chief ls` could meet it, since the poller never looked at `todo/` while `doing/` had a
  file. Now the poller meets it all the time, so `next_issue` returns the file in `doing/` instead, and the
  caller treats it as "wait for this one".
- `issues_step` used to open at most one tab each time it ran. Now it opens every tab the plan says to start,
  in one look.

## Steps

1. `chief.py`: `issue_plan`, and `issues_step` and `cmd_ls` built on it; `next_issue` returns a dependency
   that is being solved. Done.
2. Tests in `crates/tos/chief/tests/test_chief.py`: the example above; the same folder written three ways; an
   issue found in `doing/` when the poller starts; a dependency in another folder; two issues with one tab
   name; what `ls` prints. Done.
3. The places that said "one at a time": `chief.py`'s help text, `crates/tos/src/main.rs` (and the generated
   `docs/cli/`), `docs/chief.md`, `README.md`, `CLAUDE.md`, `site/index.html`,
   `crates/tos/chief/issues-CLAUDE.md`, the caption in `scripts/demo/chief.py`, and a note in the issue queue's
   plan. Done.

## Left for you

- `~/tos-issues/CLAUDE.md` is your queue's own copy of the guide. It is updated with the same two sentences.
- `docs/images/chief-demo.gif` still shows the old caption, "One issue at a time: the next one waits until you
  close this tab". The caption in `scripts/demo/chief.py` is corrected; the animation changes when you record
  it again with `python3 scripts/demo/chief.py`.
- The poller that is running now still has the old code. It takes the new code when `tos` is built and
  `tos chief stop` and `tos chief start` are run.
