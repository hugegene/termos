# A running `tos` server cannot open a docs pane after its program file is replaced

**Date:** 2026-12-23 · **Related:** [the docs pane and the agent launchers](../plans/2026-11-17-agent-plan-pane.md),
[`tos update`](../plans/2026-11-10-tos-update.md)

## Question

After `cargo build --release` for tos 0.4.19, with the user's session still running from
`target/release/tos`: does the running server still work? The decision that depends on it: whether the server
should remember its program's path when it starts, and what to tell the user after a build or a `tos update`.

## Method

Machine: Linux 6.8.0-155, `tos 0.4.19` built from commit `15b8b8d`.

The user's own session, read only:

```sh
for p in $(pgrep -x tos); do readlink /proc/$p/exe; done
```

Then an isolated session (its own `TOS_SOCKET_DIR` and `TOS_STATE_DIR`), started from a copy of the program,
`bin/tos`:

```sh
bin/tos start exetest
bin/tos -s exetest action toggle-docs      # opens the docs pane
bin/tos -s exetest action toggle-docs      # closes it
rm bin/tos && cp ~/termos/target/debug/tos bin/tos     # a new file under the same name, as a build makes
readlink /proc/<the server's process id>/exe
bin/tos -s exetest action toggle-docs
```

## Results

The user's session after the build, whose server had started from the 0.4.18 program:

```
25447   /home/hugegene/termos/target/release/tos (deleted)  | tos attach main
25448   /home/hugegene/termos/target/release/tos (deleted)  | …/target/release/tos __server main
781673  /home/hugegene/termos/target/release/tos (deleted)  | …/target/release/tos docs --list …
```

The isolated session:

```
--- before replacing the binary:
terminal_1  terminal  dash
docs_2      docs      tos
--- replace the binary as a build does (new file under the same name):
…/exetest/bin/tos (deleted)
tos: Failed to spawn command '…/exetest/bin/tos (deleted)': No such file or directory (os error 2)
toggle-docs exit: 1
terminal_1  terminal  dash
```

## Conclusions

- **A build, or anything else that puts a new file under the program's name, leaves the running server unable to
  open a docs pane.** `viewer_command` in `crates/tos/src/server/docs_pane.rs` asks the system for the server's
  own program (`std::env::current_exe`). Linux answers from `/proc/self/exe`, which reads `… (deleted)` once the
  file the server started from is gone, and no file has that name.

```
 ┌────────────────────────┐ 1. add-doc or toggle-docs  ┌───────────────────────────────┐
 │ tos hook / Ctrl+t d    │ ─────────────────────────▶ │ tos server (started from the  │
 └────────────────────────┘                            │ old file, now deleted)        │
                                                       └───────────────┬───────────────┘
                              2. current_exe() = "…/tos (deleted)"     │
                              3. spawn "…/tos (deleted)" docs --list   ▼
                                                       ✗ No such file or directory
```

- **What keeps working:** docs panes that are already open, and `tos hook`, which is a new process each time and
  so runs the new program. A file still reaches the tab's list; only opening the pane fails.
- **What it means today:** in the user's session, a tab whose docs pane is closed cannot open one until the
  session is ended and started again. The two docs panes that were open stay usable.
- **Not checked:** whether `tos update` leaves an installed session in the same state (it also replaces the
  program file), and macOS, where the system reports the program's path differently.
- **A fix would be small:** remember the program's path once, when the server starts and the path is still
  good, and start the docs viewer from that. Not built.
