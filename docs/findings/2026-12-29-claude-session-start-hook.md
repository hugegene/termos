# What Claude Code tells a `SessionStart` hook, and which conversations `--resume` brings back

**Date:** 2026-12-29 · **For:** [a restarted session resumes Claude's conversations](../plans/2026-12-29-restart-resumes-claude.md)

## Question

After `tos restart`, a tab that ran `tos claude` should come back with its own conversation. The plan depends on:

1. Can a hook learn the conversation's id, also after `/clear`, `/resume` and `/branch`?
2. Can the hook tell which Claude it belongs to, so that a Claude started by another Claude isn't mistaken for it?
3. What does `claude --resume ID` do with a conversation in which nothing was said, and in another folder?

## Method

Linux 6.8.0-155, Claude Code 2.1.358, `--model haiku`, `target/release/tos` 0.4.26. Interactive Claudes in throwaway
`tos` sessions (their own `TOS_SOCKET_DIR` and `TOS_STATE_DIR`, environment emptied with `env -i`), in an empty
folder `w`, started as `claude --settings set.json --model haiku …`. `set.json` has one hook for `SessionStart` and
one for `SessionEnd`; both append their standard input, `$CLAUDE_PID` and
`ps -o pid,ppid,pgid,sid,tpgid,args` to a log. Text was typed with `tos action write-chars`.

## Results

The hook's standard input at the start (shortened: `…` stands for folders):

```
{"session_id":"3019d0db-…","transcript_path":"/home/hugegene/.claude/projects/…-w/3019d0db-….jsonl",
 "cwd":"…/w","scratchpad_dir":"…","hook_event_name":"SessionStart","source":"startup","model":"claude-haiku-5-5"}

CLAUDE_PID=160537
    PID    PPID    PGID     SID   TPGID COMMAND
 160537  160484  160537  160484  160537 claude --settings …
 160851  160537  160851  160851      -1 /bin/sh -c …/hook.sh
```

`SessionStart` in the cases tried:

| What was done | `source` | `session_id` |
|---|---|---|
| `claude` | `startup` | new |
| `/clear` | `clear` | new |
| `claude --resume ID` | `resume` | ID, the same |
| `/branch` | `fork` | new: the branch, which is the one on screen |

`claude --resume ID`:

| The conversation | What happened |
|---|---|
| one answer in it | resumed, with its text on the screen |
| after `/clear`, nothing said since | its `.jsonl` file existed; resumed, empty |
| started, nothing said, session ended | no `.jsonl` file was ever written |
| an id with no `.jsonl` file | `No conversation found with session ID: …`, back at the shell |
| from a subfolder of its folder, or an unrelated folder | resumed |
| made with `claude -w foo`, resumed from the repository without `-w` | resumed, in the worktree `foo` |
| with `--permission-mode auto --add-dir DIR --model haiku -n iss-x` before `--resume ID` | resumed, named `iss-x` |

A command that Claude's `Bash` tool runs is in a process group and session of its own (PGID 163986, where the
Claude that ran it had 159179). The Claude of a `tos chief` issue tab is in the process group of the script that
started it (PID 159193, PGID 159179), and that group has the terminal (TPGID 159179).

## Conclusions

1. `SessionStart` is enough: it runs each time the conversation on the screen becomes another one.
2. `CLAUDE_PID` in the hook's environment is the hook's own Claude. If that process is in the group that has the
   pane's terminal, it is the pane's Claude, directly or under `tos chief`. One run by its `Bash` tool isn't.
3. A conversation can be resumed exactly when its transcript file exists.

Not known: whether `CLAUDE_PID` is there in much older versions of Claude Code, and anything about macOS.
