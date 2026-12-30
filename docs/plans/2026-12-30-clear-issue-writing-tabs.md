# Plan: a tab where an issue was written clears itself, or closes

**Date:** 2026-12-30 · **Status:** built, for tos 0.4.31, and tried with the real Claude Code ·
**Issue:** `~/tos-issues`, `2026-12-30-0939-termos-clear-or-close-tos-issues-tab-after-issue.md` ·
**Finding:** [typing /clear from a hook, and reading the input box](../findings/2026-12-30-clear-issue-writing-tabs.md) ·
**Related:** [the issue queue](2026-12-27-issue-queue.md)

## Decision

`tos claude`, started in the folder `ISSUES_DIR` names, gives Claude Code one more hook, `tos chief hook queue`. When
a reply that wrote an issue ends, the hook starts `tos chief clear-later` in the background. That waits 60 seconds
(`ISSUE_CLEAR_SECS`), gives up if the user typed anything, and then types `/clear`, or closes the tab if another tab
in the same session is fresh.

## Example

Tabs A and B are both writing issues, and finish at the same moment.

```
┌──────────────────────┐ 1. SessionStart, UserPromptSubmit,  ┌───────────────────────┐ 2. notes ┌────────────────────┐
│ tab A: claude        │    PostToolUse, Stop                │ tos chief hook queue  │ ───────▶ │ issue-writers.json │
│ tab B: claude        │ ──────────────────────────────────▶ └──────────┬────────────┘          └─────────▲──────────┘
└──────────▲───────────┘                                                │ 3. starts, after a Stop         │
           │ 4. reads the screen each second                 ┌──────────▼────────────┐ 5. who is fresh?   │
           │ 6. types /clear, or closes the tab              │ tos chief clear-later │ ───────────────────┘
           └──────────────────────────────────────────────── │ (one for A, one for B)│
                                                             └───────────────────────┘
```

A's `clear-later` takes a lock, finds no fresh tab, clears A, and keeps the lock until A's `SessionStart` has said
that it is fresh. B's then gets the lock, finds A fresh, and closes B.

## Choices

| Question | Choice |
|---|---|
| Which reply counts | One that wrote a new issue, or changed an issue the same conversation wrote. An answer to a question doesn't, so asking one within the 60 seconds keeps the conversation. |
| How a written issue is known | `PostToolUse`: `Write` and `Edit` by path. For `Bash`, the command names the file (the date in front may be `$(date ...)`) and the file changed while it ran. A list of `todo/` alone would credit one tab with another's issue. |
| What "typed anything" is | A message (`UserPromptSubmit`), or text that isn't dim in the input box at any look, one each second. No input box three times in a row, as with a menu open, also counts. |
| Claude goes on by itself, such as after a background command | The wait starts again when that reply ends. |
| A tab the user has split | Cleared, never closed, so that nothing else in it is lost. |
| Claude has exited | Nothing: `/clear` would go to the shell. The pane's command is checked first: Claude's own command line, or `tos claude` as the command the tab was opened with. |
| Fresh tabs in other sessions | Not counted. |

## Options considered

- **The hook for every `tos claude`.** Python would start at each prompt and tool call everywhere. Instead the
  queue's folder has a settings file of its own, `claude/settings-issues.json`, which also marks its tabs.
- **Tell Claude in the queue's `CLAUDE.md` to clear itself.** Claude can't run `/clear`, and wouldn't know about a draft.

## Steps

1. `agents.rs`: `in_issue_queue`, `watch_queue`, and `typed_command` for both settings files.
2. `chief.py`: `writer_hook`, `input_box`, `cmd_clear_later`; the setting `ISSUE_CLEAR_SECS`.
3. Tests: a stand-in for Claude Code in a real tos session, one test for each case of the issue.
4. `docs/chief.md`, `config.example.env`.
5. The issue's cases with the real Claude Code. This found that a tab opened with `tos claude` as its command, as
   termos-mobile does, was never cleared: tos reports the command it was opened with, not Claude's. Fixed.
