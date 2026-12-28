# Plan: the script of `tos chief` after a session restart

**Date:** 2026-12-29 · **Status:** built, for tos 0.4.25 ·
**Issue:** `~/tos-issues`, `2026-12-29-0051-termos-restored-poller-loses-chief-settings.md` ·
**Finding:** [a poller that a restarted session brings back twice has lost its settings](../findings/2026-12-29-restored-poller-loses-settings.md) ·
**Related:** [`tos chief` inside termos](2026-12-27-chief-in-termos.md), [`tos restart`](2026-12-27-restart-session-from-inside.md)

## Decision

`tos chief ARGS` turns itself into `python3 ~/.local/share/termos/chief/chief.py ARGS` and tells that script
where the user's settings, its state folder and `tos` are, with three variables (`TOS_CHIEF_CONFIG`,
`TOS_CHIEF_STATE`, `TOS_CHIEF_TOS`). A restarted session types, in each pane, the command line of the program
that was running there. For a poller that a restart had already brought back once, that command line is Python's,
so the second restart ran the script without `tos chief` and without the variables: it looked for its settings
beside itself, found none, and polled with nothing to do and nothing said
([finding](../findings/2026-12-29-restored-poller-loses-settings.md)).

Three changes, one for each thing that was wrong:

1. **A restored session types `tos chief ARGS`** where the saved command is `python3 <tos's data
   folder>/chief/chief.py ARGS`. The poller, an issue's tab and a pull request's tab all come back as the
   command that sets the variables. This is the change the issue asks for.
2. **`tos`'s copy of the script never runs without the variables.** `tos chief` writes a fourth file beside the
   script, `tos-path`, holding the path of the `tos` that wrote it. The script, started by its own file name with
   that file beside it and no `TOS_CHIEF_TOS`, starts again as `tos chief ARGS`. So a command line that some
   other route brings back (the shell's history, a line copied from `ps`, a command an older `tos` typed and
   left waiting for Enter) gives the same poller, and never a silent one with no settings.
3. **`tos chief stop` and `tos chief start` find a poller that came back.** They look for the poller's command
   in its tab's pane, and now know both of its forms: `tos chief poll`, and `python3 …/chief.py poll` once a
   shell started it.

## Example

The user's session `main` has the poller in its tab `tos-chief`, and has been restarted once before, so the
poller there is a command a shell started. The user types `tos restart -f`.

```
 session "main", before                     sessions/main.json                 session "main", after
┌──────────────────────────────┐           ┌───────────────────────────┐      ┌───────────────────────────────┐
│ tab tos-chief                │ 1. saved  │ tab tos-chief:            │      │ tab tos-chief                 │
│  shell                       │ ────────▶ │  ["python3",              │      │  shell                        │
│   └ python3 …/chief.py poll  │           │   "…/chief/chief.py",     │      │   └ 3. tos chief poll         │
│     (a poller that works)    │           │   "poll"]                 │      │        │ 4. becomes, with the │
└──────────────────────────────┘           └─────────────┬─────────────┘      │        ▼    three variables   │
                                                         │ 2. read by the     │     python3 …/chief.py poll   │
                                                         │    new server      │        │                      │
                                                         └──────────────────▶ └────────┼──────────────────────┘
                                                                                       │ 5. reads
                                                                                       ▼
                                                                    ~/.config/termos/chief.env, and writes
                                                                    its log in ~/.local/state/termos/chief/
```

1. Ending the session saves each pane. For the poller's pane that is the command line of the shell's foreground
   program: `python3 /home/u/.local/share/termos/chief/chief.py poll`.
2. The new server reads the file and makes a shell for the pane.
3. Before typing the saved command, it sees that the second word is the script in its own data folder and the
   first is a Python, and types `/home/u/.local/bin/tos chief poll` instead (change 1). `-f` adds Enter.
4. `tos chief poll` writes the script if it changed, and becomes `python3 …/chief.py poll` with the three
   variables.
5. The poller reads `~/.config/termos/chief.env` and logs "issue queue: ~/tos-issues; looked at every 5s", as
   one started by `tos chief start` does.

Later the user types `tos chief stop`. The pane's command reads `python3 …/chief.py poll`; `stop` now takes that
for the poller too (change 3), closes the tab and says "poller stopped".

And if `python3 …/chief.py poll` is run as it stands, for example from the shell's history (change 2):

