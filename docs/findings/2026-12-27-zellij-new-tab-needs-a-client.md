# Finding: zellij 0.45 and later can't open a tab while nobody is attached, so `tos chief` only works fully on zellij 0.44

**Date:** 2026-12-27 · **Plan it bears on:** [chief in termos](../plans/2026-12-27-chief-in-termos.md), open
question 1 (whether `tos chief` keeps driving zellij) ·
**Earlier findings:** [prbot on `tos` and zellij](2026-11-10-prbot-on-tos-and-zellij.md) (zellij 0.44.1, all
tests passed), [prbot into termos](2026-12-27-prbot-into-termos.md) (zellij 0.46.1, the zellij rounds fail)

## Question

While solving the issue "a test of `tos chief` sends a real desktop notification", the Python tests in
`crates/tos/chief/tests` failed: 58 of 74. Two things needed an answer:

1. **Why do they fail?** The decision that depends on it: whether the tests need fixing, or `tos chief` does.
2. **Which zellij versions does `tos chief` still work with?** The decision that depends on it: whether
   `tos chief` keeps driving zellij at all. The plan for moving chief into termos left that open, on the
   grounds that "keeping it costs nothing today".

## Method

Machine: Linux 6.8.0-155, x86_64, Python 3.12.3, `tos` 0.4.22 (`target/release/tos`, first on `PATH`).

zellij programs:

| Version | Released | Where it came from |
|---|---|---|
| 0.44.3 | 2026-05-13 | `zellij-x86_64-unknown-linux-musl.tar.gz` from `github.com/zellij-org/zellij/releases` |
| 0.45.0 | 2026-08-20 | the same file of that release |
| 0.45.1 | 2026-08-28 | the same file of that release |
| 0.46.0 | 2026-11-11 | `/snap/zellij/72/bin/zellij`, the snap's previous revision, still on disk |
| 0.46.1 | 2026-11-24 | `/snap/bin/zellij`, the installed snap (revision 73, refreshed 2026-12-15) |
| 0.46.2 | 2026-12-23 | `zellij-x86_64-unknown-linux-musl.tar.gz` from the releases page; the newest release |

Each downloaded file matched the release's published `zellij-x86_64-unknown-linux-musl.sha256sum`. They were
unpacked in a scratch folder and run from there; nothing was installed.

1. **The tests,** from a tab that `tos chief` opened for an issue, so its environment has `TOS_CHIEF_CONFIG`,
   `TOS_CHIEF_STATE`, `TOS_CHIEF_TOS` and `TOS_CHIEF_TAB`:

   ```sh
   # as CLAUDE.md says
   env -u TOS_SESSION -u TOS_PANE_ID python3 -m unittest discover -s crates/tos/chief/tests
   # without chief's own variables as well
   env -u TOS_SESSION -u TOS_PANE_ID -u TOS_CHIEF_CONFIG -u TOS_CHIEF_TOS -u TOS_CHIEF_STATE -u TOS_CHIEF_TAB \
     python3 -m unittest discover -s crates/tos/chief/tests
   # the same, with another zellij first on PATH
   PATH=<folder of that zellij>:$PATH env -u … python3 -m unittest discover -s crates/tos/chief/tests
   ```

2. **One command by hand,** with [scripts/2026-12-27-zellij_new_tab.py](scripts/2026-12-27-zellij_new_tab.py). It
   starts a throwaway session (its own `HOME` and `ZELLIJ_SOCKET_DIR`), runs the command `tos chief` uses to
   open a tab, and then asks zellij what is there:

   ```sh
   zellij -s SESSION action new-tab -n probe -c FOLDER -- sh -c 'pwd > FOLDER/ran; exec sleep 300'
   zellij -s SESSION action list-tabs -j -s
   zellij -s SESSION action list-panes -j -c -s -t
   ```

   It was run for each zellij above, in four cases that differ in who is attached when `new-tab` runs:

   ```sh
   python3 -I docs/findings/scripts/2026-12-27-zellij_new_tab.py ZELLIJ background 40x120 0
   python3 -I docs/findings/scripts/2026-12-27-zellij_new_tab.py ZELLIJ background 40x120 3
   python3 -I docs/findings/scripts/2026-12-27-zellij_new_tab.py ZELLIJ attached 40x120 3
   python3 -I docs/findings/scripts/2026-12-27-zellij_new_tab.py ZELLIJ detached 40x120 3
   python3 -I docs/findings/scripts/2026-12-27-zellij_new_tab.py ZELLIJ late-attach 40x120 1   # 0.44.3 and 0.45.1 only
   ```

   | Case | Who is attached when `new-tab` runs | Where `tos chief` meets it |
   |---|---|---|
   | `background` | nobody, ever: the session came from `attach --create-background` | chief's own session: `tos chief start` typed outside any session, or `SESSION=chief` |
   | `attached` | a client, in a pseudo-terminal of 40 rows by 120 columns | `tos chief start` typed in your own zellij session, while you stay attached |
   | `detached` | nobody now: a client was attached, and its terminal went away | your own session after you detach or close the terminal; the poller keeps running |
   | `late-attach` | nobody; a client attaches after the tab was opened | you attach to chief's own session to look at its tabs |

