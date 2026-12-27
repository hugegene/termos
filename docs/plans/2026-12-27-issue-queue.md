# Plan: an issue queue in `~/tos-issues`, solved one at a time in Claude tabs

**Status:** built, tested on `tos` and committed; turned on on this machine 2026-12-27 (see "Left for you");
not released yet · **Date:** 2026-12-27 · **Code changes:** in `crates/tos/chief/` ·
**Builds on:** [prbot moved into termos as `tos chief`](2026-12-27-chief-in-termos.md) ·
**Findings:** [what an issue queue has to work with](../findings/2026-12-27-issue-queue.md),
[building it](../findings/2026-12-27-issue-queue-build.md)

**Changed 2026-12-27, later the same day:** prbot moved into termos as `tos chief`, so this plan now changes
`crates/tos/chief/chief.py`, the commands are `tos chief …`, and the setting goes in
`~/.config/termos/chief.env`. What the queue does is unchanged.

**Changed 2026-12-27, later again:** "one issue at a time" became "one issue at a time in each repository":
issues for different `repo:` folders are solved at the same time. See
[the plan for that](2026-12-27-one-issue-per-repository.md). The text below is as it was written.

**Changed 2026-12-27, after it was turned on:** an issue file can name the issues it depends on, on a
`depends:` line beside `repo:`, and the poller solves those first. That is a plan of its own:
[an issue names the issues it depends on](2026-12-27-issue-dependencies.md). Where this plan says the poller
reads only `repo:` and the heading, and takes the first name in `todo/`, that plan adds to it.

**Changed 2026-12-27, when it was built** (each is marked where it applies below):

- The queue is looked at on **a thread of its own** in the poller, not in 5-second steps between the looks
  at GitHub: a look at GitHub that can't connect takes 31 seconds to give up
  ([building it, result 1](../findings/2026-12-27-issue-queue-build.md)).
- The text for the issue folder's `CLAUDE.md` is `crates/tos/chief/issues-CLAUDE.md`, inside the `tos`
  program like the script, and **the poller writes it** to `ISSUES_DIR/CLAUDE.md` when there is none (since
  later that day: on every start, see the next change). The plan had it as a page in `docs/` to copy by hand.
- A file that can't start, or a tab that can't be opened, is said **once**, and again only when the file
  changes.
- A file moved to a folder that already has that name gets a number (`…-2.md`), so nothing is overwritten.

**Changed 2026-12-27, later: the poller always writes the guide.** Each time the poller starts with
`ISSUES_DIR` set, it writes the guide that comes with its `tos` to `ISSUES_DIR/CLAUDE.md`, replacing a file
with other text, and says so in its log. Before, it wrote the file only when there was none, so a user who
updated `tos` kept the old guide for ever.

- **Example:** `~/tos-issues/CLAUDE.md` is from before commit `5d3fbfa` and says "At most one file.". You run
  `tos update`, then `tos chief stop` and `tos chief start`. The new poller reads `issues-CLAUDE.md` beside
  its script, sees that the folder's file differs, writes the new text over it and logs
  `issue queue: replaced ~/tos-issues/CLAUDE.md with the guide that comes with this tos`.
- **Decided by the user:** a file changed by hand is replaced too, on every start of the poller and not only
  on the first start after an update; the old text is not kept; the log says that the file was replaced.
- **Considered and turned down:** leaving a changed file alone; replacing only on the first start after the
  guide inside `tos` changed (the poller would remember which text it last copied); keeping a copy of the
  old text in the poller's state folder.

## Decision

- **An issue is one local Markdown file.** Not a GitHub issue: 7 of the 21 folders Claude works in have no
  GitHub repository, and 9 of the rest are public or belong to an employer (finding, conclusion 1).
- **All issues live in one folder, `~/tos-issues`,** directly in the home folder beside the repositories, and
  inside none of them. It is a plain folder; `git init` isn't needed (finding, conclusion 2).
  - It has three folders: `todo/`, `doing/` and `done/`. **The folder a file is in is its state.**
- **You create issues in a tab running `tos claude` in `~/tos-issues`.** Its `CLAUDE.md` tells Claude the file
  format. The docs pane beside it lists every issue.
