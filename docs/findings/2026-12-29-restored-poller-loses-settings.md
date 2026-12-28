# A poller that a restarted session brings back twice has lost its settings

**Date:** 2026-12-29 · **Issue:** `~/tos-issues`, `2026-12-29-0051-termos-restored-poller-loses-chief-settings.md` ·
**Plan:** [the script of `tos chief` after a restart](../plans/2026-12-29-restored-poller-settings.md)

## Question

The issue says that after a session restart the poller of `tos chief` came back as
`python3 ~/.local/share/termos/chief/chief.py poll`, without the three variables `tos chief` gives the script
(`TOS_CHIEF_TOS`, `TOS_CHIEF_CONFIG`, `TOS_CHIEF_STATE`), and so read no settings.

What needed measuring, because the fix depends on it:

1. Which restart loses the variables: every one, or only some? The pane of a poller that `tos chief start`
   opened is saved as `tos chief poll`, which sets them.
2. What `tos chief stop` and `tos chief start` do with a poller that came back. The issue only read the code.

## Method

Machine: Linux 6.8.0-155, `tos 0.4.24 (extension API 2)` built from commit `1e8ddbe` (`target/debug/tos`),
Python 3 on `PATH`.

A throwaway home, so nothing of the user's is read or written: every folder `tos` uses is inside `$H`, the
sockets in `$SK`, `gh` and `claude` are stand-ins in `$H/bin`, and GitHub's address is a closed port.

```sh
S=<scratch folder>; H=$S/home; SK=$S/sk; SESSION=chiefr
t() { env -u TOS_SESSION -u TOS_PANE_ID -u TOS_CHIEF_TAB -u TOS_CHIEF_TOS -u TOS_CHIEF_CONFIG -u TOS_CHIEF_STATE \
        HOME=$H XDG_DATA_HOME=$H/data XDG_CONFIG_HOME=$H/config XDG_STATE_HOME=$H/state \
        TOS_STATE_DIR=$H/state/termos TOS_SOCKET_DIR=$SK TOS_CHIEF_GITHUB_API=http://127.0.0.1:9 \
        SHELL=/bin/sh PATH=$H/bin:$PATH ~/termos/target/debug/tos "$@"; }
# $H/config/termos/chief.env:
#   SESSION=chiefr  GH_USER=tester  POLL_SECS=3600  ISSUES_DIR=$H/queue  ISSUE_POLL_SECS=1

t chief start                    # the poller, in the tab tos-chief
t kill chiefr                    # ends the session, which saves it
t attach -b -f chiefr            # first restore; -f runs the commands that were running
t chief stop; t chief start
t kill chiefr
t attach -b -f chiefr            # second restore
```

After each step: `t -s chiefr action list-panes -j -c -s -t` (the field `pane_command`), the `command` of each
pane in `$H/state/termos/sessions/chiefr.json`, and for the poller's process `/proc/<pid>/environ`.

## Results

What the poller's pane runs (`pane_command`), and what the session file holds for it (`command`):

```
== start
tos-chief | /home/hugegene/termos/target/debug/tos chief poll
== kill (saves)
tos-chief | ['/home/hugegene/termos/target/debug/tos', 'chief', 'poll']
== first restore, commands run
tos-chief | python3 …/repro/home/data/termos/chief/chief.py poll
-- stop/start after first restore
poller not running
tos chief: a poller is already running, but not in a tab of tos session 'chiefr'. Stop it, then tos chief start again
exit 1
== kill (saves)
tos-chief | ['python3', '…/repro/home/data/termos/chief/chief.py', 'poll']
== second restore, commands run
tos-chief | python3 …/repro/home/data/termos/chief/chief.py poll
```

The log in the state folder, `$H/state/termos/chief/chief.log`, after the second restore. The first two lines
are from `tos chief start`, the next two from the first restore, and the second restore added none:

```
2026-12-29 00:55:02  poller started as @tester; activity after 2026-12-28T16:55:02Z counts; every 3600s
2026-12-29 00:55:02  issue queue: ~/queue; looked at every 1s
2026-12-29 00:55:06  poller started as @tester; activity after 2026-12-28T16:55:06Z counts; every 3600s
2026-12-29 00:55:06  issue queue: ~/queue; looked at every 1s
```

The poller's process after the second restore, the `TOS_` variables in `/proc/61729/environ`:

```
TOS_SOCKET_DIR=…/repro/sk
TOS_CHIEF_GITHUB_API=http://127.0.0.1:9
TOS_STATE_DIR=…/repro/home/state/termos
TOS_SESSION=chiefr
TOS_PANE_ID=2
```

Its lock was beside the script, not in the state folder:

```
…/repro/home/data/termos/chief/:   chief.py  config.example.env  issues-CLAUDE.md  poller.lock
…/repro/home/state/termos/chief/:  chief.log  poller.lock  started
```

Its pane's screen:

```
$ python3 /tmp/…/repro/home/data/termos/ch
ief/chief.py poll
```

## Conclusions

- **The first restart is harmless to the settings; the second loses them.** It takes two, because of how a pane's
  command is found (`TermPane::running_command`, `crates/tos/src/server/pane.rs`):

