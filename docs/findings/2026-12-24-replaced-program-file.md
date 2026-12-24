# What a running `tos` can no longer start once its program file is replaced

**Date:** 2026-12-24 · **Follows:**
[a running server cannot open a docs pane after its program file is replaced](2026-12-23-rebuilt-program-and-running-server.md)
· **Used by:** [the plan to remember the program's path](../plans/2026-12-24-replaced-program-file.md)

## Question

The finding of 2026-12-23 showed one failure: after a build puts a new file under the program's name, the
running server cannot open a docs pane. Before fixing it, three things decide what the fix must cover:

1. **Which long-running `tos` processes start another `tos`?** If only the server does, the fix belongs in the
   server; if the attached client does too, they need to share it.
2. **Is a file always back under the same name?** If `tos update` can remove the file for good, remembering the
   path is not enough and something must stand in for it.
3. **Could the server run the very file it is running from, deleted or not?** That would keep the docs viewer
   the same version as the server.

## Method

Machine: Linux 6.8.0-155, rustc 1.99.1, `tos 0.4.19` at commit `c2f25ec` (before any fix).

**1. Who starts another `tos`:** every use of the program's own path.

```sh
grep -rn "current_exe" --include=*.rs crates/tos crates/finder-core
```

Then two end-to-end tests, added to `crates/tos/tests/e2e.rs` and run against the unfixed code. Each starts a
session from its own copy of the program (`<temporary folder>/bin/tos`) with a client attached, then copies a new
file and renames it over that name, which is what a build and the installer do:

```sh
env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline -p tos --test e2e program_file_is_replaced
```

- `docs_pane_opens_after_the_program_file_is_replaced` runs `tos action toggle-docs`.
- `switch_session_starts_one_after_the_program_file_is_replaced` runs `tos action switch-session <a session that
  is not running>`. For the result below it also printed the client's screen and `tos ls` two seconds later.

**2. What the installer leaves behind:** read `scripts/install.sh` (the end of `main`).

**3. Running the program's own file through `/proc`:** what such a process is called.

```sh
sh -c 'exec /proc/self/exe -c "cat /proc/\$\$/comm; readlink /proc/\$\$/exe"'
```

## Results

**1. Who starts another `tos`.**

```
crates/tos/src/update.rs:165:              env::current_exe().and_then(|p| p.canonicalize())   # tos update
crates/tos/src/client.rs:41:               env::current_exe()                                  # ensure_server
crates/tos/src/agents.rs:101:              env::current_exe()                                  # tos claude: the hook's command
crates/tos/src/server/docs_pane.rs:58:     std::env::current_exe()                             # viewer_command
crates/tos/src/os/mod.rs:104:              (a test)
```

`client::ensure_server` is called from `tos start`, `tos finder`, and from `client::show`, which runs once for
each session an attached client shows: again after every `switch-session`.

The two tests, on the unfixed code:

```
test docs_pane_opens_after_the_program_file_is_replaced ... FAILED
test switch_session_starts_one_after_the_program_file_is_replaced ... FAILED

tos ["action", "toggle-docs"] failed: tos: Failed to spawn command '/tmp/.tmpmKM1rX/bin/tos (deleted)': No such file or directory (os error 2)

CLIENT SCREEN:
tos: starting the session server: No such file or directory (os error 2)
LS:
e2e-replaced-switch [1 tabs, 0 attached]

timed out waiting for e2e-replaced-switch-2 [1 tabs, 1 attached]
```

**2. What the installer leaves behind** (`scripts/install.sh`):

```sh
    # Copy, then rename into place, so a tos that's running keeps its file.
    cp "$new" "$dest/.tos.new.$$"
    chmod 755 "$dest/.tos.new.$$"
    mv -f "$dest/.tos.new.$$" "$dest/tos"
    …
    # Keep this version and the one before it: a session may still be running that one.
    for old in "$data/versions"/*; do
        [ -d "$old" ] || continue
        [ "$old" = "$dest" ] && continue
        [ -n "$previous" ] && [ "$old" = "${previous%/tos}" ] && continue
        rm -rf "$old"
    done
```

**3. Running the program's own file through `/proc`:**

```
exe
/usr/bin/dash
```

## Conclusions

- **Two long-running processes start another `tos`, and both break.** The server starts the docs viewer; the
  attached client starts the server of a session it is switched to. After the file is replaced, the first says
  `Failed to spawn command '… (deleted)'`, and the second **ends the client**: the user is put back at their
  shell with `starting the session server: No such file or directory`, and the session they left keeps running
  with nobody attached. The fix has to be shared by the server and the client.
- **The other two uses are in processes that have only just started** (`tos claude` writing the hook's command,
  `tos update`), so the system's answer is still good when they ask. They need no change.

```
 ┌───────────────────────────────┐  1. Switch { session: "work" }   ┌──────────────────────────────┐
 │ tos attach main  (the client, │ ◀─────────────────────────────── │ tos server "main"            │
 │ started from the old file)    │                                  └──────────────────────────────┘
 └───────────────┬───────────────┘
                 │ 2. no server for "work" yet: current_exe() = "…/tos (deleted)"
                 │ 3. start "…/tos (deleted)" __server work
                 ▼
   ✗ No such file or directory: the client ends, and the user is back at their shell
```

- **A file is not always back under the same name.** Three cases, by what is at the path the program started
  from:

| What happened | The file the session started from | At that path afterwards |
|---|---|---|
| `cargo build`, or `tos update --version <the same one>` | gone | a new file |
| `tos update` to the next version, once | still there (the installer keeps the version before) | the same file |
| a second `tos update` after that, or `cargo clean` | gone | nothing: the version's folder is removed |

  So remembering the path covers the first two, and the third needs a stand-in.
- **Running the program's own file through `/proc/self/exe` works on Linux but names the process `exe`.** The
  server recognises a docs pane by the name `tos` in its command line (`viewer_list`), and `tos list-panes`
  shows the process name, so both would need to change, and macOS has no `/proc`.
- **Not measured:** macOS. From the standard library's documentation, `current_exe` there asks
  `_NSGetExecutablePath`, which gives the path the program was started with and does not change when the file
  is replaced; if so, only the "nothing at that path" case fails on macOS today. The two new tests run on macOS
  in CI, which will show whether the fix holds there.