- **chief's poller watches the folder.** `tos chief` (it was prbot) is the Python script inside `tos` that
  searches GitHub every 60 seconds and opens a Claude tab for each pull request that needs you. It gets a
  second source of work: the
  files in `~/tos-issues/todo/`. A plain script costs nothing while it waits; a Claude tab that keeps checking
  would spend tokens on every check.
- **One issue at a time.** `doing/` holds at most one file, and one issue tab is open. The next issue starts
  only when `doing/` is empty.
- **Each issue is solved by a fresh `tos claude` started in the issue's own repository,** so it reads that
  repository's `CLAUDE.md`, skills and memory. Its first message gives the full path of the issue file.
- **The tab waits for you** (your choice, 2026-12-27). When the tab closes, the poller moves the file to
  `done/` and starts the next one.
- **It is off until `ISSUES_DIR` is set** in `~/.config/termos/chief.env`, so nobody else sees a change.

```
 ┌────────────────────────┐ 1. writes                   ┌────────────────────────────┐
 │ tab "tos-issues"       │    todo/…-docs-width.md     │ folder ~/tos-issues        │
 │ tos claude, started in │ ───────────────────────────▶│   todo/   doing/   done/   │
 │ ~/tos-issues           │                             └────▲────────────────▲──────┘
 └────────────────────────┘                                  │                │
        2. every 5 seconds: lists todo/ and doing/;          │                │ 4. reads the issue file,
           doing/ is empty, so moves the oldest file         │                │    and adds "## Result"
           from todo/ to doing/                              │                │    to it when finished
        6. the issue's tab is gone: moves the file           │                │
           from doing/ to done/                              │                │
                                            ┌────────────────┴───┐    ┌───────┴─────────────────────┐
                                            │ tab "poller"       │    │ tab "iss-termos-docs-width" │
                                            │ tos chief poll,    │───▶│ tos claude, started in      │
                                            │ a plain script     │    │ ~/termos                    │
                                            └────────────────────┘    └─────────────────────────────┘
        3. (the arrow between the two bottom boxes)
           tos action new-tab -n iss-termos-docs-width -c ~/termos -- tos chief run-issue <the file in doing/>
        5. you, in the issue's tab: "close the tab" → Claude runs tos chief done → the tab closes
```

## Example: one issue for termos, start to finish

The issue is made up: "the docs pane should remember its width".

1. **You, in the "tos-issues" tab:** "termos: the docs pane should remember its width when a tab is reopened."
   Claude writes `~/tos-issues/todo/2026-12-27-1530-termos-docs-width.md`:

   ```markdown
   ---
   repo: ~/termos
   ---
   # The docs pane should remember its width

   When I drag the docs pane wider and reopen the tab, it is narrow again. Keep the width per tab.
   ```

2. **The poller, within 5 seconds:** `doing/` is empty, and this is the oldest file in `todo/`. `~/termos`
   exists. It moves the file to `doing/`.
3. **The poller opens a tab** named `iss-termos-docs-width` in `~/termos`, without taking you out of the tab
   you're in. The tab runs:

   ```sh
   tos claude --settings ~/.local/state/termos/chief/cache/claude-settings-issue.json --permission-mode auto \
     --add-dir ~/tos-issues -n iss-termos-docs-width \
     'Solve the issue in /home/you/tos-issues/doing/2026-12-27-1530-termos-docs-width.md. …'
   ```

4. **Claude reads the issue file, works in `~/termos`,** and when it has finished adds a `## Result` section to
   the file. The tab's name becomes `* iss-termos-docs-width` and you get a notification, as with chief's
   pull request tabs today.
5. **You look, ask for changes, then say "push it and close the tab".** Claude pushes, then runs
   `tos chief done`. The tab shows `✓ iss-termos-docs-width` and closes 15 seconds later, unless you
   type something.
6. **The poller, within 5 seconds, sees the tab is gone.** It moves the file to `done/`. `doing/` is empty
   again, so the next file in `todo/` starts at step 2.

## The folder

