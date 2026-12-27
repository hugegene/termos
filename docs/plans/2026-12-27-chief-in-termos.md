# Plan: prbot moves into termos as `tos chief`

**Status:** built and committed 2026-12-27; in use on this machine; not released yet (see "Steps" and
"Checked") · **Reverses:** the 2026-11-10 decision that
[prbot is its own repo](2026-11-10-prbot-extension.md) · **Comes before:**
[the issue queue](2026-12-27-issue-queue.md), which is now built on this ·
**Findings:** [what moving prbot into termos has to change](../findings/2026-12-27-prbot-into-termos.md)

## Decision

prbot is the Python script in `~/prbot` that searches GitHub every 60 seconds and opens a Claude tab for each
pull request that needs you. You asked (2026-12-27) to ship it with termos, perhaps renamed "tos-chief".

- **It becomes `tos chief`,** a command of `tos`: `tos chief start`, `tos chief ls`, `tos chief done` and so
  on. In prose it is "chief": the one that hands work to Claude tabs. Pull requests are its first kind of
  work; the [issue queue](2026-12-27-issue-queue.md) is the second.
- **It stays a Python script,** `crates/tos/chief/chief.py`, copied from prbot at commit `824287e` and renamed.
- **The script travels inside the `tos` program,** the way the Neovim config does (finding, conclusion 1).
  `tos chief` writes it to `~/.local/share/termos/chief/` when the copy there is missing or different, then
  runs it with `python3`. The installer, the release tarball and `tos update` don't change.
- **Your settings move to `~/.config/termos/chief.env`,** and state and logs to `~/.local/state/termos/chief/`.
- **Everything that named a file in prbot's folder names a command instead.** The first message ends with
  "run tos chief done", not "run /home/you/prbot/bin/prbot done". The `bin/` wrappers are gone.
- **It needs Python 3.9 or newer only when you run `tos chief`.** The rest of `tos` doesn't.
- **It still drives zellij** when `MUX=zellij`. Nothing about what it does changes in this move.

```
 ┌─────────────────────────────┐ 1. tos chief start        ┌──────────────────────────────────┐
 │ tos (the program)           │ ─────────────────────────▶│ ~/.local/share/termos/chief/     │
 │  chief.py is inside it,     │ 2. writes chief.py there  │   chief.py, config.example.env   │
 │  like the Neovim config     │    if missing or changed  └────────────────┬─────────────────┘
 └──────────────▲──────────────┘                                            │ 3. python3 chief.py start,
                │                                                           │    told where tos, the settings
                │ 4. tos action new-tab -n poller                           │    and the state are
                │       -- tos chief poll                                   ▼
                │                                          ┌──────────────────────────────────┐
                └──────────────────────────────────────────│ chief.py (Python)                │
                                                           │  reads ~/.config/termos/chief.env│
                                                           │  writes ~/.local/state/termos/   │
                                                           │         chief/state.json, …      │
                                                           └──────────────────────────────────┘
```

## Example: a review request for pull request 487

1. **You type `tos chief start`** in a tab of your session "main".
2. **`tos` writes `chief.py`** to `~/.local/share/termos/chief/chief.py` (the first time, and after each
   `tos update` that changes it).
3. **`tos` runs `python3 …/chief.py start`** with three variables: `TOS_CHIEF_TOS` (this `tos`),
   `TOS_CHIEF_CONFIG` (`~/.config/termos/chief.env`) and `TOS_CHIEF_STATE` (`~/.local/state/termos/chief`).
4. **The script opens the poller's tab** with `tos -s main action new-tab -n poller -- tos chief poll`.
5. **A minute later the poller finds the review request** and opens
   `tos -s main action new-tab -n rev-487 -c ~/src/widgets -- tos chief run review acme/widgets 487`.
6. **That tab starts Claude** with "Review PR #487. Wait for me before posting anything to GitHub. When I say
   "close the tab", run tos chief done after everything else I asked for in that message (such as posting)
   has succeeded."
7. **You say "post it and close the tab".** Claude runs `tos chief done`; the tab shows `✓ rev-487` and
   closes 15 seconds later.

## What changes for someone who used prbot

| prbot | `tos chief` |
|---|---|
| `git clone …/prbot ~/prbot` | nothing: it comes with `tos` |
| `cp config.example.env config.env` | `tos chief init` writes `~/.config/termos/chief.env` |
| `./bin/start`, `./bin/stop` | `tos chief start`, `tos chief stop` |
| `./bin/prbot check`, `ls`, `cleanup`, `done` | `tos chief check`, `ls`, `cleanup`, `done` |
| `./bin/new-job review 487` | `tos chief new-job review 487` |
| `./bin/pr-threads 487` | `tos chief threads 487` |
| `{prbot}/bin/pr-threads {n}` in your own messages | `{chief} threads {n}` |
| `~/prbot/state.json`, `prbot.log`, `worktrees.json` | `~/.local/state/termos/chief/state.json`, `chief.log`, `worktrees.json` |
| its own session, `prbot` | its own session, `chief` |
| `PRBOT_TAB` in a tab's environment | `TOS_CHIEF_TAB` |

**To bring your own set-up over:** `tos chief init --from ~/prbot` copies `config.env`, `state.json` and
`worktrees.json` to their new homes, and never overwrites a file that is already there. Stop the old poller
first (`~/prbot/bin/stop`).

