# Finding: what an issue queue for Claude tabs has to work with (2026-12-27)

## Question

The user wants a queue of issues for the repositories in their home folder, solved one at a time by Claude
tabs in `tos`. Five decisions in the [issue queue plan](../plans/2026-12-27-issue-queue.md) depend on facts:

1. **GitHub issues or local Markdown files?** Depends on which folders are on GitHub, who can see them, and
   which account reaches them.
2. **Where does the issue folder live, and must it be a git repository?** Depends on what the docs pane lists
   in a folder that isn't one.
3. **Build it in prbot or as something new?** (prbot is the user's Python script that searches GitHub every 60
   seconds and opens a Claude tab for each pull request that needs them.) Depends on which parts of prbot can
   be reused and which are tied to pull requests.
4. **Can an issue's tab run `tos claude` with prbot's settings file?** Depends on what Claude Code does with
   two `--settings` flags, because `tos claude` already passes one.
5. **Can Claude read the issue file when it starts in another folder?** Depends on a flag that adds a folder.

## Method

Machine: Ubuntu, Linux 6.8.0-155. `tos 0.4.21 (extension API 2)`, Claude Code `2.1.358`, prbot at commit
`824287e`.

```sh
# 1. the folders
cd ~ && for d in */; do [ -d "$d/.git" ] && echo "$d | $(git -C "$d" remote get-url origin 2>/dev/null)"; done
ls ~/.claude/projects                       # the folders Claude Code has been started in
gh auth status                              # which account is active
GH_TOKEN=$(gh auth token --user <personal account>) gh api repos/<owner>/<repo> \
  --jq '"\(.visibility) issues=\(.has_issues)"'       # once per personal repository
gh api repos/<owner>/<a private personal repository>  # with the active account, no token given

# 2. the docs pane: read crates/tos/src/docsview.rs (root_of, markdown_files, walk)

# 3. prbot: read ~/prbot/prbot.py (1493 lines) and ~/prbot/tests/test_prbot.py (675 lines)
grep -n -E "^def |^[A-Z_]+ = " ~/prbot/prbot.py

# 4. two --settings flags: each file has one SessionStart hook that makes its own marker file
S=<scratch folder>
printf '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"touch %s/a.fired"}]}]}}\n' "$S" > $S/a.json
printf '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"touch %s/b.fired"}]}]}}\n' "$S" > $S/b.json
cd $S/work
claude --settings ../a.json --settings ../b.json --model haiku -p "Reply with the single word ok"; ls $S
rm $S/*.fired
claude --settings ../b.json --settings ../a.json --model haiku -p "Reply with the single word ok"; ls $S
# (run with the variables in prbot's LEAKY_ENV removed, because the shell was inside a Claude session)

# 5. the flag
claude --help | grep -i add-dir
```

## Results

### 1. The folders

The names are left out: this repository is public, and most of those folders are private or belong to an
employer.

| Kind of folder | Count |
|---|---|
| Git repositories directly in the home folder | 16 |
| … on GitHub under the user's personal account | 11: 6 public, 5 private; all 11 have issues enabled |
| … on GitHub under an employer's organization | 3 |
| … with no remote at all | 2 |
| Folders Claude Code has been started in that are not git repositories (and still exist) | 5 |

- Two accounts are logged in to `gh`. The active one is not the personal one.
- With the active account, `gh api repos/<a private personal repository>` answered
  `{"message":"Not Found", … "status":"404"}`. With the personal account's token it answered `private`.

### 2. The docs pane in a folder that isn't a git repository

`crates/tos/src/docsview.rs`:

```
/// The folder the docs pane lists: the top of the git repository that `dir` is in, else `dir`.
pub fn root_of(dir: &Path) -> PathBuf {

/// The Markdown files under `root`. In a git repository, its tracked files and the new ones that `.gitignore`
/// doesn't ignore; elsewhere, a walk of the folder that stops early (`WALK_*`).
pub fn markdown_files(root: &Path) -> Vec<PathBuf> {

const WALK_DEPTH: usize = 3;
const WALK_DIRS: usize = 1000;
const WALK_FILES: usize = 1000;
```

### 3. prbot