```
~/tos-issues/
  CLAUDE.md                                     how to write an issue (for the "tos-issues" tab)
  todo/2026-12-27-1530-termos-docs-width.md     waiting, oldest first
  doing/                                        the one being solved (at most one file)
  done/                                         closed, with their "## Result"
```

- **File name:** `YYYY-MM-DD-HHMM-<repository>-<a few words>.md`. Names sort by time, and the poller takes the
  first name. To move an issue to the front, rename it so it sorts first, or tell the "tos-issues" tab.
- **Top of the file:** `repo:` and the folder Claude should start in. The poller reads only that line and the
  first `# ` heading. It reads them by hand: chief uses Python's standard library only, which has no YAML.
- **To cancel an issue:** delete its file from `todo/`. **To reopen one:** move it from `done/` to `todo/`.
- **`~/tos-issues/CLAUDE.md` says:**
  - "When I describe a task, write one file in `todo/` with this name and this top. Check that the folder in
    `repo:` exists (`ls ~`). Don't solve the task yourself."
  - How to reorder, cancel and reopen, as above.
  - "`tos chief ls` shows what is open and what is waiting."

## What the poller does

It checks every 5 seconds (`ISSUE_POLL_SECS`). Each check lists two folders. It asks `tos` for the tabs only
while a file is in `doing/`; a `tos action` call takes about 3 ms
([measured 2026-11-07](../findings/2026-11-07-tb-action-latency.md)).

| It sees | It does |
|---|---|
| `doing/` empty, `todo/` empty | Nothing |
| `doing/` empty, a file in `todo/` | Moves the first file to `doing/`, opens its tab |
| … but the file changed less than 3 seconds ago | Waits one more check, so a file is never read half-written |
| … but the file has no `repo:`, or that folder doesn't exist | Leaves it in `todo/`, notifies you once, takes the next file |
| … but the tab can't be opened | Moves the file back to `todo/`, tries again next check |
| A file in `doing/`, its tab open | Nothing |
| A file in `doing/`, its tab gone, and this poller saw the tab open | Moves the file to `done/` |
| A file in `doing/`, no tab, and this poller never saw one | Moves it back to `todo/`: it was interrupted, for example the session ended |
| A file in `doing/`, and `tos` can't list the tabs | Nothing. A failed call must never count as "the tab closed" |

- **"Saw the tab open" is kept in the poller's memory, not in `state.json`.** After a restart the poller
  knows nothing, so an issue whose tab died with the session starts again instead of being marked done.
- **Issue tabs don't count towards `MAX_JOBS`,** which stays the limit for pull request tabs (yours is 3).
- **The check runs outside the GitHub part of the loop.** Today one `try` wraps the GitHub searches and the
  queue, so a round with no network does nothing (finding, conclusion 3). Issues must keep moving offline.
  - **As built:** on a thread of its own, started by the poller. With a `try` of its own on the poller's
    thread, the queue still stood still for 31 seconds while a look at GitHub kept trying
    ([building it, result 1](../findings/2026-12-27-issue-queue-build.md)).

## How the issue's tab starts Claude

- **Program:** `tos claude` when chief drives `tos`, plain `claude` when it drives zellij. `tos claude` adds
  your `tos` instructions (`agent-prompt.md`, or the default) to the session. Pull request tabs keep starting
  plain `claude`, as today.
- **Settings file:** its own, `~/.local/state/termos/chief/cache/claude-settings-issue.json`. It holds chief's
  three hooks and
  allowed commands, **plus the docs pane's hook** (`PostToolUse`, matcher `Write|Edit|MultiEdit|Bash`,
  command `tos hook --agent claude`).
  - Why: Claude Code uses only the last `--settings` flag (finding, conclusion 4). `tos claude` passes its own
    first, so chief's would replace it and the docs pane would stay empty.
- **`--add-dir ~/tos-issues`:** lets Claude read the issue file and add `## Result` to it from another
  folder. The flag takes a list, so it goes before `-n NAME`, never right before the message.
