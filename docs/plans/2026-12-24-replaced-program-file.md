# A running `tos` keeps working after its program file is replaced

**Status:** built, and released in tos 0.4.20 (2026-12-24) · **Date:** 2026-12-24 · **Related:**
[the docs pane and the agent launchers](2026-11-17-agent-plan-pane.md), [`tos update`](2026-11-10-tos-update.md),
[the docs pane also shows shell-written Markdown](2026-12-23-docs-pane-shell-writes.md) · **Findings:**
[a running server cannot open a docs pane after its program file is replaced](../findings/2026-12-23-rebuilt-program-and-running-server.md),
[what a running `tos` can no longer start](../findings/2026-12-24-replaced-program-file.md)

**Changes:**
- **2026-12-24, built:** steps 1 to 6 are done. The two end-to-end tests that failed on commit `c2f25ec` pass,
  and the docs test also checks which program the pane runs: `<the copy> docs --list …` after the file is
  replaced, `tos docs --list …` after it is removed.
  - **By hand, in a session of its own** (the method of the
    [2026-12-23 finding](../findings/2026-12-23-rebuilt-program-and-running-server.md), with the fixed build):

    ```
    server process: 28604, started from: …/exe2/bin/tos
    --- replace the program file as a build does (copy, then rename over the name):
    the system now says: …/exe2/bin/tos (deleted)
    toggle-docs exit: 0
    terminal_1  terminal  dash
    docs_2      docs      tos
    --- close it, then remove the file for good:
    toggle-docs exit: 0
    terminal_1  terminal  dash
    docs_3      docs      tos
    ```

    With the file removed, the server started the `tos` on `PATH`, which on this machine is
    `/home/hugegene/termos/target/release/tos`.
  - **Checks:** `cargo test --workspace`: `alacritty_terminal` 132 and 45 passed, `finder-core` 42, `tos` 183
    unit tests (1 ignored) and 55 end-to-end tests (3 ignored). `cargo clippy` is clean for Linux and for
    `aarch64-apple-darwin`, and `cargo fmt -p tos -p finder-core -- --check` is clean.
  - **Not yet run:** the tests on a Mac. CI does that after a push.
- **2026-12-24, released:** asked "Want me to commit this on main, push it, tag it as tos 0.4.20, and build the
  local release?", the user said "yes".
  - **The fix is commit `c51e16a`.** It passed CI on Linux and on a Mac, where the two new end-to-end tests ran
    for the first time and passed. The macOS job needed a second attempt: GitHub cancelled the first after 15
    minutes with no runner ("capacity constraints, jobs targeting macOS arm64 runners"), as it did on
    2026-12-23.
  - **tos 0.4.20 is commit `e9f363a`, the tag `v0.4.20`.** The GitHub release was published at 09:31 (+08) on
    the first attempt, with `install.sh` and the tarballs for the three targets.
  - **`target/release/tos` was built from it** and reports `tos 0.4.20`.

## Decision

On 2026-12-23, building tos 0.4.19 left the user's running session unable to open a docs pane. Asked "Want me to
fix the server so that it can still open a document pane after its program file is replaced?", the user said
"yes" on 2026-12-24.

1. **`tos` remembers the path of its program file the moment it starts.** `main` asks the system first thing
   (`paths::remember_program`), while the answer is still good. Today the server asks at the moment it opens a
   docs pane, which can be days later; by then Linux answers `<path> (deleted)` if the file was replaced
   (measured).
2. **Whatever starts another `tos` from a long-running process uses `paths::program()`:** the remembered path
   while a file is at that path, else plain `tos`, which the system finds on `PATH`.
   - **The server, for the docs viewer** (`viewer_command` in `crates/tos/src/server/docs_pane.rs`).
   - **The attached client, for the server of a session it shows** (`ensure_server` in
     `crates/tos/src/client.rs`). This is a second failure found while measuring: after the file is replaced,
     `switch-session` to a session that is not running ends the client and puts the user back at their shell.
