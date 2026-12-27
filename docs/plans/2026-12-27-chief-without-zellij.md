# Plan: `tos chief` drives `tos` only, and its tests stop reading your real settings

**Date:** 2026-12-27 · **Decided by you** on 2026-12-27: "drop zellij from tos chief and fix the tests".
**Finding it rests on:** [zellij 0.45 and later can't open a tab while nobody is attached](../findings/2026-12-27-zellij-new-tab-needs-a-client.md).
**It settles** open question 1 of [chief in termos](2026-12-27-chief-in-termos.md) (whether `tos chief` keeps
driving zellij).

## Decision

1. **`tos chief` opens its tabs in `tos`, and nowhere else.** The code that drove zellij is removed, with its
   tests.
2. **The setting `MUX` is gone.** What a settings file (`~/.config/termos/chief.env`) that still has it does:

   | The line in `chief.env` | What `tos chief` does |
   |---|---|
   | none, `MUX=auto` or `MUX=tos` | Works as before. The line is ignored; you can delete it. |
   | `MUX=zellij`, or any other value | Every command stops and says why: chief only drives `tos` now, remove the line. It doesn't quietly open the tabs in `tos` instead, where you wouldn't look for them. |

3. **`SESSION` works as before:** `auto` joins the `tos` session you type `tos chief start` in, and a name pins
   one. Its old name, `ZELLIJ_SESSION`, is still read, so a settings file from prbot keeps its session's name.
4. **The tests remove chief's own variables** (`TOS_CHIEF_CONFIG`, `TOS_CHIEF_STATE`, `TOS_CHIEF_TOS`,
   `TOS_CHIEF_TAB`) for the whole run, so they pass from a tab that `tos chief` opened, and never read your
   real settings.

## What it looks like

`tos chief start`, typed in a plain terminal (outside any session), with `MUX=auto` in `chief.env`:

```
 before: tos and zellij both installed                     after
 ---------------------------------------                   -----
 1. tos chief start                                        1. tos chief start
 2. chief.py asks both programs for a running              2. chief.py asks nobody which program: it is tos
    session named "chief": tos list-sessions -n,
    zellij list-sessions -n
 3. none is running, and both are installed:               3. tos attach --create-background chief
    "can't tell whether to use tos or zellij               4. tos -s chief action new-tab -n tos-chief
    (MUX=auto in chief.env) …" and it stops                     -- tos chief poll
                                                           5. "poller started in tos session 'chief'
                                                               (outside any session, so chief's own)"
```

The same command typed in a zellij pane: before, the poller's tab was asked for in that zellij session (and with
zellij 0.45 or later it could silently not open, which is the finding above). After, a zellij pane counts as
outside any session, so the steps are the ones on the right.

How chief decides which `tos` session, unchanged except that there is no program to choose any more:

```
 SESSION=name in chief.env ──yes──► that session               (SESSION=name in chief.env)
        │ no (auto)
 the file `started` names one ──yes──► that session            (where start put it)
        │ no                           (not asked when you type `start` itself)
 you're in a tos pane ──yes──► the pane's session              (you're in it)
        │ no
        └──────────────────────► chief's own session, "chief"  (outside any session, so chief's own)
```

## Options considered

| Question | Chosen | Not chosen |
|---|---|---|
| zellij | **Dropped.** | **Keep it and say "zellij 0.44 only":** the snap no longer offers 0.44, and every zellij of the last four months fails without saying so. **Keep it and have chief check that the tab really opened:** chief would then report the failure, but still couldn't open a tab in its own background session, or after you detach. |
| `MUX=zellij` in an old settings file | **Stop with a message.** | **Use `tos` quietly:** the tabs would open in a `tos` session while you look for them in zellij. |
| `MUX=auto` or `MUX=tos` in an old settings file | **Ignored.** Your own file says `MUX=auto`. | **Stop and ask you to delete it:** nothing is gained by breaking a file that means what chief does anyway. |
| The setting's old name `ZELLIJ_SESSION` | **Still read** as `SESSION`. | **Dropped:** a prbot settings file would silently move to the session `chief`. |
| The file `started` | **Same format** (`tos`, then the session). A file that says `zellij` is ignored. | **Only the session's name:** a poller started by an older `tos` wrote two lines, and is still found this way. |
| zellij's pane variables (`ZELLIJ`, `ZELLIJ_SESSION_NAME`, `ZELLIJ_PANE_ID`) | **Still left out** when chief runs `tos`, so the tabs of a `tos` session started from a zellij pane don't claim to be in zellij. | **Passed on:** a program in such a tab that asks zellij something would reach the outer zellij session. |
| Where the tests' fix goes | **In the tests:** the module's set-up removes the four variables, as it already removes the pane's. | **In `chief.py`** (ignore the variables when it runs from a copy): they are how `tos chief` tells the script where things are, and `StartedByTos` tests exactly that. |
| `tos chief check`'s line | **`tos:`** in place of `multiplexer:`. | **Keep the word:** there is only one now. |

## Steps

