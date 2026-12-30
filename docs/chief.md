# tos chief

`tos chief` hands work to Claude tabs. It watches GitHub every minute, and when a PR needs you, it opens a tab with Claude in your own clone of the repo and gives Claude a one-line instruction. Claude uses the repo's own `CLAUDE.md` and skills, such as `/review`. Each message tells Claude to wait for you before posting or pushing.

It can also work through [a queue of your own issues](#the-issue-queue), Markdown files in a folder, one Claude tab at a time.

![tos chief start opens the poller's tab, where its log shows; a review is requested on pull request 2 and the poller opens the tab rev-2, where Claude reviews it and waits before posting; a Claude started in ~/tos-issues is told a task and writes it down as an issue file, shown beside it; the poller's log shows it opening a tab for the issue, where another Claude solves it; closing that tab moves the issue to done](images/chief-demo.gif)

*Recorded by `scripts/demo/chief.py`, with a stand-in for GitHub and the real Claude Code.* There is also
[a 47-second video on YouTube](https://www.youtube.com/shorts/DG4FdkNvbkk), with a voice-over: two issues, each
solved in a Claude tab of its own, then a review of a pull request.

chief comes with `tos`: it is a Python script inside the `tos` program, which `tos chief` writes to `~/.local/share/termos/chief/` and runs. Until December 2026 it was a separate program, [prbot](https://github.com/hugegene/prbot). It drives tos the way any [extension](cli.md) does, through the command line, with commands such as `tos list-sessions`, `tos -s <session> action new-tab` and `tos -s <session> action rename-tab-by-id`. The tabs open in the tos session you start chief in, or, if you start it outside any session, in chief's own background session, `chief`.

```
 ┌────────┐ 1. search, every 60 s  ┌──────────────────────┐ 2. tos -s chief action new-tab -n rev-487 …  ┌──────────────────────┐
 │ GitHub │ ◀───────────────────── │ tab tos-chief:       │ ───────────────────────────────────────────▶ │ session "chief"      │
 └────────┘                        │ tos chief poll       │                                              │  tab rev-487: claude │
                                   └──────────────────────┘                                              └──────────────────────┘
```

## Setup

You need Python 3.9 or later, the [GitHub CLI](https://cli.github.com) logged in (`gh auth login`) and [Claude Code](https://claude.com/claude-code). It runs on Linux and macOS.

```bash
tos chief init       # writes ~/.config/termos/chief.env; then set REPO_DIRS in it
tos chief check      # what's missing, plus a test notification
tos chief start      # inside a tos session, chief joins that session
```

**Coming from prbot:** stop its poller (`~/prbot/bin/stop`), then `tos chief init --from ~/prbot`. That copies its `config.env` to `~/.config/termos/chief.env`, and its `state.json` and `worktrees.json` to `~/.local/state/termos/chief/`, and overwrites nothing. The commands are now `tos chief start`, `stop`, `check`, `ls`, `cleanup`, `new-job` and `threads`; its own session is named `chief`; and in your own messages `{prbot}/bin/pr-threads {n}` becomes `{chief} threads {n}`.

If prbot ran in its own session, `tos list-sessions` still shows it: `prbot (EXITED - attach to restore)`. It holds prbot's `poller` tab, whose command would start the old poller again. `tos delete-session prbot` forgets it.

| Tab | When | First message to Claude | Where Claude works |
|---|---|---|---|
| `rev-N` | your review is requested | "Review PR #N. Wait for me before posting anything to GitHub." | your clone |
| `rerev-N` | your review is re-requested, or the PR's author replies to your review | "My review was re-requested on PR #N." or "The author replied to my review on PR #N: <links>.", then "Pull the PR and check whether the author's replies and any new commits resolve my review comments…" | your clone |
| `fix-N` | reviewers comment on **your** PR | "Address the reviewers' comments on my PR #N. You're in its branch's worktree…" | the PR branch's worktree: yours if one exists, otherwise a new one in `.claude/worktrees/<branch>` |
| `re-N` | you're @mentioned on someone else's PR | "I was mentioned on PR #N: <link>. Draft my reply…" | your clone |

`* rev-N` means Claude has finished its first pass and is waiting for you. `✓ rev-N` means it's about to close.

Each message also ends with: *When I say "close the tab", run tos chief done after everything else I asked for in that message (such as posting) has succeeded.*

## How PRs are found

Every poll runs four GitHub searches, filters what comes back, and turns each PR into at most one job:

```
every 60s (POLL_SECS)    "since" = last poll − 5 min (LAG_SECS), because search indexes slowly
│
├─① search  is:pr is:open review-requested:@me         no time limit: requests open right now
│     │                                                (includes requests to your teams)
│     ├─ this request (its timeline event) already handled? ────────────── skip
│     ├─ you've reviewed (or commented on) this PR before? (a re-request) ─ rerev-N
│     └─ otherwise ─────────────────────────────────────────────────────── rev-N
│
├─② search  is:pr is:open reviewed-by:@me -author:@me updated:>=since
│         + is:pr is:open commenter:@me -author:@me updated:>=since   reviews posted as plain comments
│     │  reads comments posted after your latest review (a push alone triggers nothing).
│     │  "Your latest review" is your newest GitHub review or conversation comment on the PR; its commit
│     │  comes from the review, or a comment's "Reviewed at: `sha`" line, else the PR's head at that time
│     ├─ not written by the PR's author? ───────────────────────────────── ignore
│     ├─ an inline reply in a thread you're not part of? ───────────────── ignore
│     ├─ already handled? ──────────────────────────────────────────────── ignore
│     └─ author's new conversation comment, or reply in your thread ────── rerev-N
│
├─③ search  is:pr is:open author:@me updated:>=since        your own PRs
│     │  reads the PR comments, inline code comments and reviews posted since the last poll
│     ├─ written by you, a bot, or someone in IGNORE_AUTHORS? ──────────── ignore
│     ├─ an approval with no text? ─────────────────────────────────────── ignore
│     ├─ already handled? ──────────────────────────────────────────────── ignore
│     └─ anything else new ─────────────────────────────────────────────── fix-N
│
└─④ search  is:pr is:open -author:@me mentions:@me updated:>=since
          + is:pr is:open -author:@me involves:@me updated:>=since     backstop for missed mentions
      │  reads the same new comments and reviews, plus the description of a PR opened since then
      ├─ no @mention of you (GH_USER), or only inside a "> quote"? ─────── ignore
      ├─ written by you, a bot, or someone in IGNORE_AUTHORS? ──────────── ignore
      ├─ already handled? ──────────────────────────────────────────────── ignore
      └─ new @mention ──────────────────────────────────────────────────── re-N

                 │  one job per PR per poll; if several match: rev > rerev > fix > re
                 │  everything matched is recorded as handled in state.json, so it never fires twice
                 ▼
     ┌──────────────────────── queue ───────────────────────┐
     │  a job for the same PR is already waiting? → merge   │
     └──────────────────────────┬───────────────────────────┘
                                ▼  each poll, for each waiting job:
     repo has no clone in REPO_DIRS ────────────────────────────────────── drop
     a tab for this PR is already open ─────────────────────────────────── wait (one notification)
     MAX_JOBS tabs already open ────────────────────────────────────────── wait
     check again against the PR as it is now:
        merged or closed (re-N jobs are kept anyway) ───────────────────── drop
        rev / re-requested rerev: you've reviewed since the request ────── drop
        author-reply rerev: you've reviewed or commented since ─────────── drop
        a review, but you'd reviewed this PR before ────────────────────── becomes rerev-N
                                ▼
              open a tab: rev-N / rerev-N / fix-N / re-N
```

## Start / stop

```bash
tos chief start                  # in a tab of your session: the poller joins it, in a tab of its own
tos chief start --dry-run        # the same, but the poller only logs what it would open
tos chief stop                   # stop the poller (open tabs keep running)
```

Typed in a plain terminal, `tos chief start` uses chief's own session instead, in the background:
```bash
tos attach chief             # look in; switch tabs: Ctrl-t then arrows; detach: Ctrl-o d
tos kill-session chief       # stop everything
```

**Where it runs:** with `SESSION=auto` (the default), `tos chief start` joins the session you type it in. The poller's tab, named `tos-chief`, and the job tabs open beside your own, and each job tab opens without taking focus from yours: `poller started in tos session 'main' (you're in it)`.

Typed outside any tos session, it uses chief's own session, `chief`: the one already running, or a new one in the background (`poller started in tos session 'chief' (outside any session, so chief's own)`).

- **It remembers where,** in the file `started`, so `tos chief ls` and the rest look there wherever you type them. Run `tos chief start` somewhere else while the poller runs, and it tells you where the poller is and how to move it, instead of starting a second one. To move it, `tos chief stop` first; job tabs still open in the old place keep running there, but chief no longer sees them.
- **Ending your session ends chief too:** `Ctrl+q` in tos ends the session, the poller and its job tabs. Detaching doesn't. Attaching to an ended session again, also after a reboot, brings them back, and the poller starts by itself. A poller you had stopped with `tos chief stop` stays stopped. Until you attach, nothing polls. Only one poller runs at a time: a second one stops at once.
- **A restarted session brings the poller back as `tos chief poll`.** After `tos restart`, and when you attach to an ended session, tos opens a shell in the tab `tos-chief`, types that command and runs it, with or without `-f` ([plan](plans/2026-12-30-restored-poller-starts.md); up to tos 0.4.28 it waited for Enter without `-f`). If the poller can't start, the shell stays and shows why; `tos chief start` then opens a new `tos-chief` tab and leaves that one open without the name. The poller that starts reads `chief.env` and works like one that `tos chief start` started, and `tos chief stop` and `tos chief start` find it. The poller's process is `python3 ~/.local/share/termos/chief/chief.py poll`, which is what `ps` shows. Up to tos 0.4.24 the second restart typed that line back, and the poller it started read no settings and did nothing, without saying so ([finding](findings/2026-12-29-restored-poller-loses-settings.md), [plan](plans/2026-12-29-restored-poller-settings.md)). The tabs chief opened come back the same way. An issue's tab runs `tos chief run-issue FILE --resume ID` by itself, with or without `-f`, which goes back to the conversation it had without sending the first message again; Claude then waits for you, so tell it to go on if the restart interrupted it ([plan](plans/2026-12-29-restart-resumes-claude.md)). A pull request's tab gets `tos chief run …`, which starts it afresh.
- **The tab was named `poller` until tos 0.4.22.** A poller that an older tos started keeps running in its `poller` tab after `tos update`. `tos chief stop` still finds it there, and `tos chief start` gives that tab the name `tos-chief` without stopping the poller.
- **chief never starts, deletes or renames a session of yours.** If the session it joined isn't running any more, commands that need it say so. Its own `chief` session it starts when needed, as before.
- `SESSION=<name>` pins the session. `SESSION=chief` gives the old behaviour: always chief's own session, in the background.
- **chief opened its tabs in zellij too until tos 0.4.22,** chosen by the setting `MUX`. It no longer does: from zellij 0.45 on, zellij can't open a tab in a session nobody is attached to, and says the command succeeded ([finding](findings/2026-12-27-zellij-new-tab-needs-a-client.md), [plan](plans/2026-12-27-chief-without-zellij.md)). A settings file that still says `MUX=auto` or `MUX=tos` works as before, and you can delete the line. With `MUX=zellij`, every command stops and asks you to remove the line. `tos chief start` typed in a zellij pane counts as typed outside any session. If your poller was running in zellij, close its tab there, then `tos chief start`.

## By hand

```bash
tos chief new-job review 487
tos chief new-job rereview 487
tos chief new-job fix 490
tos chief new-job reply 'https://github.com/acme/widgets/pull/452#issuecomment-1234567890'
tos chief check            # what's installed and set up, and a test notification
tos chief ls               # open chief tabs and anything queued
tos chief threads 487         # a PR's reviews, code threads (open/resolved) and conversation
tos chief cleanup --dry-run   # which worktrees have a merged PR and could go
tos chief cleanup             # remove those worktrees and their local branches
```

## In a tab

Talk to Claude as usual. When you're happy with the draft, say "post it" or "push it".

chief adds no permission rules of its own beyond allowing read-only commands (`gh pr view`, `gh pr diff`, `tos chief threads`, `chief done`, …). Everything else, posting and pushing included, is decided by the permission mode (`PERMISSION_MODE`) and your own Claude settings. What holds a post back is the first message's "Wait for me before posting anything to GitHub", so ask to see the exact text first if you want to check it.

**Closing the tab.** The tab closes only when you say **"close the tab"**:
- "post and close the tab" posts first, then closes.
- "post it up" posts and leaves the tab open.
- "ignore it and close the tab" closes without posting.

The tab shows `✓ rev-N` and closes after 15 seconds (`CLOSE_GRACE_SECS`). Typing anything in that time keeps it open. `/exit` also closes it, and `claude --resume` in your clone brings back a closed conversation.

**New activity while a tab is open.** If something new happens on that PR, such as a push or a comment, it waits. You get one notification, and a fresh tab opens once the current one closes. Before it opens, it's checked again: if you've already reviewed the latest commit, or the PR has been merged, it's dropped. `tos chief ls` shows what's waiting and why.

**`rev`, `rerev` and `re` tabs work in your actual working copy.** Nothing stops Claude from editing files or switching branches there beyond the permission mode. Your repo's `/review` reads PRs with `git fetch` and `git show`, so it doesn't need to.

**How `fix` tabs pick their folder.** Before Claude starts, chief looks up the PR's source branch (never `main`/`master`, and not a fork):

| Branch situation | What chief does |
|---|---|
| already has a worktree, including your main clone if it's on that branch | Claude starts there |
| exists locally, no worktree | `git worktree add .claude/worktrees/<branch>` |
| only on GitHub | fetches it and adds a worktree that tracks `origin/<branch>`, so a plain `git push` works |

If the worktree is clean and behind GitHub, it's fast-forwarded. If it has uncommitted changes, unpushed commits or has diverged, chief leaves it alone and tells Claude in the first message.

In fix tabs Claude edits, runs checks and commits without asking. The message tells it to wait for you before pushing or posting.

## Cleanup after merge

Each poll, chief checks the worktrees fix tabs have used. Once the PR is **merged**, it removes the worktree and the local branch, but only if:
- the branch has no commits after what was merged
- there are no uncommitted changes or untracked files
- no chief tab is open for it, and nothing (a shell, a Claude session) is running inside it
- it isn't your main clone

If a check fails, it keeps everything and notifies you once with the reason.

Your repo squash-merges, so chief checks that a PR merged on GitHub; git alone can't tell. It never deletes the branch on GitHub, and does nothing for a PR that was closed without merging.

`tos chief cleanup` applies the same checks to **every** worktree in your clone, including ones you made yourself. Run it with `--dry-run` first.

## The issue queue

chief can also work through your own list of tasks: at the same time for different folders, one at a time for
the same folder. It is off until you set `ISSUES_DIR` in
`chief.env` to a folder, such as `~/tos-issues`.

An issue is one Markdown file, and the folder it is in is its state:

```
~/tos-issues/
  CLAUDE.md   how to write an issue, for the Claude you start in this folder
  todo/       waiting; the first file by name for a folder is next, after the issues it depends on
  doing/      being solved, each in a tab of its own; at most one file for each folder
  done/       its tab was closed
```

The poller makes these folders the first time it starts with `ISSUES_DIR` set. Each time it starts, it also
writes the `CLAUDE.md` that comes with your `tos`, so after `tos update` the guide matches the new poller. A
`CLAUDE.md` with other text is replaced, including one you changed by hand, and the poller's log says so; put
your own notes in another file. An issue
names the folder Claude should work in, between two `---` lines at the top:

```markdown
---
repo: ~/src/widgets
---
# The export button does nothing

Clicking Export on the reports page does nothing. It should download the table as a CSV file.
```

**Following one issue.** You open a tab in `~/tos-issues`, start `tos claude` there, and say "in widgets, the
export button does nothing". That Claude reads the folder's `CLAUDE.md` and writes
`todo/2026-12-27-1530-widgets-export-button.md`. From there:

```
 ┌──────────────────────┐ 1. writes todo/…-widgets-export-button.md  ┌───────────────────────────┐
 │ your tab: tos claude │ ─────────────────────────────────────────▶ │ ~/tos-issues              │
 │ in ~/tos-issues      │                                            │  todo/   doing/   done/   │
 └──────────────────────┘                                            └───────────────────────────┘
                                                                       ▲ 2. every 5 s: lists todo/ and doing/;
                                                                       │    moves the file to doing/
                                                                       │ 5. the tab is gone: moves it to done/
 ┌─────────────────────────────┐ 3. new-tab -n iss-widgets-export-button  ┌──────────────────────┐
 │ tab iss-widgets-export-…:   │ ◀─────────────────────────────────────── │ tab tos-chief:       │
 │ tos claude, in ~/src/widgets│                                          │ tos chief poll       │
 └─────────────────────────────┘ ───────────────────────────────────────▶ └──────────────────────┘
                                  4. list-tabs no longer has the tab
```

1. Your Claude writes the file in `todo/`.
2. Within 5 seconds (`ISSUE_POLL_SECS`) the poller sees it. Nothing is in `doing/`, so it moves the file there.
3. It opens the tab `iss-widgets-export-button` in `~/src/widgets`, without taking focus from your tab, and
   starts `tos claude` there with: *Solve the issue in
   ~/tos-issues/doing/2026-12-27-1530-widgets-export-button.md. When you have finished, add a "## Result" section
   to that file saying what you changed. Wait for me before pushing or posting anything.* That Claude works in
   widgets, with widgets' own `CLAUDE.md`, and may also read and write `~/tos-issues`
   (`claude --add-dir ~/tos-issues`).
4. When Claude has finished its first pass, the tab becomes `* iss-widgets-export-button` and you get a
   notification. You look, ask for more, and when you're satisfied you close the tab: say "close the tab", or
   close it yourself.
5. The poller sees that the tab is gone, moves the file to `done/`, and starts the next file in `todo/` for that folder.

**The tab you write issues in clears itself.** Once the Claude in `~/tos-issues` has written an issue and finished
its reply, tos waits 60 seconds (`ISSUE_CLEAR_SECS`), so that you can read it or ask for a change. Then it types
`/clear` in that tab, or closes the tab if another such tab in the session is fresh already: started or cleared,
with no message sent since, and nothing typed in it. For example, tabs A and B are both writing issues:

```
 ┌───────────────────────┐ 1. hook: issue written, reply finished  ┌───────────────────────────────────┐
 │ tab A: tos claude     │ ──────────────────────────────────────▶ │ tos chief clear-later, one for    │
 │ in ~/tos-issues       │ ◀────────────────────────────────────── │ each tab, waits 60 s              │
 └───────────────────────┘ 2. no other tab is fresh: types /clear  │                                   │
 ┌───────────────────────┐ 3. hook: issue written, reply finished  │                                   │
 │ tab B: tos claude     │ ──────────────────────────────────────▶ │                                   │
 │ in ~/tos-issues       │ ◀────────────────────────────────────── │                                   │
 └───────────────────────┘ 4. tab A is fresh: closes tab B         └───────────────────────────────────┘
```

- **Typing anything in the tab cancels it,** sent or not. A draft stays in the input box, unsent.
- **A reply that wrote no issue changes nothing,** such as an answer to a question. That includes a question you
  ask within the 60 seconds: the tab then keeps its conversation, until you have it write or change an issue.
- **A tab you've split is cleared, never closed,** so your other panes stay. The docs pane doesn't count.
- It works in a Claude started with `tos claude` in the folder itself. After changing `ISSUES_DIR`, or updating from
  tos 0.4.30 or older, start those Claudes again.
- `chief.log` says which tab was cleared or closed.

**One issue needs another.** An issue names the issues that must be solved before it on a `depends:` line under
`repo:`, as whole file names, separated by commas when there are several:

```markdown
---
repo: ~/src/widgets
depends: 2026-12-27-1501-widgets-add-export-endpoint.md
---
# Add the export button
```

The poller, a plain script, reads that line; no Claude decides the order. Say `todo/` holds
`2026-12-27-1500-widgets-add-export-button.md`, with the lines above, and
`2026-12-27-1501-widgets-add-export-endpoint.md`:

```
 ┌──────────────────────┐ 1. reads the first file, …-button.md:      ┌───────────────────────────┐
 │ tab tos-chief:       │    depends: …-endpoint.md                  │ ~/tos-issues              │
 │ tos chief poll       │ ─────────────────────────────────────────▶ │  todo/   doing/   done/   │
 └──────────────────────┘ 2. moves …-endpoint.md to doing/           └───────────────────────────┘
        │   ▲             5. moves …-endpoint.md to done/
        │   │             6. reads …-button.md again: …-endpoint.md is in done/
        │   │                with "## Result", so moves …-button.md to doing/
        │   │ 4. list-tabs no longer has the tab
        ▼   │
 ┌──────────────────────────────────┐
 │ tab iss-widgets-add-export-endpo │  3. Claude solves the endpoint issue and adds
 │ tos claude, in ~/src/widgets     │     "## Result" to …-endpoint.md; you close the tab
 └──────────────────────────────────┘
```

1. By name the button issue is first. The poller reads its `depends:` line and finds the endpoint issue in
   `todo/`.
2. So the endpoint issue starts first: its file goes to `doing/` and its tab opens. The poller's log says
   `opened tab iss-widgets-add-export-endpo: … (first, because 2026-12-27-1500-widgets-add-export-button.md
   depends on it)`.
3. Claude solves it and adds `## Result` to its file. You close the tab.
4. The poller sees that the tab is gone.
5. It moves the endpoint issue's file to `done/`.
6. It reads the button issue again. Its dependency is now fulfilled, so the button issue starts.

- **Fulfilled means: in `done/`, with a `## Result` section.** A file in `done/` only says that its tab closed.
  If the tab closed before Claude wrote `## Result`, the issues that depend on it wait: add the section
  yourself, or move the file back to `todo/` to have it solved again.
- **A dependency is pulled forward.** With `a` (which depends on `c`), `b` and `c` in `todo/`, the order is
  `c`, `a`, `b`. Chains work the same way: if `c` depends on `d`, `d` goes first.
- **An issue whose dependency can't be met waits in `todo/`,** and the poller goes on to the next one. It tells
  you why once, in its log and as a notification, and again only when the reason or the file changes. The
  reasons: the named file is in neither `todo/` nor `done/`; the named issue can't start itself (no `repo:`,
  for example); or issues depend on each other in a circle.
- **The name is the file's whole name;** `.md` may be left out. Renaming an issue's file breaks the `depends:`
  lines that name it.
- `tos chief ls` shows `(after <file>)` beside an issue that waits for another, and `(skipped: <reason>)` beside
  one that can't start.

**One at a time in each folder.** Issues for different folders are solved at the same time, each in a tab of
its own. Two issues for the same folder never are: the second stays in `todo/` until the first one's tab closes.
Say `todo/` holds these three files:

```
2026-12-27-1600-termos-fix-the-help-text.md      repo: ~/termos
2026-12-27-1601-claude-plugins-add-a-logo.md     repo: ~/claude-plugins
2026-12-27-1602-termos-rename-a-command.md       repo: ~/termos
```

```
 ┌──────────────────┐ 1. opens, in one look   ┌───────────────────────────────────────────────┐
 │ tab tos-chief:   │ ──────────────────────▶ │ tab iss-termos-fix-the-help-text (~/termos)   │
 │ tos chief poll   │ 2. sees it is closed    │                                               │
 │                  │ ◀────────────────────── └───────────────────────────────────────────────┘
 │                  │ 1. opens, in one look   ┌───────────────────────────────────────────────┐
 │                  │ ──────────────────────▶ │ tab iss-claude-plugins-add-a-logo             │
 │                  │                         │ (~/claude-plugins)                            │
 │                  │                         └───────────────────────────────────────────────┘
 │                  │ 3. opens                ┌───────────────────────────────────────────────┐
 │                  │ ──────────────────────▶ │ tab iss-termos-rename-a-command (~/termos)    │
 └──────────────────┘                         └───────────────────────────────────────────────┘
```

1. The poller opens a tab for the help-text issue (`~/termos`) and one for the logo issue (`~/claude-plugins`).
   The rename issue stays in `todo/`: an issue for `~/termos` is being solved. `tos chief ls` shows it with
   `(after 2026-12-27-1600-termos-fix-the-help-text.md)`.
2. You close the help-text issue's tab. Its file goes to `done/`.
3. The rename issue starts, whether or not the logo issue's tab is still open.

- **The same folder** is the same `repo:` line once `~`, `..` and symbolic links are resolved: `~/termos` and
  `/home/you/termos` are one folder. Two different folders count as two, even inside one git repository, so
  two worktrees of a repository can have an issue each.
- **There is no limit** on how many folders have an issue being solved at once.
- **An issue that waits for its `depends:` issue keeps its folder's place:** a later issue for the same folder
  doesn't go in front of it.
- **Two issues with the same tab name** (`iss-` and the first 24 characters of the file's name after its date)
  are never open together either, whatever their folders: the tab's name is how the poller knows an issue is
  still being solved.
- Issue tabs don't count toward `MAX_JOBS`: PR tabs open beside them as before.

**The order** within a folder is by file name, and names start with the date and time, so the oldest goes
first, after the issues it depends on. To put one first, rename it so that it sorts first, for example with `0-` in front.

| The poller sees | It does |
|---|---|
| a file in `todo/`, and no file in `doing/` for its folder | moves it to `doing/` and opens its tab, if it is the first in `todo/` for that folder |
| … but a file for its folder is in `doing/` | leaves it in `todo/` until that file's tab closes |
| … but that file changed less than 3 seconds ago | waits: it may still be being written |
| … but it has no `repo:` line, or that folder doesn't exist | leaves it in `todo/`, tells you once, and takes the next file |
| … but its `depends:` line names a file in `todo/` | starts that file instead, if it can start |
| … but its `depends:` line names a file in `doing/` | leaves it in `todo/` until that file is in `done/` |
| … but its `depends:` line names a file that can't be solved (see above) | leaves it in `todo/`, tells you once, and takes the next file |
| a file in `doing/`, and its tab open | nothing |
| a file in `doing/`, and its tab gone | moves it to `done/` |
| a file in `doing/`, and no tab since the poller started | moves it back to `todo/`, so it starts again in a fresh Claude |
| a file in `doing/`, and the session can't list its tabs | nothing: a failed call never counts as a closed tab |

- **Closing the tab is what says "done",** however it closes: "close the tab", `Ctrl+t x`, or Claude exiting.
  If the issue isn't solved, move its file from `done/` back to `todo/` and add what is missing.
- **The session ending isn't "done".** `Ctrl+q`, or the machine restarting, leaves the file in `doing/`. Attaching
  again, or `tos restart`, brings the issue's tab back in the conversation it had. If the tab
  doesn't come back, because the saved session was forgotten, the next poller moves the file back to `todo/` and
  starts it again. That new Claude has the file, with any `## Result` the last one wrote, and the repository as
  the last one left it, but not the conversation.
- **To cancel a waiting issue,** delete its file from `todo/`. To stop one that is being solved, close its tab, then
  move the file out of `done/` if you don't want it there.
- **GitHub isn't involved.** The queue keeps moving while GitHub can't be reached, and works with `REPO_DIRS`
  empty: `repo:` is any folder, a git repository or not.
- **The docs pane works in an issue's tab,** as in any `tos claude`: a Markdown file that Claude writes in the
  folder it works in opens beside it. The issue's own file is outside that folder, so it doesn't.
- `tos chief ls` lists the issues being solved and the ones waiting, with `(after <file>)` beside one that waits
  for another. `tos chief check` shows the folder and its
  counts.

The first message is `MESSAGE_ISSUE` (see below); `{file}` is the issue's file and `{title}` its heading.

## Changing the first messages

Each kind of tab starts Claude with one message. Yours can replace any of them in `chief.env`, one line each:

```bash
MESSAGE_REVIEW=Review PR #{n} with /review, and wait for me before posting anything to GitHub.
```

For PR 487 that tab starts with "Review PR #487 with /review, and wait for me before posting anything to GitHub.", followed by the sentence chief always adds: *When I say "close the tab", run tos chief done …*. That sentence can't be replaced, because closing the tab depends on it.

| Setting | Kind of tab | Placeholders that mean something there |
|---|---|---|
| `MESSAGE_REVIEW` | `rev-N` | `{n}`, `{chief}` |
| `MESSAGE_REREVIEW` | `rerev-N` | `{n}`, `{intro}` (why the tab opened), `{sha}` (the commit your last review was on), `{chief}` |
| `MESSAGE_FIX` | `fix-N` | `{n}`, `{note}` (the worktree's state, often empty), `{chief}` |
| `MESSAGE_REPLY` | `re-N` | `{n}`, `{url}` (the comment you were mentioned in), `{chief}` |
| `MESSAGE_ISSUE` | `iss-NAME` | `{file}` (the issue's file, with its folders), `{title}` (its first heading), `{chief}` |

`{chief}` is this command, `tos chief`, for `{chief} threads {n}`. Write `{{` and `}}` for braces. The defaults are in `chief.env`, as comments. A message chief can't fill in is shown in its tab instead of starting Claude.

`tos update` never touches `chief.env`, so your messages stay as you wrote them.

## Settings (`~/.config/termos/chief.env`)

| Setting | Default | Meaning |
|---|---|---|
| `SESSION` | `auto` | `auto`, or a tos session's name: where the tabs open (see "Where it runs" above; `ZELLIJ_SESSION` is still read, its old name) |
| `GH_USER` | (asked from GitHub) | your login, whose requests, PRs and @mentions count |
| `REPO_DIRS` | (empty), e.g. `acme/widgets=~/src/widgets` | your clone for each repo; repos not listed are skipped |
| `PERMISSION_MODE` | `auto` | `auto` or `manual`; the bypass modes are refused |
| `MAX_JOBS` | `3` | most tabs open at once; the rest wait |
| `CLOSE_GRACE_SECS` | `15` | delay after "close the tab"; typing cancels it |
| `POLL_SECS` / `LAG_SECS` | `60` / `300` | poll interval, and how far back each poll re-checks |
| `IGNORE_AUTHORS` | `Copilot` | logins to ignore; bot accounts are always ignored |
| `CLAUDE_EFFORT` | `medium` | effort for chief tabs only (`claude --effort`); Claude elsewhere keeps your default |
| `CLAUDE_MODEL`, `NTFY_TOPIC` | (empty) | optional model; optional phone notifications via ntfy.sh |
| `ISSUES_DIR` | (empty: off) | the issue queue's folder, such as `~/tos-issues` (see "The issue queue") |
| `ISSUE_POLL_SECS` | `5` | seconds between looks at the issue queue |
| `ISSUE_CLEAR_SECS` | `60` | how long a tab in which Claude wrote an issue waits before it clears itself or closes; typing cancels it |
| `MESSAGE_REVIEW`, `MESSAGE_REREVIEW`, `MESSAGE_FIX`, `MESSAGE_REPLY`, `MESSAGE_ISSUE` | (chief's own) | see "Changing the first messages" |

## Notes

- **GitHub access:** chief reads GitHub with your `gh` login, via search (fine-grained tokens can't use the notifications API). The token needs Contents: Read and Pull requests: Read and write.
- **First run:** pending review requests open at once. Comments and mentions count from when the poller first starts. `state.json` remembers what has been handled.
- **One tab per PR:** if a tab for that PR is already open, new activity waits until it closes.
- **Desktop notifications:** `notify-send` on Linux, `osascript` on macOS. macOS may ask once whether to allow them.
- **Before cleanup removes a worktree,** it checks that nothing is running inside it: through `/proc` on Linux, `lsof` on macOS. If it can't tell, it keeps the worktree and says why.
- **Tests:** `python3 -m unittest discover -s crates/tos/chief/tests -v`, from the repository. They use a copy of the script and throwaway sessions, so your settings, state and sessions are never touched, also when you run them in a tab that chief opened: they remove the variables such a tab has (`TOS_CHIEF_CONFIG`, `TOS_CHIEF_STATE`, `TOS_CHIEF_TOS`, `TOS_CHIEF_TAB`). The rounds in a real tos session are skipped when tos isn't installed.
- **Files,** in `~/.local/state/termos/chief/`:
  - `chief.log`: the log
  - `state.json`: what's been handled, and the PR jobs waiting for a tab (the issue queue's state is its folders)
  - `worktrees.json`: worktrees fix tabs used
  - `started`: where `tos chief start` put the poller (the word `tos`, then the session), for `auto`
  - `poller.lock`: held while the poller runs, so a second one stops at once
  - `cache/claude-settings.json`: the generated tab settings (hooks and read-only allows)
  - `cache/claude-settings-issue.json`: the same for an issue's tab, plus the docs pane's hook, because Claude
    Code uses only the last settings file it is given, and this one comes after `tos claude`'s own
  - `cache/issue-writers.json`: which tabs in the issue queue's folder are fresh, and which issues each has written
- **The script,** in `~/.local/share/termos/chief/`. `tos chief` writes these files, and writes one again when the
  `tos` you run holds a different one:
  - `chief.py`: the script. Start it as `tos chief …`, which tells it where your settings and its state are.
    Started by its file name, it starts again as `tos chief …` by itself, and never looks for settings in this
    folder.
  - `tos-path`: the path of the `tos` that wrote these files, which is how the script finds `tos` then
  - `config.example.env`: what `tos chief init` copies to `chief.env`
  - `issues-CLAUDE.md`: what the poller copies to the issue queue's folder