3. **`tos claude` (the hook's command) and `tos update` keep asking the system directly.** Both are processes
   that have only just started, so the answer is good, and `tos update` needs the real file to tell an installed
   `tos` from a build.

Which file runs, by what happened to the one the session started from
([measured](../findings/2026-12-24-replaced-program-file.md)):

| What happened | At the remembered path | What the docs viewer or new server runs |
|---|---|---|
| nothing | the same file | the same program, as today |
| `cargo build`, or `tos update --version <the same one>` | a new file | the new file |
| `tos update` to the next version, once | the same file (the installer keeps the version before) | the same program, as today |
| a second `tos update`, or `cargo clean` | nothing | `tos` from `PATH`: the installed, newest one |

## Example

The user's session on 2026-12-23. Its server, process 25448, started from
`/home/hugegene/termos/target/release/tos` when that file was tos 0.4.18. Then `cargo build --release` wrote
tos 0.4.19 under the same name.

**Today:** the user presses `Ctrl+t d` in a tab whose docs pane is closed.

```
 ┌──────────────────┐ 1. toggle-docs  ┌────────────────────────────────────────────────┐
 │ tos attach main  │ ──────────────▶ │ tos server "main", process 25448               │
 │ (the client)     │                 │ started from target/release/tos (0.4.18, gone) │
 └──────────────────┘                 └───────────────────────┬────────────────────────┘
                                                              │ 2. asks the system now:
                                                              │    "…/target/release/tos (deleted)"
                                                              ▼
                              3. start "…/target/release/tos (deleted)" docs --list …
                                 ✗ No such file or directory: no docs pane
```

**With this plan:**

```
 ┌──────────────────┐ 1. toggle-docs  ┌────────────────────────────────────────────────┐
 │ tos attach main  │ ──────────────▶ │ tos server "main"                              │
 │ (the client)     │                 │ remembered at start: …/target/release/tos      │
 └──────────────────┘                 └───────────────────────┬────────────────────────┘
                                                              │ 2. is a file at the remembered path?
                                                              │    yes: the 0.4.19 build
                                                              ▼
                              3. start "…/target/release/tos" docs --list …/docs/1797996006131-25448-4.jsonl
                                                              │
                                                              ▼
                                      ┌────────────────────────────────────────────────┐
                                      │ tos docs (the viewer, the 0.4.19 program)      │
                                      │ 4. reads the tab's list file and draws it      │
                                      └────────────────────────────────────────────────┘
```

The same session, had it been installed with the installer and started from
`~/.local/share/termos/versions/0.4.19/tos`:

1. `tos update` installs 0.4.20. The installer keeps the `0.4.19` folder, so the remembered path still holds the
   file the server is running. `Ctrl+t d` starts the 0.4.19 viewer, as it does today.
2. `tos update` installs 0.4.21. The installer removes the `0.4.19` folder. Nothing is at the remembered path, so
   `Ctrl+t d` starts `tos docs --list …`, and the system finds `~/.local/bin/tos` on `PATH`: the 0.4.21 viewer.

## Options considered

- **A. Remember the path at start; fall back to `tos` on `PATH` (chosen).** One place, the same on Linux and
  macOS, and it covers both the replaced file and the removed one.
- **B. Ask the system each time and cut ` (deleted)` off the answer.** Covers the replaced file only on Linux,
  depends on the wording the kernel uses, and cannot tell it from a file really named `… (deleted)`.
- **C. Run the file the server is itself running, through `/proc/self/exe`.** The viewer would always be the
  server's own version, deleted or not. But the process is then called `exe` (measured), and the server
  recognises a docs pane by the name `tos` in its command line; `tos list-panes` would show `exe`; and macOS has
  no `/proc`.
- **D. Always start plain `tos` from `PATH`.** The least code. But a session started from a build
  (`./target/release/tos`) would start whichever `tos` is installed, or none.
- **E. Draw the docs pane inside the server, with no second program.** No file to find at all, but it moves the
  viewer (`crates/tos/src/docsview.rs`, about 2,700 lines) into the server. Much larger than the problem.

## What it still misses

- **A session that is already running does not get the fix.** The fix is in the program, and a running session
  keeps the program it started with. The user's session of 2026-12-23 needs starting again once.
- **A newer viewer or server beside an older one.** After a build or a second update, the docs viewer can be
  newer than the server that starts it, and a new session's server newer than the client that starts it.
  - The viewer reads only the tab's list file, whose lines hold three fields (`path`, `cwd`, `t`). A change to
    those would need to keep older lines readable. An **estimate** that this is enough; not measured across
    versions.
  - A server whose protocol number differs from the client's refuses it: "this session uses protocol 5 but this
    tos uses 4; end the session with the matching tos …". The client still ends, but the message says why.
    Every `tos` command that a user runs after an update already has this limit.
- **Nothing at the path and no `tos` on `PATH`** (a build that was cleaned away, with no installed `tos`): it
  still fails. The message now names the program it tried: `Failed to spawn command 'tos'`, or
  `starting the session server (tos)`.
- **What the old code did on macOS is not measured.** The standard library's documentation says the system
  there gives the path the program started with, which does not change, so only the "nothing at the path" case
  would have failed there (an **estimate**). The fix itself holds on macOS: the two new end-to-end tests passed
  on a Mac in CI on 2026-12-24.

## Steps

Steps 1 to 6 were done on 2026-12-24, and the fix was released as tos 0.4.20 the same day.

1. Tests first, as the measurement: two end-to-end tests in `crates/tos/tests/e2e.rs` that start a session from
   their own copy of the program, replace it, then remove it:
   `docs_pane_opens_after_the_program_file_is_replaced` and
   `switch_session_starts_one_after_the_program_file_is_replaced`. Both fail on commit `c2f25ec` (done, in the
   finding).
2. `crates/tos/src/paths.rs`: `remember_program()` and `program()`, with a unit test for the choice between the
   remembered path and `tos`.
3. `crates/tos/src/main.rs`: call `paths::remember_program()` first in `main`.
4. `crates/tos/src/server/docs_pane.rs` (`viewer_command`) and `crates/tos/src/client.rs` (`ensure_server`): use
   `paths::program()`. `ensure_server`'s error names the program it tried.
5. Check: the two tests pass; `cargo test --workspace`; `cargo clippy` for Linux and for
   `aarch64-apple-darwin`; `cargo fmt -p tos -p finder-core -- --check`.
6. Note it in the related plans (the docs pane's two, and `tos update`'s) and under "Upgrading" in
   `docs/cli.md`.
7. The user's: start the running session again once, to get a server with the fix. `target/release/tos`, the
   `tos` on the user's `PATH`, has it since the 0.4.20 build.
