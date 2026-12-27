# `tos restart`: end a session and start it again from inside it

**Status:** built, and released in tos 0.4.23 (2026-12-27) · **Date:** 2026-12-27 · **Related:** [`tos update`](2026-11-10-tos-update.md),
[a running `tos` keeps working after its program file is replaced](2026-12-24-replaced-program-file.md) ·
**Issue:** `~/tos-issues`, `2026-12-27-1622-termos-restart-session-from-inside.md`

## Decision

After `tos update`, running sessions keep the version of `tos` that started them. Moving one to the new version
took three steps by hand: detach (Ctrl+O d), `tos kill-all -y` in the outer shell, `tos attach` again. The user
asked for one step from inside the session.

A new command, **`tos restart`**, typed in a pane of the session:

1. ends the session (its tabs and panes are saved, as `tos kill` does), and
2. each terminal attached to it starts the same `tos` that `tos restart` was (the newly installed one) in place
   of itself, as `tos attach <session>`. That starts the session's server again, which restores the tabs and
   panes.

So both the server and the attached client end up as the new version, in the same outer terminal.

What the user had not decided, and what was chosen:

| Question | Choice |
|---|---|
| What the user runs | A new command, `tos restart [NAME]`. `tos update` does not restart anything by itself; what it prints names the command. |
| Which sessions | The session it is typed in (or the one named). `tos restart --all` does every running session. |
| Commands that were running | Typed at the prompt, waiting for Enter, as a plain `tos attach` does. `tos restart --force-run-commands` (`-f`) runs them, as `tos attach -f` does. |
| Confirming | It asks first, because it ends every program in the session (Claude tabs, the poller of `tos chief`). `-y` skips the question. |
| A second terminal attached to the same session | It comes back too. A terminal that only watches (`tos watch`) stops watching. |

## Example

The user's session `main`, started by tos 0.4.23 (the first release with `tos restart`). `tos update` has just
installed 0.4.24. In a pane the user types `tos restart` and answers `y`.

```
 outer terminal                          socket folder                     session "main"
┌──────────────────────────┐            ┌───────────────────┐            ┌──────────────────────────────┐
│ client: tos attach main  │            │ main.sock         │            │ server (0.4.23), process 100 │
│ (0.4.23)                 │            │ main.restart      │            │  ┌────────────────────────┐  │
│                          │            │  "100"            │◀─ 2. write─│──│ pane: tos restart      │  │
│                          │            │  ".../0.4.24/tos" │            │  │ (0.4.24)               │  │
│                          │            │  "type"           │            │  └───────────┬────────────┘  │
│                          │            └───────────────────┘            │              │ 1. start      │
│                          │                      ▲                      └──────────────┼───────────────┘
│                          │                      │ 5. read                 ▲           ▼
│                          │◀─ 4. "session ended"─┼─────────────────────────┤  ┌────────────────────────┐
│                          │                      │            3. Kill      │  │ helper (0.4.24), in a  │
│ 6. wait until process    │──────────────────────┘            ─────────────┴──│ session of its own:    │
│    100 is gone, then     │                                                   │ tos __restart main     │
│    become                │                                                   └────────────────────────┘
│    .../0.4.24/tos        │
│      attach main         │── 7. start the server (0.4.24), which restores the tabs and panes; attach
└──────────────────────────┘
```

1. `tos restart` (0.4.24, found on `PATH`) can't do the work itself: ending the session ends it too. It starts
   a helper, `tos __restart main`, in a process session of its own (`setsid`), which outlives the pane.
2. The helper writes `main.restart` beside the session's socket: the server's process number, the path of its
   own program file, and whether to run or type the restored commands.
3. The helper ends the session as `tos kill` does. The server saves the tabs and panes.
4. The server tells the attached client "session ended" and exits.
5. The client, before leaving, looks for `main.restart`. It is there and less than 30 seconds old.
6. The client waits until process 100 is gone, puts the terminal back as it found it, and replaces itself
   (`exec`) with `.../0.4.24/tos attach main`.
7. That `tos attach` finds no server and starts one from its own file, 0.4.24, with the outer terminal's
   environment, and attaches. The helper sees the new server, removes `main.restart` and exits.

If no client starts the server within 3 seconds (the client is from before this change), the helper starts
it. When the old server said that no terminal was attached, the helper starts it straight away.