| Part of `~/prbot/prbot.py` | Line | Tied to pull requests? |
|---|---|---|
| `spawn`: opens a tab with `new-tab -n NAME -c FOLDER -- bin/run-claude …`, then goes back to the tab you were in | 617 | The arguments are (kind, `OWNER/REPO`, number) |
| `cmd_run`: starts `claude --settings FILE --permission-mode MODE … -n NAME MESSAGE`, then closes the tab when Claude exits | 1319 | Checks the kind, `OWNER/REPO` and a number first; the part from line 1344 on is general |
| `settings_file`: prbot's three hooks (`Stop`, `Notification`, `UserPromptSubmit`) and the commands allowed up front | 748 | No |
| `cmd_done`, `cmd_close_later`: `✓ NAME`, then close after `CLOSE_GRACE_SECS` (15) unless you type | 1375, 1392 | Only the check `TAB_RE.match(name)` |
| `cmd_hook`: `* NAME` and a notification the first time Claude finishes | 1426 | Only the check `TAB_RE.match(name)` |
| `TAB_RE = ^(?:[*✓] )?(rev\|rerev\|fix\|re)-(\d+)$` | 589 | Yes: a kind and a number |
| `launch_pending`: the queue, `MAX_JOBS`, one tab per pull request number | 689 | Yes: `open_prs` is a set of numbers; `revalidate` asks GitHub |
| `cmd_poll`: one `try` around GitHub's searches and the queue, then `time.sleep(POLL_SECS)` (60) | 990 | A failed GitHub call skips the rest of that round |
| `first_message`, `message_template`: `MESSAGE_<KIND>` from `config.env`, else `MESSAGES[kind]`, then the "close the tab" sentence | 1298, 1303 | No |

- `cmd_run` has this comment on its last arguments: `-n last: options that take lists would swallow the message`.
- `cmd_run` starts `claude`, not `tos claude`.
- Tests: `python3 -m unittest discover -s tests -v`. They copy prbot to a temporary folder and use throwaway
  `tos` and zellij sessions, with a stub in place of Claude.

### 4. Two `--settings` flags

```
$ claude --settings ../a.json --settings ../b.json --model haiku -p "Reply with the single word ok"
ok
$ ls $S
a.json  b.fired  b.json  work

$ claude --settings ../b.json --settings ../a.json --model haiku -p "Reply with the single word ok"
ok
$ ls $S | grep fired
a.fired
```

`tos claude` puts its own flags first and the caller's after them (`crates/tos/src/agents.rs`, `plan`):

```
first.extend(["--settings".into(), path(&settings)]);
if let Some(p) = prompt {
    first.extend(["--append-system-prompt".into(), p.to_owned()]);
```

Its settings file holds one hook: `PostToolUse`, matcher `Write|Edit|MultiEdit|Bash`, command
`<tos> hook --agent claude`, timeout 10.

### 5. The flag

```
  --add-dir <directories...>            More directories Claude can access
```

## Conclusions

1. **GitHub issues can't cover every folder.** 7 of the 21 folders have no GitHub repository. On the 6 public
   repositories a queued task would be public, and the 3 employer repositories would show it to colleagues.
   Every call for a personal repository would also have to name the personal account. Local files have none of
   these limits.
2. **The issue folder can be a plain folder.** The docs pane lists its Markdown files by walking it, 3 folders
   deep and up to 1000 files, which is enough for `todo/`, `doing/` and `done/`. `git init` isn't needed.
3. **prbot has most of the machinery,** and the parts tied to pull requests are few: the tab-name pattern, the
   start of `cmd_run`, and the queue in `launch_pending`. An issue needs its own path beside those, not a
   change to them. The issue check must not sit inside the GitHub `try`, or it stops when GitHub can't be
   reached.
4. **Claude Code uses only the last `--settings` flag.** So `tos claude --settings <prbot's file>` would
   silently lose the docs pane's hook, while keeping `tos`'s added instructions. prbot's settings file has to
   carry that hook itself.
5. **`--add-dir` exists,** and it takes a list, so it must not be the last option before the first message.

**Still unknown:** whether Claude asks for permission to read a file outside its folder in the `auto`
permission mode when `--add-dir` isn't given. The plan passes `--add-dir`, so it doesn't depend on this.