```
 shell                          chief.py (tos's copy)                  tos                       chief.py
┌──────────────────────┐  1.   ┌──────────────────────────────┐  3.   ┌───────────────────┐  4. ┌──────────────────┐
│ python3 …/chief.py   │ ────▶ │ no TOS_CHIEF_TOS, and        │ ────▶ │ tos chief poll    │ ──▶ │ with the three   │
│   poll               │       │ tos-path is beside it        │ exec  │ (the same process)│ exec│ variables: polls │
└──────────────────────┘       │ 2. reads tos-path:           │       └───────────────────┘     └──────────────────┘
                               │    /home/u/.local/bin/tos    │
                               └──────────────────────────────┘
```

## Options considered

- **Only make the script cope (change 2 alone).** It covers every route, but not the first restart after
  `tos update`: the script in the data folder is still the old one until some `tos chief` command of the new
  version has run, and the restored command line would run that old script. Typing `tos chief …` (change 1)
  writes the new script before running it. Kept as the second layer, not the only one.
- **Only change what is typed (change 1 alone).** Enough for a restart. It leaves the script able to run from
  `tos`'s folder with no settings and no word about it, which is what made this take 77 minutes to notice.
  Change 2 is small, so both.
- **Change what the session saves, or what `list-panes` reports, to `tos chief poll`.** Then nothing else would
  need to know the Python form. But a session saved by an older `tos` holds the Python form already, so the
  restore has to recognise it anyway; and `list-panes` would name a command line that no process has. Rejected:
  the save and the list stay as the system reports them.
- **Have `tos chief` stay as the parent of Python instead of becoming it,** so that the foreground program is
  `tos chief poll` by itself. No special case anywhere, but one more process for every chief tab and hook, which
  must pass signals on and never leave Python behind holding the poller's lock. Rejected as more to get wrong.
- **Give the script its three places as arguments, not variables,** so that the command line carries them.
  Rejected: a long line to type back, and it would still name the `tos` and folders of the day it was saved.
- **Let the script work out the settings file's place itself.** That is `tos`'s rule (`paths.rs`, with
  `XDG_CONFIG_HOME` and `TOS_STATE_DIR`), and a second copy of it in Python could drift. Rejected: the script
  asks `tos` by starting again through it.

## Steps

1. `crates/tos/src/chief.rs`: `typed_command`, which gives `tos chief ARGS` for a saved
   `python… <data folder>/chief/chief.py ARGS`; and the fourth file, `tos-path`, in what `tos chief` writes.
2. `crates/tos/src/server/persist.rs`: `restore_pane` types what `typed_command` gives.
3. `crates/tos/chief/chief.py`: start again through `tos chief` (`through_tos`), and `polling` knows both forms.
4. Tests:
   - `chief.rs`: the fourth file; which command lines `typed_command` changes.
   - `crates/tos/chief/tests/test_chief.py`: a copy with `tos-path` beside it starts the `tos` it names, or the
     one on `PATH`, or stops with a message; `polling` with both forms.
   - `crates/tos/tests/chief.rs`: a session with the poller in it, restarted twice. Each time the poller reads
     its settings and logs in the state folder; `start` finds it and `stop` closes it; and the script run by its
     file name reads the settings too.
5. `docs/chief.md`: what comes back after a restart, and the new file.

## Checked

- The two restarts of the finding, run again with the change: the poller reads its settings each time, logs in
  the state folder, and `start` and `stop` find it
  ([finding, "After the change"](../findings/2026-12-29-restored-poller-loses-settings.md#after-the-change)).
- The new test in `crates/tos/tests/chief.rs` fails without change 1 (the screen shows
  `python3 …/chief.py poll`) and without change 3 (`start` says "a poller is already running, but not in a
  tab"), and passes with them.
- `cargo test --workspace`, `cargo clippy … -D warnings` and the script's Python tests pass on Linux. macOS was
  not run; the part that differs there, which name a Python gives itself, is covered by a unit test with the
  name macOS's framework Python has, which is an **estimate** of what `ps` shows there.

## Not changed

- **An issue found in `doing/` with no tab when a poller starts** still goes back to `todo/` and is solved again
  (`issues_step`). On 2026-12-29 that happened to an issue that was already finished, because its tab had been
  closed while no working poller was watching. With the poller working after a restart, a closed tab is seen.
- **A session saved before this change** needs nothing done: the restore recognises the Python form in it.