- **First message,** replaceable with `MESSAGE_ISSUE` in `chief.env`:

  > Solve the issue in {file}. When you have finished, add a "## Result" section to that file saying what you
  > changed. Wait for me before pushing or posting anything.

  followed by the sentence chief always adds: *When I say "close the tab", run tos chief done after
  everything else I asked for in that message (such as posting) has succeeded.*
  - `{file}` is the full path of the file in `doing/`. So yes, the folder's path is in the message, as part
    of that one path. New placeholders: `{file}` and `{title}`.

## Options considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| Where issues are stored | Local Markdown files | **GitHub issues:** can't cover 7 of 21 folders; public or visible to colleagues on 9; two `gh` accounts. They can feed the folder later: a script that copies labelled GitHub issues into `todo/`. |
| One folder or one per repository | One folder, `~/tos-issues` | **A folder in each repository:** "one at a time" needs one order across all of them; the files would show as untracked in each `git status` and could be committed by accident. |
| Git repository or plain folder | Plain folder | **`git init`:** not needed for the docs pane. It can be added later for history without changing anything else. |
| Who watches | chief's poller | **A new script:** would copy about 300 lines of chief: choosing `tos` or zellij, the session, tabs, starting Claude, the hooks, closing (**estimate**). **In Rust:** the script would have to be rewritten first (1,493 lines). **A Claude tab that checks in a loop:** spends tokens on every check, and one conversation would fill with every repository's work. |
| When an issue is done | When its tab closes, however it closes | **Automatically, when Claude finishes:** not chosen by you; later issues would build on work you haven't seen. **Only when you say "close the tab":** then `/exit` or the close-tab key would leave the file in `doing/` and stop the queue until you moved it by hand. |
| How Claude gets the issue | The file's path in the first message | **The issue's text pasted into the message:** Claude would have nowhere to write the result, and a long issue makes a long command line. |

## Steps

All in `crates/tos/chief/`. About 150 lines in `chief.py` and 120 lines of tests (**estimate**).
**As built:** about 260 lines in `chief.py`, 235 lines of Python tests and 110 lines of Rust test (counted
roughly). Steps 1 to 9 are done; 10 and 11 are under "Left for you".

1. **Settings** (`load_config`): `ISSUES_DIR` (empty: off), `ISSUE_POLL_SECS` (5), `MESSAGE_ISSUE`. Add
   `MESSAGES["issue"]` and the placeholders `file` and `title`.
2. **Reading the folder:** `issue_files(folder)` (sorted `.md` names), `read_issue(path)` (the `repo:` folder
   and the title), `issue_tab_name(path)` (`iss-` plus the name without its date and `.md`, at most 24
   characters). At the poller's start, make `todo/`, `doing/` and `done/` if they're missing.
3. **Tab names:** a second pattern, `^(?:[*✓] )?iss-[\w.-]+$`. `cmd_done` and `cmd_hook` accept either
   pattern. `chief_tabs()` stays pull requests only, so `MAX_JOBS` is unchanged.
4. **Starting Claude:** move the general end of `cmd_run` (terminal size, flags, environment, run, close the
   tab) into `start_claude(name, folder, message, …)`. Add the command `run-issue FILE`,
   which uses it with `tos claude`, `--add-dir` and the issue settings file. `settings_file(issue=True)`
   writes that file.
5. **The check:** `issues_step(seen)` does the table above. `spawn_issue(path)` opens the tab the way
   `spawn` does and goes back to your tab.
6. **The loop** (`cmd_poll`): the GitHub part keeps its own `try`. The 60-second sleep becomes 5-second
   steps, each calling `issues_step` in a `try` of its own. `--dry-run` logs what it would open.
   - **As built:** the 60-second sleep is unchanged, and `cmd_poll` starts a thread that calls
     `issues_step` every `ISSUE_POLL_SECS`, each call in a `try` of its own. With `--once` there is no
     thread: the queue is looked at once.
7. **`ls` and `check`:** `tos chief ls` shows the open issue tab and the files waiting, with the reason a
   file was skipped. `tos chief check` shows `ISSUES_DIR` and whether its folders exist.