3. **zellij's issue tracker,** through GitHub's API (`api.github.com/repos/zellij-org/zellij/issues/5594`,
   `/pulls/5612`, `/issues/6205`) and a web search for the log line.

## Results

### 1. The tests

| Run | zellij on `PATH` | Ran | Failed |
|---|---|---|---|
| Only `TOS_SESSION` and `TOS_PANE_ID` unset | 0.46.1 | 74 | 58 (28 failures, 30 errors), in most classes |
| Chief's four variables unset as well | 0.46.1 | 74 | 8 (7 failures, 1 error), all in the class `Zellij` |
| The same | 0.44.3 | 74 | **0** |
| The same | 0.45.1 | 74 | 7 (6 failures, 1 error), all in the class `Zellij` |
| The same | 0.46.2 | 74 | 9 (8 failures, 1 error), all in the class `Zellij` |

The first row is the same with and without the change to `crates/tos/tests/chief.rs` made for the issue.

What the 50 extra failures of the first row look like: the test's copy of `chief.py` reads the real settings
file, not the one the test wrote beside it.

```
FAIL: test_one_pair_of_quotes_is_removed (test_chief.Config.test_one_pair_of_quotes_is_removed)
    self.assertEqual(m.CFG["MESSAGE_REVIEW"], 'Review #{n} "carefully"')
AssertionError: 'Review PR #{n}. Skip reading in /review. Wait fo[35 chars]Hub.' != 'Review #{n} "carefully"'

FAIL: test_it_says_what_works_and_what_doesnt (test_chief.Check.test_it_says_what_works_and_what_doesnt)
AssertionError: "ok  multiplexer: tos, session 'chief' (tos 0.3.1 (extension API 2))" not found in
"ok  python: 3.12.3 (3.9 or later)\nok  settings: /home/…/.config/termos/chief.env\nok  multiplexer: tos,
session 'main' (tos 0.4.22 (extension API 2)) (where start put it)\n…
```

`crates/tos/chief/chief.py`, lines 57 to 60, is why:

```python
TOS = os.environ.get("TOS_CHIEF_TOS") or None  # the tos that started this
CONFIG_FILE = os.environ.get("TOS_CHIEF_CONFIG") or os.path.join(HERE, "chief.env")  # your settings
STATE_DIR = os.environ.get("TOS_CHIEF_STATE") or HERE  # what the poller and the tabs write
```

What the `Zellij` failures look like (0.46.1):

```
ERROR: test_a_round (test_chief.Zellij.test_a_round)
FileNotFoundError: [Errno 2] No such file or directory: '/proc/None/environ'

FAIL: test_an_issue_round (test_chief.Zellij.test_an_issue_round)
AssertionError: 'iss-widgets-export' not found in ['home']

FAIL: test_session_auto_outside_any_session_uses_chiefs_own (test_chief.Zellij.…)
AssertionError: Lists differ: ['home'] != ['home', 'tos-chief']
```

After the runs with chief's variables set, the real queue and the real poller were as before: the folders
`todo`, `doing` and `done` of `~/tos-issues` were last changed at 19:31, when the real poller opened this
issue's tab, and the real poller's log had no line from a test.

### 2. `new-tab`, by version and by who is attached

In every cell `new-tab` **exited with status 0 and wrote nothing to stderr**.

| zellij | `background` (nobody, ever) | `attached` | `detached` (nobody now) | `late-attach` |
|---|---|---|---|---|
| 0.44.3 | tab listed, command ran | tab listed, command ran | tab listed, command ran | tab and its command still there |
| 0.45.0 | tab listed, command ran; the log has the error below | tab listed, command ran | tab listed, command ran; the log has the error | not run |
| 0.45.1 | tab listed, command ran, but `list-panes` shows no pane in the tab; the log has the error | tab listed, command ran | tab listed, command ran; the log has the error | **the tab is gone** once the client attaches |
| 0.46.0 | **no tab, command not run** | tab listed, command ran | **no tab, command not run** | not run |
| 0.46.1 | **no tab, command not run** | tab listed, command ran | **no tab, command not run** | not run |
| 0.46.2 | **no tab, command not run** | tab listed, command ran | tab listed, **command not run** | not run |

The error, in `/tmp/zellij-1000/zellij-log/zellij.log`, each time the tab didn't open (0.46.1):

```
ERROR |zellij_server::tab::layou| … zellij-server/src/tab/layout_applier.rs:1151: No floating pane in layout for terminal 1, closing it
ERROR |zellij_server::tab       | … zellij-server/src/tab/mod.rs:2451: Failed to apply layout: Not enough room for panes
```

One run in full, zellij 0.46.1, `background`, 3 seconds after the session was ready:

```
== zellij 0.46.1  case=background  size=40x120
create-background: 0
session running: True
waited 3s before new-tab
new-tab: exit 0 stdout '1' stderr ''
the tab's command ran: False
tabs: [(0, 'Tab #1')]
panes: [(0, '/bin/bash', '', '')]
```

and the same zellij with a client attached:

```
== zellij 0.46.1  case=attached  size=40x120
new-tab: exit 0 stdout '1' stderr ''
the tab's command ran: True /tmp/zp-x9yokt0w
tabs: [(0, 'Tab #1'), (1, 'probe')]
panes: [(0, '/bin/bash', '', ''), (1, 'sleep 300', '', '')]
```

Two details of the probe, so they aren't read as results:

- With 0 seconds between the session being ready and `new-tab`, zellij 0.46 in the `background` case prints no
  tab id and logs no error; with 3 seconds it prints the id `1` and logs the error. No tab either way.
- `attached` with 0 seconds fails on 0.46.0 and 0.46.1. The probe's pseudo-terminal doesn't answer the
  questions zellij's client asks its terminal, so the client hasn't finished attaching yet. A real terminal
  that has been attached for a while is the 3-second case.

### 3. zellij's issue tracker

| | Title | Opened | State on 2026-12-27 |
|---|---|---|---|
| [Issue 5594](https://github.com/zellij-org/zellij/issues/5594) | Tabs created in a detached session are discarded when the first client attaches | 2026-09-08 | open |
| [Pull request 5612](https://github.com/zellij-org/zellij/pull/5612) | fix: give tabs created in a detached session a real size | 2026-09-13 | open, not merged |
| [Issue 6205](https://github.com/zellij-org/zellij/issues/6205) | Allow setting the size of a session created with `attach --create-background` | 2026-12-22 | open |

The search's summary of issue 5594, not checked here beyond the table above: since 0.45 a tab takes its size
from the clients attached to the session, so with no client there is no size to lay the new tab out in.

The snap (`snap info zellij`) offers 0.46.1 on every channel. Its previous revision on this machine is 0.46.0.

## Conclusions

The example that shows both causes at once is `tos chief start` typed outside any session, with zellij 0.46.1:

```
 tos chief (chief.py)                                              zellij server, session "chief"
 --------------------                                              ------------------------------
 1. zellij attach --create-background chief ─────────────────────► starts with one tab; nobody attached
 2. zellij -s chief action new-tab -n tos-chief
      -c STATE_FOLDER -- tos chief poll ─────────────────────────► 3. has no client to size the tab for:
                                                                       "Not enough room for panes",
                                                                       closes the new pane; no tab
 4. ◄──────────────── exit status 0, nothing on stderr ───────────
 5. prints "poller started in zellij session 'chief'"
    (open_tab and cmd_start look only at the exit status)          no poller is running
```

1. **50 of the 58 failures are the tests' own doing, and are worth fixing.** They only happen in a tab that
   `tos chief` opened, which is where every Claude that solves an issue for this repository runs them. The fix
   is in the tests: take chief's four variables out of the environment before a copy of `chief.py` is loaded
   or run. `docs/chief.md` says of these tests that "your settings, state and sessions are never touched";
   from such a tab they read the real settings file today. Nothing real was changed by the runs here.
2. **The `Zellij` failures are not a fault of the tests.** They report something true: with zellij 0.45.0 or
   later, a tab can't be opened in a session nobody is attached to, and zellij says the command succeeded.
   Making the tests pass would hide it.
3. **`tos chief` works fully only on zellij 0.44** (0.44.1 by the 2026-11-10 finding, 0.44.3 here).
   - **0.45.0 and 0.45.1:** a tab opened while nobody is attached runs its command, and zellij logs the same
     error. On 0.45.1 the tab has no pane that `list-panes` shows, and it is thrown away when someone attaches
     (0.45.0 wasn't taken that far).
   - **0.46.0, 0.46.1 and 0.46.2,** the newest: it works only while a client is attached to the session. In
     chief's own background session, and in your own session after you detach, no tab opens.
   - No released zellij has the fix: the pull request for it has been open since 2026-09-13.
4. **`tos chief` can't tell.** `open_tab` and `cmd_start` in `chief.py` check `new-tab`'s exit status, which is
   0. So `tos chief start` prints "poller started" when no poller runs.
5. **"Keeping zellij costs nothing today" no longer holds.** That was the reason the plan for moving chief
   into termos kept it. Today it costs 7 to 9 failing tests on any zellij from the last four months, and a
   `tos chief` that fails without saying so for anyone who picks `MUX=zellij` with a current zellij.
6. **The zellij tests have failed on this machine since the snap went from 0.44.1 to 0.46.0.** The folder of
   the snap's revision 72 is dated 2026-11-18 (**estimate** of when; the snap's own history wasn't read).

**Still unknown:**

- **What `tos chief` does next after a tab silently didn't open:** whether the pull request or issue is
  recorded as started, and whether an issue then moves to `done/` because "its tab closed". Not run.
- **zellij 0.44.0 and 0.44.2,** and zellij on macOS. Not run.
- **Whether zellij's fix will be merged,** and in which release.
