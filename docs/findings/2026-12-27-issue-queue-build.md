# Finding: building the issue queue in `tos chief`

**Date:** 2026-12-27 · **Plan:** [the issue queue](../plans/2026-12-27-issue-queue.md) ·
**Earlier finding:** [what an issue queue has to work with](2026-12-27-issue-queue.md)

## Question

Three things the plan's steps depended on, checked while building:

1. **Where in the poller's loop can the queue be looked at?** The plan put it between the looks at GitHub,
   in 5-second steps on the same thread. That works only if a look at GitHub returns quickly when GitHub
   can't be reached.
2. **Does the real Claude Code accept the issue tab's command line?** `--add-dir` takes a list of folders, so
   the plan puts it before `-n NAME` and the message last. If Claude Code took the message for a folder, the
   tab would start with no first message.
3. **Does it work?** The tests, and one round by hand.

## Method

Machine: Linux 6.8.0-155, Python 3 from the system, Claude Code 2.1.358, `tos` 0.4.21 plus this change
(`target/debug/tos`), zellij 0.46.1 (snap).

1. `crates/tos/tests/chief.rs`, test `the_poller_works_through_the_issue_queue`: a throwaway home folder, a
   stand-in `gh` and `claude`, `chief.env` with `POLL_SECS=3600`, `ISSUE_POLL_SECS=1` and an issue already in
   `todo/`; `TOS_CHIEF_GITHUB_API=http://127.0.0.1:9`, a port nothing listens on, so GitHub can't be reached.
   `tos chief start`, then wait up to 15 seconds for the stand-in `claude` to be started. Run once with the
   queue looked at on the poller's own thread, after each look at GitHub, and once with the queue on a thread
   of its own.
2. In a scratch folder with `queue/doing/issue.md` holding "The secret word is plum." and an empty settings
   file, from the folder `work` beside it:

   ```
   claude --settings <scratch>/settings.json --permission-mode auto --add-dir <scratch>/queue \
     --effort low -n iss-probe -p "Read the file <scratch>/queue/doing/issue.md and answer with only the
     secret word in it."
   ```

3. - `env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline --workspace`
   - `PATH="$PWD/target/debug:$PATH" env -u TOS_SESSION -u TOS_PANE_ID python3 -m unittest discover -s crates/tos/chief/tests`
   - `cargo fmt -p tos -p finder-core --check`, `cargo clippy --offline --no-deps -p tos -p finder-core --all-targets -- -D warnings`
   - By hand, in a throwaway session `tryq` with throwaway settings, state and socket folders: three files
     written to `todo/` two seconds after `tos chief start` (a good one, one with no `repo:` line, a second
     good one), then `tos chief ls`, `tos chief check`, closing the first issue's tab with
     `tos -s tryq action close-tab-by-id`, and `tos chief ls` again.

## Results

1. **Queue on the poller's own thread:** the test failed. After 15 seconds no tab had opened:

   ```
   no tab started Claude. Tabs: [("home", 1), ("poller", 2)]. Log:
   2026-12-27 12:25:24  poller started as @tester; activity after 2026-12-27T04:25:24Z counts; every 3600s
   2026-12-27 12:25:24  issue queue: /tmp/.tmpERbTCJ/queue; looked at every 1s
   ```

   `gh_request` in `chief.py` tries a request that can't connect six times, sleeping 1, 2, 4, 8 and 16 seconds
   between tries: 31 seconds before the first look at GitHub gives up.

   **Queue on a thread of its own:** the test passed, 3 tests in 1.55 s.

2. Claude Code answered:

   ```
   plum
   ```