## Options considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| How it ships | Inside the `tos` program, written out on first use | **Beside `tos` in the tarball:** the installer copies only `tos`, and `tos update` runs the installer, so both would change (finding, result 1). **Rewritten in Rust:** 1,493 lines and 675 lines of tests to redo before anything ships; it can follow later, behind the same commands. |
| The name | `tos chief` | **`tos-chief` as its own program:** a second file to install and update. **Keep `prbot`:** it does more than pull requests once the issue queue is in. |
| Where the script lives in git | `crates/tos/chief/` | **A top-level `chief/`:** `include_str!` reads from the crate, as `crates/tos/nvim/init.lua` does. |
| History | A plain copy that records commit `824287e` | **`git subtree`:** six commits; they stay in `hugegene/prbot`. |
| Where settings and state go | `~/.config/termos/chief.env`, `~/.local/state/termos/chief/` | **Beside the script:** that folder is rewritten by `tos`. |
| zellij | Kept | **Dropped:** it would remove about 100 lines and half the multiplexer tests (**estimate**), but this move changes no behaviour. See the open questions. |

## How the script finds its files

`tos chief` sets three variables. Without them (a test, or the script run by hand from the repository) it
works as prbot did, with everything beside the script. That keeps the tests' shape (finding, conclusion 3).

| | Run by `tos chief` | Run directly |
|---|---|---|
| Settings | `$TOS_CHIEF_CONFIG` | `config.env` beside the script |
| State, log, lock | `$TOS_CHIEF_STATE` | beside the script |
| The command it tells others to run | `tos chief …` (`$TOS_CHIEF_TOS chief …` in hooks and tabs) | `python3 /path/chief.py …` |
| The `tos` it drives | `$TOS_CHIEF_TOS` | `tos` on `PATH` |

`$TOS_CHIEF_TOS` is `~/.local/bin/tos` when that is this program, so tabs opened after a `tos update` run
the new version. It is the same rule the docs pane's hook uses (`agents::tos_path`).

## Steps

1. **Copy and rename** (done): `prbot.py` → `crates/tos/chief/chief.py`, `tests/test_prbot.py` →
   `crates/tos/chief/tests/test_chief.py`, `config.example.env`. No `bin/`.
2. **The script** (done): the three variables; `tos chief …` in tab commands, hooks, allowed commands and
   messages; `{chief}` replaces `{prbot}`; `init [--from FOLDER]`; the session and the variable renamed.
3. **Its tests** (done): a stand-in `claude` on `PATH` replaces the stand-in `bin/run-claude`, so the round
   now goes through `run` itself; new tests for the three variables and for `init`.
4. **`tos chief`** (done): `crates/tos/src/chief.rs` writes the files and starts `python3`; says what to
   install when `python3` is missing. `docs/cli/chief.md` is generated.
5. **Docs** (done): `docs/chief.md` (the guide, from prbot's README), `README.md`, `site/index.html`,
   `docs/cli.md`, `CLAUDE.md`, `scripts/release-README.md`; the demo GIF copied to
   `docs/images/chief-demo.gif`.
6. **Continuous integration** (done): `python3 -m unittest discover -s crates/tos/chief/tests` on Linux,
   with the built `tos` on `PATH`.
7. **On this machine** (done 2026-12-27): `tos chief init --from ~/prbot`, then `tos chief start`; the saved
   `prbot` session deleted with `tos delete-session prbot`. `init` now says each file it wrote once, and asks
   for `REPO_DIRS` only when the settings have none.
8. **Yours to do:** decide what `hugegene/prbot` becomes (below), and release: a new version and its tag.

## Checked (2026-12-27)

Numbers and commands are in the [finding](../findings/2026-12-27-prbot-into-termos.md), result 5.

- **By hand, in a throwaway session:** `tos chief start` put the poller in a tab running `tos chief poll`; a
  job's tab ran `tos chief run review acme/widgets 487`; Claude's stand-in was told "run tos chief done";
  `tos chief done` closed the tab after the delay; `tos chief stop` stopped the poller.
- **`cargo test --workspace`:** passes, with two new tests of `tos chief` in `crates/tos/tests/chief.rs`.
- **The script's own tests:** 36 pass, the rounds on a real `tos` session included.
- **Its 5 rounds on zellij fail on this machine,** and the same 5 fail in untouched prbot, so the move didn't
  cause it. In both, zellij never runs the poller's command. Not looked into further.
- **Formatting and lints:** clean, for Linux and for the macOS target.

## Not covered

- **The demo GIF** still shows the old commands. It needs recording again.
- **`hugegene/prbot` on GitHub** is untouched. It is public, so what happens to it is your call: a README that
  points here, then archive it, is the usual way.
- **GitHub's address can be replaced** with the variable `TOS_CHIEF_GITHUB_API`. It is there for the tests,
  which point it at a closed port; it isn't documented for users.
- **The site** says `tos chief` as soon as `main` is pushed, and the command exists only from the next
  release. Push them together.

## Open questions

1. **zellij.** A command of `tos` that drives zellij is unusual. Keeping it costs nothing today; dropping it
   would simplify the script and its tests.
   *Measured later on 2026-12-27: keeping it does cost something now. zellij 0.45.0 and later can't open a
   tab while nobody is attached, so `tos chief` works fully only on zellij 0.44, and its zellij tests fail on
   anything newer; see [the finding](../findings/2026-12-27-zellij-new-tab-needs-a-client.md). Decided the same day:
   zellij is dropped; see [chief without zellij](2026-12-27-chief-without-zellij.md).*
2. **The tab named "poller".** It could become "chief". Left as it is. *Changed later on 2026-12-27: the tab is now
   named `tos-chief`; see [2026-12-27-poller-tab-named-tos-chief.md](2026-12-27-poller-tab-named-tos-chief.md).*
