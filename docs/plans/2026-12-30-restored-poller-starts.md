# Plan: the poller of `tos chief` starts by itself when its session comes back

**Date:** 2026-12-30 · **Status:** built, for tos 0.4.29 ·
**Issue:** `~/tos-issues`, `2026-12-29-0903-termos-restart-starts-tos-chief-again.md` ·
**Related:** [the script of `tos chief` after a session restart](2026-12-29-restored-poller-settings.md),
[a restarted session resumes Claude's conversations](2026-12-29-restart-resumes-claude.md)

## Decision

A restored session types `tos chief poll` in the poller's tab, as before, and now also presses Enter. It does so
after `tos restart`, and on `tos attach` after `tos kill`, Ctrl+Q or a reboot, with or without `-f`. All of these go
through one function, `restore_pane` in `crates/tos/src/server/persist.rs`. Every other command still waits for Enter,
except the ones that only resume a Claude conversation.

A poller stopped with `tos chief stop` stays stopped: stopping closes its tab, so nothing about it is saved.

## Example

Session `main` has the poller in the tab `tos-chief`, a build in the tab `build`, and an issue being solved in the tab
`iss-widgets-export`. The user types `tos restart`.

```
┌────────────────────┐ 1. saved  ┌────────────────────┐ 2. read  ┌───────────────────────┐
│ server of "main",  │ ────────▶ │ sessions/main.json │ ───────▶ │ server of "main",     │
│ before             │           │                    │          │ after                 │
└────────────────────┘           └────────────────────┘          └───┬───────────────▲───┘
                                   3. types "tos chief poll" + Enter │               │ 4. list-tabs
                                                                     ▼               │
                                                                 ┌───────────────────┴───┐
                                                                 │ tab tos-chief:        │
                                                                 │ a shell, then the     │
                                                                 │ poller                │
                                                                 └───────────────────────┘
```

1. The old server saves every tab with its name and the command running in it, and ends.
2. The new server makes all the tabs again, with their names, before it answers anyone.
3. When the shell in `tos-chief` has drawn its prompt, the server types the poller's command and Enter. In the tab
   `build` it types the build's command without Enter.
4. The poller asks for the tabs. `iss-widgets-export` is among them, so the issue stays in `doing/`.

## Options considered

- **Start the poller as the pane's own program,** without a shell, as a docs pane is started. No wait for a prompt,
  but if the poller can't start, for example because `gh` can't give its token after a reboot, the tab closes at once
  and takes the message with it, and the next save forgets the poller. Rejected: with a shell, the message stays.
- **Have the server run `tos chief start`.** It would open a second tab beside the restored one. Rejected.

## Steps

1. `chief.rs`: `is_poller`, true for `tos chief poll` with any options but `--once`.
2. `persist.rs`: `restore_pane` adds Enter for it.
3. `chief.py`, two things that matter now that nobody is watching the poller start:
   - `tos chief start` waits up to 3 seconds when the poller's tab holds only a shell, because the poller may be about
     to start there. Without that it would open a second tab, and one of the two pollers would stop at once.
   - When `GH_USER` isn't set, the poller asks GitHub who you are as it starts, and ended if GitHub couldn't be
     reached. After a reboot the network may not be up yet, so it now says so and goes on; it asks again later.
4. Tests in `chief.rs`, `test_chief.py` and `crates/tos/tests/chief.rs`. Docs.

## Limits

- **After a reboot nothing polls until you attach:** no session exists before that.
- **A session ended again within about a second of coming back,** before the poller's command was typed, is saved
  without it, like any other restored command.
- **Options are kept:** a poller started with `--since` or `--dry-run` comes back with them.
