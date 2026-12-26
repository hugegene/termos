# Two end-to-end tests stop losing a race

**Status:** built (2026-12-26) · **Date:** 2026-12-26 · **Finding:**
[two end-to-end tests lose a race now and then](../findings/2026-12-26-e2e-test-races.md) · **Related:**
[the docs pane and the agent launchers](2026-11-17-agent-plan-pane.md) (the release of tos 0.4.21, where both
failures showed)

**How it came up:** on 2026-12-26, CI failed once on each of the two commits of the tos 0.4.21 release, in
tests that the release doesn't touch. Asked "Want me to fix the two tests in `crates/tos/tests/e2e.rs`, then
commit that together with the plan record and the finding, and push it to `main`?", the user said "Yes".

## Decision

Only `crates/tos/tests/e2e.rs` changes. `tos` itself was right both times.

1. **`csv_grid_editing` waits for the save itself.** It waited for the text `saved `, which the title
   `● unsaved ┐` already holds. It now waits until `saved ` is on the screen **and** the mark `● unsaved` is
   gone, which is what the grid shows once it has written the file.
2. **Tests copy `tos` with the command `cp`,** through a new helper `copy_program`, where they used
   `fs::copy`. A program file that the test process itself wrote can't be started for a moment afterwards
   ("Text file busy"); one that `cp` wrote can.

Both causes were reproduced here before the change, and both fixes were tried against the reproduction
(the finding's "Reproductions").

## What goes wrong, by example

**The first test.** The test types `Ctrl+s` and must not read `data.csv` before the grid has written it:

```
 ┌───────────────────────────┐ (1) keys: a0ekiwi, Enter, then Ctrl+s  ┌───────────────────────────────┐
 │ the test csv_grid_editing │───────────────────────────────────────▶│ tos (client, server and grid) │
 │                           │                                        │                               │
 │ (2) before: waits for     │◀───────────────────────────────────────│ (3) adds the row, saves, then │
 │     "saved ", already on  │  (5) the screen: "saved <path>", and   │     redraws                   │
 │     the screen in         │      the title without "● unsaved"     └───────────────┬───────────────┘
 │     "● unsaved ┐"         │                                                        │ (4) writes
 │     now: waits for (5)    │                                                        ▼
 │                           │ (6) reads the file                     ┌───────────────────────────────┐
 │                           │───────────────────────────────────────▶│ data.csv                      │
 └───────────────────────────┘                                        └───────────────────────────────┘

 Before: (6) followed 80 milliseconds after (1), whether or not (4) had happened.
 Now:    (6) follows (5), which the grid draws only after (4).
```

**The second test.** `update_does_nothing_when_already_the_newest` copies `tos` into a folder laid out as the
installer does, and starts the copy at once. Other tests run on other threads of the same test process and
start child processes all the time:

```
 ┌──────────────────────────────────────────────┐
 │ the test binary e2e (one process)            │
 │                                              │ (1) before: fs::copy opens the copy   ┌─────────────────────────┐
 │  thread of update_does_nothing_…  ───────────┼──────────────────────────────────────▶│ <root>/data/termos/     │
 │                                              │     for writing, writes, closes       │ versions/0.4.21/tos     │
 │  thread of another test  ───┐                │                                       │ (the copy of tos)       │
 └─────────────────────────────┼────────────────┘                                       └─────────────────────────┘
                               │ (2) starts a child process while (1) is still writing        ▲            ▲
                               ▼                                                               │            │
                  ┌─────────────────────────────┐ (3) holds the copy open for writing too,     │            │
                  │ the other test's child,     │─────until it turns into its own program──────┘            │
                  │ not yet its own program     │                                                           │
                  └─────────────────────────────┘                                                           │
                                                                                                            │
 (4) the first thread starts the copy of tos while (3) holds: Linux answers "Text file busy" ───────────────┘

 Now: (1) is done by a `cp` process. Only `cp` has the copy open for writing, and `cp` has ended before
      the test goes on, so no child of the test process ever holds it.
```

## Options considered

| Option | For | Against |
|---|---|---|
| **`cp` for copies of `tos`** (chosen) | removes the cause: the test process never has the file open for writing. 0 failures in 120 rounds of the reproduction, against 96 of 120 with `fs::copy` | one more process per copy |
| Start the copy again when the error is "Text file busy" | no extra process | the copy is started in four ways (`Command`, a pseudo-terminal, by `tos` itself, by the installer), so each would need it, and `tos` starting its own copy can't be retried from the test |
| A pause after `fs::copy` | one line | a guess at a time: 1 millisecond was enough here (0 of 1,500), but a busy CI runner is what failed |
| Run the end-to-end tests one at a time (`--test-threads=1`) | no test thread starts a child during another's copy | the 55 tests take 6.6 seconds together here; one at a time is several times that (an **estimate**) |

**Not changed: the small stand-in scripts** that tests write with `fs::write` and then have `tos` start (a
stand-in `claude`, editors, and others). The same thing can happen to them in principle: started at once, a
script failed in 855 of 6,000 rounds of the reproduction. But with 1 millisecond between writing and starting
there were 0 failures in 1,500 rounds, and the tests start their scripts later than that: they first start a
session, or run `tos`, which then starts the script. None of them has failed in CI. If one does, give it a
helper that writes through a child process, as `copy_program` copies.

## Steps

All done on 2026-12-26.

1. Reproduce both failures here ([finding](../findings/2026-12-26-e2e-test-races.md), "Reproductions"): a
   save made 300 milliseconds slower for the first, a small program that copies and starts while eight threads
   start child processes for the second.
2. `csv_grid_editing`: `wait_until("the grid's saved message", |t| t.contains("saved ") && !t.contains("● unsaved"))`.
   With the slow save, the test as it was fails as in CI and the changed test passes.
3. `copy_program(from, to)` runs `cp`. It replaces `fs::copy(TOS, …)` in `env_with_its_own_program`,
   `replace_program` and `install_like_the_installer`: every place a test copies `tos` to start it.
4. Checks: `cargo test --workspace`, `cargo clippy --no-deps -p tos -p finder-core --all-targets -- -D warnings`,
   `cargo fmt -p tos -p finder-core --check`; then CI on Linux and on a Mac after the push.