3. - `cargo test --offline --workspace`: all pass. `tos` unit tests 186 passed, 1 ignored;
     `tests/chief.rs` 3 passed; `tests/e2e.rs` 55 passed, 3 ignored; `alacritty_terminal` 132 and 45;
     `finder-core` 42.
   - Python: 56 ran. Every class but `Zellij` passed (49 tests, 8.1 s, when run without that class). `Zellij`:
     6 failures and 1 error, in 6 tests:

     ```
     ERROR: test_a_round (test_chief.Zellij.test_a_round)
     FAIL: test_an_issue_round (test_chief.Zellij.test_an_issue_round)
     FAIL: test_a_tab_named_poller_isnt_enough (test_chief.Zellij.test_a_tab_named_poller_isnt_enough)
     FAIL: test_mux_auto_uses_the_one_you_start_it_in (test_chief.Zellij.test_mux_auto_uses_the_one_you_start_it_in)   (twice)
     FAIL: test_session_auto_joins_the_session_you_start_it_in (test_chief.Zellij.test_session_auto_joins_the_session_you_start_it_in)
     FAIL: test_session_auto_outside_any_session_uses_chiefs_own (test_chief.Zellij.test_session_auto_outside_any_session_uses_chiefs_own)
     ```

     Five of the six are the tests that already failed before this change, in prbot's own untouched copy too
     ([finding, result 5](2026-12-27-prbot-into-termos.md)). The sixth is the new issue round on zellij:

     ```
     AssertionError: 'iss-widgets-export' not found in ['home']
     ```

   - `cargo fmt --check`: no output. `cargo clippy`: no warnings.
   - By hand:

     ```
     --- ls
     open tabs:
       iss-widgets-export-button
     issues in /tmp/tchq-zpIA/queue:
       doing  iss-widgets-export-button    Export does nothing
       todo   iss-broken                   2026-12-27-1531-broken.md (skipped: it has no `repo:` line between two `---` lines at the top)
       todo   iss-widgets-second           Second thing
       done   0
     --- check
     ok  settings: /tmp/tchq-zpIA/config/termos/chief.env
     ok  issue queue: /tmp/tchq-zpIA/queue (2 in todo, 1 in doing, 0 in done)
     --- settings file hooks
     [{"matcher": "Write|Edit|MultiEdit|Bash", "hooks": [{"type": "command", "command": "/home/hugegene/termos/target/debug/tos hook --agent claude", "timeout": 10}]}]
     ['Stop', 'Notification', 'UserPromptSubmit', 'PostToolUse']
     --- close the tab
     open tabs:
       iss-widgets-second
     issues in /tmp/tchq-zpIA/queue:
       doing  iss-widgets-second           Second thing
       todo   iss-broken                   2026-12-27-1531-broken.md (skipped: it has no `repo:` line between two `---` lines at the top)
       done   1
     --- log
     2026-12-27 12:29:37  poller started as @tester; activity after 2026-12-27T04:29:37Z counts; every 3600s
     2026-12-27 12:29:37  issue queue: TMP/queue; looked at every 1s
     2026-12-27 12:29:42  opened tab iss-widgets-export-button: Export does nothing
     2026-12-27 12:29:46  issue done: 2026-12-27-1530-widgets-export-button.md (its tab closed)
     2026-12-27 12:29:46  issue 2026-12-27-1531-broken.md skipped: it has no `repo:` line between two `---` lines at the top
     2026-12-27 12:29:46  opened tab iss-widgets-second: Second thing
     ```

## Conclusions

1. **The queue runs on a thread of its own in the poller.** On the poller's thread it would stand still for
   31 seconds or more each time GitHub can't be reached, which is exactly when the plan wants it to keep
   moving. The plan's step for the loop is changed to say so.
2. **The command line is right:** with `--add-dir FOLDER` before `-n NAME` and the message last, Claude Code
   2.1.358 takes the message as the message and can read a file in the added folder from another folder.
3. **It works on `tos`:** one issue at a time, oldest first, a file with no `repo:` skipped and said once, the
   issue moved to `done/` when its tab closes, and the next one started in the same look.

**Still unknown:**

- **zellij.** The issue round fails there, as every zellij round on this machine does, before and after this
  change: this machine's zellij (0.46.1, from snap) doesn't run a new tab's command. So the queue is untested
  on zellij.
- **A real issue solved by a real Claude,** from `todo/` to `done/`, in your own session. Result 2 checked the
  command line with one question; the rounds above used a stand-in for Claude.
- **Writing to the issue file.** Result 2 shows the added folder can be read. Whether adding `## Result` to
  the file asks for permission depends on your permission mode; in `auto` it isn't expected to (**estimate**).