- [x] **`crates/tos/chief/chief.py`**
  - `MUXES`, `MUX_SETTING`, `NO_MUX`, `pane_mux`, `installed_mux` and the choice between two programs go.
    `PANE_VAR` and `SESSION_VAR` are `TOS_PANE_ID` and `TOS_SESSION`.
  - `run_mux(name, …)` and `mux(…)` become `run_tos(…)`; `mux_program(name)` becomes `tos_program()`;
    `mux_problem()` becomes `tos_problem()`; `zj(…)` (named after zellij) becomes `tos_action(…)`.
  - `choose()` only chooses the session. Its reasons lose their first half: `SESSION=work in chief.env`,
    `where start put it`, `you're in it`, `outside any session, so chief's own`.
  - An issue's tab always starts `tos claude`, with the docs pane's hook.
  - `tos chief init --from FOLDER` says so when the settings it brought over have `MUX=zellij`.
- [x] **`crates/tos/chief/tests/test_chief.py`**
  - The module's set-up removes `TOS_CHIEF_CONFIG`, `TOS_CHIEF_STATE`, `TOS_CHIEF_TOS` and `TOS_CHIEF_TAB`.
  - The classes `MuxSession`, `Tos` and `Zellij` become one class, `Session`, on a real `tos`.
  - `Where` and `Config` test the session's choice and what an old `MUX` line does.
- [x] **`crates/tos/tests/chief.rs`:** the helper `tos(…)` removes `TOS_CHIEF_TAB` (the other three are set
  by `tos chief` itself, whatever it inherits), and no longer zellij's variables. Its settings files lose
  `MUX=tos`.
- [x] **Docs:** `docs/chief.md`, `crates/tos/chief/config.example.env`, `CLAUDE.md`, `scripts/demo/chief.py`
  (its settings lose `MUX=tos`), and a dated note on open question 1 of the chief-in-termos plan.
- [x] **Check:** the Python tests from this tab with only `env -u TOS_SESSION -u TOS_PANE_ID`, as `CLAUDE.md`
  says; `cargo test --workspace`; clippy; `cli_docs`.

## Not changed

- **`README.md` and `site/index.html`** mention zellij for `tos`'s keys and commands, which `tos` copied. That
  is about `tos`, not chief.
- **The findings and plans from before** stay as they are: they are a record.
- **A poller that is still running in zellij** when `tos` is updated keeps running, on the old code it has in
  memory. `tos chief start` then says "a poller is already running, but not in a tab of tos session …". Close
  its tab in zellij, then `tos chief start`.
- **`TOS_CHIEF_TAB` reaching another tab.** When `tos chief start` is typed inside a tab that chief opened
  and has to start chief's own session, that session's server inherits the tab's `TOS_CHIEF_TAB`. Seen while
  reading the code, not measured, and not part of this change.

## Result

Done on 2026-12-27, as planned above. Checked on Linux 6.8.0-155, Python 3.12.3, `tos` 0.4.22 plus this change:

| Check | Result |
|---|---|
| `env -u TOS_SESSION -u TOS_PANE_ID python3 -m unittest discover -s crates/tos/chief/tests`, from a tab that `tos chief` opened, with `TOS_CHIEF_CONFIG`, `TOS_CHIEF_STATE`, `TOS_CHIEF_TOS` and `TOS_CHIEF_TAB` set | 66 tests, all pass. Before: 74 tests, 58 failed. |
| The same with nothing unset | 66 tests, all pass |
| `env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline --workspace` | all pass: 186 in `tos` (with `cli_docs_are_current`), 3 in `tests/chief.rs`, 55 in `tests/e2e.rs`, 132 + 45 + 42 + 1 in the other crates |
| `cargo clippy --offline --no-deps -p tos -p finder-core --all-targets -- -D warnings` | clean |
| The 8 tests in a real `tos` session, before (class `Tos`) and after (class `Session`) | 27.8 s and 27.7 s |

The count went from 74 to 66: the 7 tests of the class `Zellij` are gone, `Where` has 2 fewer (they chose
between two programs), and `Config` has 1 more (an old `MUX` line that means `tos`).

By hand, with `target/debug/tos`, throwaway folders and stand-ins for `gh`, `claude` and `notify-send`:

```
$ tos chief ls                                    # MUX=zellij in chief.env
tos chief: MUX=zellij in chief.env, but chief only opens its tabs in tos now. Remove that line from …/chief.env
$ tos chief check                                 # MUX=auto, SESSION=auto
ok  tos: session 'chief' (outside any session, so chief's own); tos 0.4.22 (extension API 2)
$ ZELLIJ=0 ZELLIJ_SESSION_NAME=zz ZELLIJ_PANE_ID=4 tos chief start      # as typed in a zellij pane
poller started in tos session 'chief' (outside any session, so chief's own)
attach:  tos attach chief      (detach: Ctrl-o d)
$ tos -s chief action list-tabs -j                # names only
['home', 'tos-chief']
$ TOS_SESSION=outer TOS_PANE_ID=3 tos chief start # as typed in a pane of another tos session
poller is already running in tos session 'chief'. To move it to tos session 'outer': tos chief stop, then tos chief start again.
$ tos chief stop
poller stopped. Open Claude tabs keep running; to end everything: tos kill-session chief
```

**Not done:**

- **The demo of `tos chief` was not recorded again.** `scripts/demo/chief.py` lost `MUX=tos` from the settings
  it writes, which changes nothing it shows: `docs/images/chief-demo.gif` goes from the typed `tos chief start`
  straight to the poller's tab, and never shows the line whose reason in brackets is now shorter. Recording it
  needs `cargo build --release` and the real Claude Code.
- **No release build.** The poller running on this machine is `target/release/tos chief poll`. It keeps the
  old script until the next `cargo build --release`; its settings say `MUX=auto`, which the new script accepts.
