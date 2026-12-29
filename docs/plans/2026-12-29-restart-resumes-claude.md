# Plan: a restarted session resumes Claude's conversations

**Date:** 2026-12-29 · **Status:** built, for tos 0.4.27 ·
**Issue:** `~/tos-issues`, `2026-12-29-0902-termos-restart-resumes-claude-conversations.md` ·
**Finding:** [what a `SessionStart` hook is told, and what `--resume` brings back](../findings/2026-12-29-claude-session-start-hook.md)

## Decision

`tos claude` gives Claude a second hook, for `SessionStart`, that runs the same `tos hook --agent claude`. It tells
the session's server which conversation the pane's Claude is in. The server saves that with the pane, and a restored
pane has `tos claude --resume ID` typed at its prompt in place of the long `claude --settings …` line. It
runs without waiting for Enter (changed on 2026-12-29, for tos 0.4.28, at the user's request: in 0.4.27 it waited, as
every other restored command still does without `-f`). It is safe to run unasked because it only opens the
conversation and sends no message. A `tos claude` with nothing to resume, or whose conversation isn't known, waits.
It is the same after `tos restart` and after attaching to an ended session.

An issue's tab of `tos chief` comes back as `tos chief run-issue FILE --resume ID`: the script starts Claude in that
conversation without sending the first message again, and still closes the tab when Claude exits.

## Example

Session `main` has two tabs in `~/jieeostocks`, each with a `tos claude`. In the first the user typed `/clear` an
hour ago and has talked since. The user types `tos restart`.

```
┌──────────────────────────┐ 1. SessionStart, as JSON  ┌──────────────────────────┐
│ claude, in the first tab │ ────────────────────────▶ │ tos hook --agent claude  │
│ (after /clear)           │                           └────────────┬─────────────┘
└──────────────────────────┘                                        │ 2. pane, CLAUDE_PID,
              ▲                                                      │    conversation 7c1e…,
              │ 6. runs: Claude, with conversation 7c1e…            ▼    its transcript file
┌─────────────┴────────────┐ 5. typed: tos claude      ┌──────────────────────────┐
│ the restored pane,       │    --resume 7c1e…         │ server of session "main" │
│ a shell in ~/jieeostocks │ ◀──────────────────────── │                          │
└──────────────────────────┘                           └──────┬────────────▲──────┘
                                                 3. saved     │            │ 4. read by
                                                              ▼            │    the new server
                                                       ┌───────────────────┴──────┐
                                                       │ sessions/main.json       │
                                                       │ command + conversation   │
                                                       └──────────────────────────┘
```

1. `/clear` starts a new conversation, so Claude Code runs the hook again, with the new id.
2. The server accepts it only if the process `CLAUDE_PID` is in the process group that has the pane's terminal. A
   `claude` that the pane's Claude runs with its `Bash` tool is in another group, and is ignored.
3. The conversation is saved only while that same process group still has the terminal, so one that ended isn't
   given to the next program in the pane.
4. The new server sees that the saved command has tos's own settings file, so `tos claude` started it.
5. It types `tos claude --resume 7c1e…`. Going through `tos claude` gives Claude its hooks and instructions again.
   The second tab gets its own id the same way.
6. It runs, and the conversation is open.

## What is typed

| Saved | Typed |
|---|---|
| `tos claude --model opus "plan the export"`, conversation known | `tos claude --resume ID --model opus` |
| the same, nothing was ever said (no transcript file) | `tos claude --model opus` |
| the same, conversation not known | `tos claude --model opus 'plan the export'` |
| `tos chief run-issue FILE`, conversation known | `tos chief run-issue FILE --resume ID` |
| the same, nothing was ever said | `tos chief run-issue FILE` |

Once the conversation is known, the first prompt goes, because it was already sent, and so do the options that
choose a conversation (`--continue`, `--resume`, `--session-id`, `--fork-session`, `--from-pr`) or make a worktree
(`--worktree`, `--tmux`; resuming goes back to the worktree by itself). To tell a prompt from an option's value, tos
has a list of the options of Claude Code 2.1.358 that take one. A word after an option it doesn't know counts as a
prompt: Claude then says that the option lacks its value, which is better than sending a prompt twice.

## Options considered

- **Read `~/.claude/sessions/<pid>.json`.** No hook needed, but it is Claude Code's private file, and under
  `tos chief` the server would have to search for Claude's process. Rejected for the documented hook.
- **Give each Claude an id with `--session-id`.** Wrong after `/clear`. Rejected.
- **`claude --continue`.** Wrong for one of two tabs in a folder. Rejected.
- **Keep the ids in files.** They would have to be cleaned up and could go stale. The server knows its panes already.

## Steps

1. `agents.rs`: the hook, `tos hook` for `SessionStart`, and `typed_command`.
2. `protocol.rs`, `server/`: the action `AgentConversation`, last in its list, so the protocol's version stays. A
   server of an older tos refuses it, and the hook ignores that.
3. `persist.rs`: `conversation` in a saved pane, and what is typed.
4. `chief.rs` and `chief.py`: `run-issue FILE --resume ID`, and the hook in the issue tabs' settings file.
5. Tests in each, one end to end with a stand-in for Claude, and a try with the real one. Docs.

## Limits

- **The first restart after the update** still starts new conversations: the running Claudes have no such hook.
- **A command typed but not run is not saved,** as before: restarting twice without pressing Enter in between loses it.
- **Claude waits for you after resuming.** Work that the restart interrupted goes on when you say so.
- **Pull request tabs** (`tos chief run …`) run plain `claude`, not `tos claude`, and still start afresh.

## Checked

For 0.4.27, where the command waited for Enter (the two tests now check that it runs by itself):

- With the real Claude Code 2.1.358: two tabs in one folder, "melon" in one; "lemon", `/clear`, "grape" in the other.
  After `tos kill` and `tos attach`, each had its own `tos claude --resume ID --model haiku` typed, and Enter brought
  back "grape" and "melon", each in its tab.
- `a_restored_tab_resumes_its_own_claude_conversation` in `crates/tos/tests/e2e.rs`, with a stand-in for Claude: the
  same, and a Claude run as a command by the pane's own, a conversation with nothing said, and a second restart.
- `a_restarted_session_brings_an_issues_conversation_back` in `crates/tos/tests/chief.rs`, also with a stand-in: two
  restarts with `-f`, the first message sent once, and the tab closed when Claude exits.
- Not run: macOS, and a real Claude in an issue's tab.