```
 tos chief start                first restart                      second restart
┌─────────────────────────┐    ┌───────────────────────────────┐  ┌───────────────────────────────┐
│ tab tos-chief           │    │ tab tos-chief                 │  │ tab tos-chief                 │
│ the pane's own program: │    │ the pane's own program: a     │  │ a shell, where tos types      │
│   tos chief poll        │    │ shell, where tos types        │  │   python3 …/chief.py poll     │
│ which became            │    │   tos chief poll              │  │                               │
│   python3 chief.py poll │    │ which becomes                 │  │ no `tos chief` in between, so │
│   + the three variables │    │   python3 chief.py poll       │  │ none of the three variables   │
│                         │    │   + the three variables       │  │                               │
│ saved as:               │    │ saved as:                     │  │ saved as:                     │
│   tos chief poll        │    │   python3 …/chief.py poll     │  │   python3 …/chief.py poll     │
│ (what the pane was      │    │ (the command line of the      │  │                               │
│  started with)          │    │  shell's foreground program)  │  │                               │
└─────────────────────────┘    └───────────────────────────────┘  └───────────────────────────────┘
        1. saved ──────────────────▶   2. saved ───────────────────────▶   3. and so on
```

  1. The pane that `tos chief start` opens was started with `tos chief poll`. While the pane's own program is
     in the foreground, the session saves what the pane was started with, whatever that program has turned
     itself into.
  2. After a restart the pane's own program is a shell, and the poller is a command typed in it. For such a
     command the session saves the command line of the running process, read from the system, and that is
     Python's: `python3 …/chief.py poll`.
  3. From the second restart on, that is what is typed. It reaches the script without passing through
     `tos chief`, so the script has none of the three variables.

  This matches 2026-12-28 in the issue: the session `main` had been restarted before, with `tos restart`,
  released the day before in tos 0.4.23.

- **`tos chief stop` and `tos chief start` lose a poller already after the first restart,** while it still
  works: `stop` says "poller not running" and `start` stops with "a poller is already running, but not in a tab
  of tos session …". Both look for the text `chief poll` in the pane's command, and the command now reads
  `…/chief.py poll`. After the second restart the poller holds its lock beside the script, so `start` would not
  even see that one is running, and would open a second.

- **Not measured:** macOS. The same two rules apply there (`running_command` is shared; only the reading of a
  process's command line differs), so the same is expected; that is an **estimate**.

## After the change

The same steps, with `target/debug/tos` built from the working tree that has
[the plan's](../plans/2026-12-29-restored-poller-settings.md) three changes. The second restore was done without
`-f`, to read what is typed, and Enter was then sent to the pane
(`t -s chiefr action write-chars -p 2 $'\r'`).

```
== first restore, commands run
tos-chief | python3 …/repro/home/data/termos/chief/chief.py poll
-- start again, after first restore
poller is already running in tos session 'chiefr'.
== kill (saves)
tos-chief | ['python3', '…/repro/home/data/termos/chief/chief.py', 'poll']
== second restore, typed only
tos-chief | /bin/sh
$ /home/hugegene/termos/target/debug/tos chief poll
-- Enter
tos-chief | python3 …/repro/home/data/termos/chief/chief.py poll
poller pid 66562
TOS_CHIEF_CONFIG=…/repro/home/config/termos/chief.env
TOS_CHIEF_STATE=…/repro/home/state/termos/chief
TOS_CHIEF_TOS=/home/hugegene/termos/target/debug/tos
-- stop
poller stopped. Open Claude tabs keep running; to end everything: tos kill-session chiefr
```

The state folder's log has a pair of lines for each of the three pollers, and nothing was written beside the
script (`…/data/termos/chief/` holds `chief.py`, `config.example.env`, `issues-CLAUDE.md` and the new
`tos-path`):

```
2026-12-29 01:01:45  poller started as @tester; activity after 2026-12-28T17:01:45Z counts; every 3600s
2026-12-29 01:01:45  issue queue: ~/queue; looked at every 1s
2026-12-29 01:01:50  poller started as @tester; activity after 2026-12-28T17:01:50Z counts; every 3600s
2026-12-29 01:01:50  issue queue: ~/queue; looked at every 1s
2026-12-29 01:01:59  poller started as @tester; activity after 2026-12-28T17:01:59Z counts; every 3600s
2026-12-29 01:01:59  issue queue: ~/queue; looked at every 1s
```

The script run by its own file name, without the three variables, in the same throwaway home
(`python3 $H/data/termos/chief/chief.py init`, then `… poll --once` with `tos-path` naming a file that isn't
there and no `tos` on `PATH`):

```
kept   …/repro/home/config/termos/chief.env (already there)
Your settings are in …/repro/home/config/termos/chief.env. Set REPO_DIRS there, then: tos chief check

tos chief: …/repro/home/data/termos/chief/chief.py is tos's copy of the script, which reads your settings where
tos says, and there's no tos at /nowhere/tos or on your PATH. Start it with tos: tos chief poll --once
```

So after the change a poller comes back from any number of restarts with its settings, `tos chief start` and
`tos chief stop` find it, and the script no longer runs from `tos`'s folder with settings it looked for beside
itself.