`tos restart work` from a plain shell, or for the other sessions of `tos restart --all`, needs no helper: the
command does the helper's work itself and prints `restarted session 'work'`.

The restored pane does not get `tos restart` typed at its prompt, although that was the command running in it
when the session was saved: the server leaves that command out when it restores
(`is_restart` in `crates/tos/src/server/persist.rs`).

## Why a file, and why the client replaces itself

- **The file works across versions of the protocol.** A new `tos` and an old server with a different
  `PROTOCOL_VERSION` refuse each other. `kill_session` already ends such a server with a TERM signal. The client
  then sees its connection close, finds the file, and comes back all the same. A new message in the protocol
  would not have reached it.
- **The client replaces itself with the new program, so it is the new version too.** Had the client only
  connected again, it would stay the old version: after a change of protocol it could not talk to the new
  server, and `ensure_server` would have started the old server again from `paths::program()`.
- **The client starts the server, not the helper, when it can.** The helper's environment is the pane's
  (variables the shell or Claude Code exported). The client's is the outer terminal's, as on a first attach.

## Options considered

- **A. `tos restart` with a file the client reads, and the client replacing itself (chosen).**
- **B. Hop through a temporary session with `switch-session`.** Start a new server under another name, switch
  the client to it, end and restart `main`, switch back. It works with a client from before this change, but
  only while the protocol is the same, and the client stays the old version.
- **C. A new message from the server to the client ("restart").** Needs the same protocol on both sides, so it
  fails exactly when a release changed the protocol.
- **D. `tos update` restarts the sessions by itself.** It would end the user's programs without being asked to.

## What it misses

- **The first update that brings this change.** The client attached then is from before this change and does
  not read the file. The session ends, the outer terminal shows `[session main ended]`, and about 3 seconds
  later the helper has started the session again in the background, as the new version. The user types
  `tos attach` once in the outer shell. From the next update on, nothing is typed there.
- **Programs in the panes end.** Restoring brings back tabs, panes, folders and the commands, not the running
  programs or their scrollback. This is what `tos kill` and `tos attach` already do.
- **An old server ended by signal does not save first** (already so in `kill_session`); the restore uses its
  last save, at most a few seconds old (an **estimate**: the server saves on a timer).
- **A server and a client with different versions of the protocol are not tested.** The path is the one
  `kill_session` already had (a TERM signal); the end-to-end test covers the same protocol on both sides.
- **Not measured on a Mac.** The end-to-end test runs there in CI after a push.

## Steps

All done on 2026-12-27.

1. `crates/tos/src/paths.rs`: `restart_path` (`<socket folder>/<session>.restart`).
2. `crates/tos/src/client.rs`: `restart_sessions` (the command), `restart_session` (the helper's work), and in
   `show`: after a session ends, `follow_restart`.
3. `crates/tos/src/server/persist.rs`: `is_restart`, so that `tos restart` is not restored as a command.
4. `crates/tos/src/main.rs`: `Cmd::Restart`, and the hidden `__restart`.
5. `crates/tos/src/update.rs` (`restart_hint`), the help of `tos update`, `scripts/install.sh`, `docs/cli.md`,
   `README.md`: name `tos restart`.
6. `crates/tos/tests/e2e.rs`: `restart_from_inside_comes_back_as_the_new_program`. It starts a session from a
   copy of the program, types `<this build's tos> restart -y` in a pane, and checks that the same screen shows
   the session again, that the server runs this build's file, and that `tos restart -y` is not typed at the
   restored prompt. Then the same from outside the session.
7. `docs/cli/`: regenerated. `crates/tos/src/docs.rs` now puts the paragraphs after a command's examples under
   the code block, not inside it (`tos update`'s page had them inside).

**Checks (Linux, 2026-12-27):** `cargo test --workspace`: `alacritty_terminal` 132 and 45 passed, `finder-core`
42, `tos` 188 unit tests (1 ignored), 56 end-to-end tests (3 ignored). `cargo clippy` and
`cargo fmt -p tos -p finder-core -- --check` are clean. The new end-to-end test takes about 2 seconds and passed
5 runs in a row.

**Found while building:** waiting for the old server's process to disappear took the full 10 seconds. An ended
server stays listed as a process until the client that started it has gone too, and that client is the one
waiting. The wait is on the session's socket instead, which the server removes last.