8. **Tests** (`python3 -m unittest discover -s crates/tos/chief/tests -v`):
   - reading a file: with `repo:`, without it, with a folder that doesn't exist;
   - each row of the table, with the tab list and `spawn_issue` replaced by stubs, including "`tos` can't
     list the tabs" and "the poller restarted";
   - one round in a real throwaway `tos` session and one in zellij: the tab opens in the right folder, and
     closing it moves the file to `done/`.
9. **Docs:** a section in `docs/chief.md`, the three settings in `config.example.env`, and
   `docs/issues-CLAUDE.example.md`, the text for the issue folder's `CLAUDE.md`.
   - **As built:** that text is `crates/tos/chief/issues-CLAUDE.md`. `crates/tos/src/chief.rs` puts it
     inside `tos` and writes it beside the script, and the poller copies it to `ISSUES_DIR/CLAUDE.md` each
     time it starts. An existing `CLAUDE.md` there with other text is replaced (it was never overwritten
     until the later change of 2026-12-27, at the top).
10. **On this machine, once:** `mkdir -p ~/tos-issues/{todo,doing,done}`, write `~/tos-issues/CLAUDE.md`, add
    `ISSUES_DIR=~/tos-issues` to `~/.config/termos/chief.env`, then `tos chief stop` and `tos chief start`.
    - **As built:** only the setting is needed. The poller makes the three folders and the `CLAUDE.md`.
11. **Try it:** one issue whose `repo:` is a scratch folder; watch it go through the six steps of the example.
    Then one real issue.

## Checked (2026-12-27)

Details and output: [building it](../findings/2026-12-27-issue-queue-build.md).

- `cargo test --offline --workspace`: all pass. That includes
  `the_poller_works_through_the_issue_queue` in `crates/tos/tests/chief.rs`, which runs the queue as
  `tos chief` does: `tos chief start`, a file in `todo/`, the tab `iss-widgets-export` opened in the issue's
  folder by `tos claude` with `--add-dir` and the first message, the tab closed, the file in `done/`.
- Python tests: every class but `Zellij` passes (49 tests), with a test for each row of the poller's table.
- `cargo fmt --check` and `cargo clippy`: clean.
- The real Claude Code (2.1.358) accepts the tab's command line and reads a file in the added folder.
- By hand in a throwaway session: three files, one of them without `repo:`; `tos chief ls` and
  `tos chief check` show the queue; closing the first tab moves its file to `done/` and starts the next.

**Not checked:**

- **zellij.** Every zellij round fails on this machine, with and without this change, because its zellij
  doesn't run a new tab's command. The queue is untested there.
- **A real issue in your own session.** That is step 11. A real Claude has solved one in a throwaway session:
  the recording of [the demo GIF](2026-12-27-chief-demo-gif.md), where it fixed the code, ran the tests and
  added `## Result` to the issue's file, twice.

## Left for you

**Done 2026-12-27, at your request:** steps 1 to 4. The poller runs in the tab `poller` of the session `main`,
and made `~/tos-issues`. Step 5 is yours.

1. `cargo build --release`, so that `tos chief` exists.
2. `tos chief init --from ~/prbot`, which copies prbot's settings to `~/.config/termos/chief.env`
   ([the move's plan](2026-12-27-chief-in-termos.md)).
3. Add `ISSUES_DIR=~/tos-issues` to `~/.config/termos/chief.env`.
4. `tos chief start`. The poller makes `~/tos-issues/todo`, `doing`, `done` and `CLAUDE.md`.
5. Open a tab in `~/tos-issues`, run `tos claude`, and describe one small task.

## Not covered

- **GitHub issues as a source.** Later, if you want to add issues from your phone.
- **Pull request tabs in `tos claude`.** They would gain the docs pane the same way; it changes what they do
  today, so it is a separate decision.
- **`tos claude` merging a caller's `--settings` into its own.** That would remove chief's copy of the docs
  pane's hook. A change in termos, not needed for this plan.
- **Several issues at once,** for example one per repository.

## Open questions

1. **"The tab closes, however it closes" means done.** That is how I read "waits for me to close the tab".
   The other reading is that only the words "close the tab" count.
2. **An interrupted issue starts again in a fresh Claude.** It finds whatever the first attempt left in the
   repository. The alternative is to leave the file in `doing/` and notify you.
