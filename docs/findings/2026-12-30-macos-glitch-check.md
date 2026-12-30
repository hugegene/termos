# What could misbehave in tos on a Mac

**Date:** 2026-12-30 · **Issue:** `~/tos-issues`, `2026-12-30-0858-termos-check-mac-version-for-glitches.md` ·
**Earlier work:** [macOS support plan](../plans/2026-11-09-macos-support.md),
[macOS port survey](2026-11-09-macos-port-survey.md)

## Question

`tos` is developed and tried on Linux. Which of the features in `README.md`, `docs/cli.md` and `docs/chief.md`
could misbehave on macOS on Apple Silicon? The decision that depends on it: which fixes to plan. Nothing was fixed
here; the issue asks for a check only.

## Method

No Mac was at hand. Each conclusion says which of these it rests on:

- **Seen on a Mac by CI:** GitHub's Mac (`macos-26-arm64`) runs `cargo test --workspace`. The logs came from
  `gh api repos/hugegene/termos/actions/jobs/<job>/logs`; the reason for a cancelled job from
  `gh api repos/hugegene/termos/check-runs/<job>/annotations`.
- **Reproduced on Linux:** the same code, given what a Mac would give it. Machine: Linux 6.8.0-155, `tos 0.4.30`
  from commit `b6decd2`, with sockets and state in throwaway folders.
- **Read from the code:** ours, `notify` 8.2.1's `src/fsevent.rs`, and Apple's `apple-oss-distributions/xnu`
  (`bsd/vfs/vfs_syscalls.c`, `bsd/kern/proc_info.c`, `bsd/kern/kern_sysctl.c`, `bsd/man/man2/rename.2`,
  `libsyscall/wrappers/libproc/libproc.c`), fetched with `gh api` on 2026-12-30.
- **Reported on the web:** what macOS or another app does, from the pages under Sources. Mostly users' reports,
  not Apple's documentation.

The probes run on Linux:

```sh
# Open files: a server with the soft limit macOS gives a shell, then new tabs until one fails
ulimit -Sn 256; tos attach -b fd; for i in $(seq 1 90); do tos -s fd action new-tab || break; done
ls /proc/<server pid>/fd | wc -l          # after 1, 2, 5, 10, 20 tabs and at the failure

# Accents: a small program calling finder_core::filter_names on both spellings of résumé.pdf

# Installer: a pretend Mac (a `uname` that says Darwin, arm64), a throwaway HOME that has a ~/.profile
env -i HOME=… SHELL=/bin/bash PATH=<fake uname>:/usr/bin:/bin TOS_DOWNLOAD_URL=file://… sh scripts/install.sh

# lsof without a UTF-8 language setting: a process inside …/café, then
LC_ALL=C python3 -c "import chief; print(chief.processes_inside('…/café', 'lsof'))"

# tos chief's tests on Python 3.9, the version of Apple's python3 (3.9 is an estimate for the user's Mac)
python3.9 -m unittest discover -s crates/tos/chief/tests
```

## Results

### Raw numbers

| What | Result |
|---|---|
| macOS tests at `tos 0.4.28` (`19e3b10`, CI run 52549949430) | all passed: 60 end-to-end, 5 of `tos chief`, 197 + 45 + 55 + 132 others; 3 ignored |
| macOS tests at 0.4.29 and 0.4.30 | none has run: 0.4.29's were cancelled, 0.4.30's were still queued at 09:04 |
| Why the 0.4.29 jobs were cancelled | "The job was not acquired by Runner of type hosted even after multiple attempts" |
| The three real macOS test failures of 28 and 29 December | the same test each time, `docs_pane_sorts_by_folder_then_modified` |
| The released Mac program, 0.4.28 | needs macOS 11 or later, is signed (ad hoc), and uses only libraries that macOS has |
| Files the server holds open | 12 at the start, then 7 more for each pane; tab 35 failed with `Too many open files (os error 24)` |
| `tos chief`'s 74 Python tests on Python 3.9.25 | all passed (on Linux) |

### Glitches, the most noticeable first

"Sure" says how sure it is that a Mac user would meet it.

**1. Copying says "copied" when nothing was copied**
- **Feature:** copying from a pane, the finder, the grid and the docs pane.
- **A Mac user sees:** in Apple's Terminal, `copied 15 characters`, and then Cmd+V pastes something older. In iTerm2
  the same, until its setting "Applications in terminal may access clipboard" is on.
- **Cause:** `tos` only sends OSC 52 (`crates/tos/src/server/mod.rs:649`), which gets no answer, and flashes the
  message regardless (line 658). Apple's Terminal ignores OSC 52. There is no `pbcopy` fallback.
- **Sure:** our side read from the code; the terminals' side reported on the web. High for Apple's Terminal.

**2. Wrong colours in Apple's Terminal before macOS 26**
- **Feature:** pane frames, code previews, pictures as blocks, and programs in panes such as Claude Code.
- **A Mac user sees:** wrong or garish colours on macOS 15 and older. macOS 26's Terminal has 24-bit colour.
- **Cause:** `tos` always draws in 24-bit colour (`crates/tos/src/server/render.rs:23-28`, `:58`) and tells every
  program in a pane that it may too (`COLORTERM=truecolor`, `crates/tos/src/server/pane.rs:118`), without checking
  the terminal outside.
- **Sure:** read from the code; Terminal's limit reported on the web.

**3. About 35 panes, then no more**
- **Feature:** tabs, panes, and tabs that `tos chief` opens.
- **A Mac user sees:** `Too many open files (os error 24)` for a new tab.
- **Cause:** macOS lets a program started from a shell open 256 files unless told otherwise. Each pane takes 7
  (`crates/tos/src/server/pane.rs:127-129`), and `tos` never raises its own limit. Linux's usual limit is 1,024.
- **Sure:** reproduced on Linux with the limit at 256. The count per pane on a Mac may differ a little.

**4. The docs pane's list is up to 20 seconds behind**
- **Feature:** the docs pane, the order of files, and `todo/`, `doing/`, `done/` of the issue queue.
- **A Mac user sees:** the poller moves an issue from `todo/` to `doing/`, and the list shows it in `todo/` for up to
  20 seconds. Files an agent writes through the docs pane's hook are not affected.
- **Cause:** `WATCH_DIRS` is 0 on macOS (`crates/tos/src/docsview.rs:64`), so only the 20-second listing
  (`RELIST_EVERY`, line 54) notices. This is documented in `docs/cli.md`, and deliberate.
- **Sure:** seen on a Mac by CI. It is what failed the three runs, until the test waited 40 seconds.

**5. A preview doesn't refresh in a folder reached through a link**
- **Feature:** the finder's preview.
- **A Mac user sees:** `tos finder /tmp/work`, with `plan.md` previewed. An agent changes `plan.md`, and the preview
  keeps the old text until another file is selected. The same for a linked folder, such as one into iCloud Drive.
- **Cause:** `/tmp` is a link to `/private/tmp`. macOS reports the change as `/private/tmp/work/plan.md`, and
  `crates/tos/src/server/finder/mod.rs:833` looks for exactly `/tmp/work/plan.md`. Linux reports the path as watched.
  `tos finder` doesn't resolve links (`crates/tos/src/main.rs:325`).
- **Sure:** read from the code, ours and `notify`'s. High. A finder opened with `Ctrl+t f` starts in the shell's real
  folder, so it isn't affected until you enter a linked folder.

**6. The filter misses names with accents**
- **Feature:** `/` in the finder and in the docs pane's list.
- **A Mac user sees:** `résumé.pdf` is in the list; typing `rés` finds nothing, while `res` finds it.
- **Cause:** Mac apps often store `é` as `e` plus a separate accent, and the keyboard types one character.
  `crates/finder-core/src/lib.rs:392` compares them as they are.
- **Sure:** reproduced on Linux with such a name. Only for names with accents (Korean and Japanese names too).

**7. `o` says "opening" when no app opens**
- **Feature:** opening a file in its app.
- **A Mac user sees:** `opening film.mkv in its default app`, and nothing happens, though mpv is installed. QuickTime
  can't play `.mkv` or `.webm`. The same for any file type that no app claims.
- **Cause:** `open`'s exit status and message are thrown away (`crates/tos/src/server/launch.rs:51`), and the step
  that falls back to mpv or ffplay is skipped on macOS (line 39), on the belief that `open` always has an app for a
  video (line 34). `README.md` promises the fallback without saying "Linux".
- **Sure:** read from the code; QuickTime's limits reported on the web.

**8. `tos chief` can't reach GitHub with Python from python.org**
- **Feature:** the poller, `tos chief check`, `tos chief threads`.
- **A Mac user sees:** the poller's log says `GitHub can't be reached yet`, then an error each minute, while `gh`
  works. No pull request tab ever opens; the issue queue still works.
- **Cause:** that Python has no certificates until its "Install Certificates.command" is run, and the script uses
  Python's own HTTPS (`crates/tos/chief/chief.py:324`). Line 1366 hides the reason; `tos chief check` shows it as
  `CERTIFICATE_VERIFY_FAILED`. Apple's and Homebrew's Python should not have the problem (an estimate).
- **Sure:** read from the code; the Python installer's behaviour reported on the web.

**9. `tos chief check` says a notification was sent when macOS hid it**
- **Feature:** `tos chief`'s notifications.
- **A Mac user sees:** `ok  notifications: sent one with osascript`, and nothing on the screen.
- **Cause:** macOS counts them as Script Editor's, which needs permission in System Settings > Notifications. `check`
  only looks for the program (`crates/tos/chief/chief.py:1605-1607`), and `notify` ignores its result.
- **Sure:** read from the code; the Script Editor part reported on the web by several users.

**10. macOS asks to install developer tools, again and again**
- **Feature:** the docs pane, `tos chief`.
- **A Mac user sees:** on a Mac without Apple's command line tools or Homebrew's git, a window asking to install them
  when the docs pane opens, possibly again every 20 seconds.
- **Cause:** `/usr/bin/git` and `/usr/bin/python3` are placeholders that open that window. The docs pane runs `git` at
  each listing (`crates/tos/src/docsview.rs:346`, `:365`). For `tos chief`, the message "python3 isn't on your PATH"
  (`crates/tos/src/chief.rs:144`) can't appear, because the placeholder is there.
- **Sure:** read from the code; the window reported on the web. Someone who runs coding agents probably has the tools.

**11. Two issues for one folder are solved at once if the folder's name is typed in two ways**
- **Feature:** the issue queue and the clean-up of worktrees in `tos chief`.
- **A Mac user sees:** one issue says `repo: ~/termos` and another `repo: ~/Termos`. On a Mac both are the same folder,
  and both issues start at the same time in it.
- **Cause:** folders are compared with `os.path.realpath`, which keeps upper and lower case as typed
  (`crates/tos/chief/chief.py:986`, `:991`, `:1172`, `:1272`). By the same comparison, if `REPO_DIRS` has the wrong
  case, the clean-up doesn't notice a shell that is inside a merged worktree, and removes the worktree. It still
  refuses when there are uncommitted changes.
- **Sure:** read from the code. Low likelihood, but the two results are the worst in this list.

**12. The clean-up misses a busy worktree with an accent in its path**
- **Feature:** the clean-up of worktrees in `tos chief`.
- **A Mac user sees:** the worktree is removed though a shell is in it. Only when no UTF-8 language is set, as can be
  the case over SSH.
- **Cause:** `lsof` then prints `caf\xc3\xa9` for `café` (`crates/tos/chief/chief.py:1256`). Linux uses `/proc`.
- **Sure:** reproduced on Linux by asking for `lsof`: `False` with `LC_ALL=C`, `True` with `C.UTF-8`. Rare.

**13. Rename can fail on USB sticks and network drives**
- **Feature:** Rename in the finder's menu.
- **A Mac user sees:** `can't rename 'a.txt': Operation not supported (os error 45)`.
- **Cause:** where a disk can't do "rename, but never replace", Linux answers `EINVAL`, for which there is a fallback
  (`crates/tos/src/server/finder/menu.rs:194`). macOS answers `ENOTSUP`, for which there is none.
- **Sure:** read from the code and Apple's manual page. Which kinds of disk are affected is unknown.

**14. `sudo` and `top` are not recognised**
- **Feature:** pane titles, `list-panes`, restored sessions.
- **A Mac user sees:** a pane running `sudo …` or `top` is titled `shell`, and the command isn't typed back after
  `tos restart`.
- **Cause:** both run as root, and macOS tells a user nothing about root's processes through the calls in
  `crates/tos/src/os/macos.rs:51` and `:61` (`CHECK_SAME_USER` in `proc_info.c`). Linux tells everyone.
- **Sure:** read from the code, ours and Apple's.

**15. The installer can switch off a bash user's `~/.profile`**
- **Feature:** the install script.
- **A Mac user sees:** settings from `~/.profile` are gone in new terminals after installing. Only for bash users who
  have a `~/.profile` and no `~/.bash_profile`; macOS's own default is zsh.
- **Cause:** the script creates `~/.bash_profile` (`scripts/install.sh:67`), and bash reads only the first of the two.
- **Sure:** reproduced on Linux with a pretend Mac: a variable from `~/.profile` was set before, and empty after.

**16. The Alt keys type symbols**
- **Feature:** `Alt+n`, `Alt+arrows`, `Alt+=`, `Alt+-`, `Alt+i`, `Alt+o`.
- **A Mac user sees:** Option+n types an accent instead of opening a pane, until the terminal's "Option as Alt" (or
  "Meta") setting is on. Every one has a `Ctrl` alternative (`Ctrl+p n`, `Ctrl+n +`, …).
- **Cause:** how macOS treats Option. `README.md` lists the keys without saying so: the macOS section that the macOS
  support plan asks for was never written.
- **Sure:** known behaviour, already noted in [the save keys plan](../plans/2026-11-13-editor-save-keys.md).

### Mac releases and CI

- **`tos 0.4.29` was never released, for anyone.** GitHub had no Mac free, so its Mac build was cancelled after
  15 minutes, and the release waits for every build. The newest release is 0.4.28, on Linux too. No Mac code failed.
- **`tos 0.4.30` was still queued for a Mac**, and could end the same way. If it does, "Re-run failed jobs" on the
  Release run publishes it; that is how 0.4.26 seems to have come out, hours after its tag. Don't re-run 0.4.29 once
  0.4.30 is out: GitHub might then offer the older one as the latest.
- **Not yet run on any Mac:** what is new since 0.4.28, namely the poller starting by itself in a restored session, and
  the issue queue's order in the docs pane.
- **The Python tests of `tos chief` never run on a Mac** (`.github/workflows/ci.yml`), so `lsof` and `osascript` are
  untested there.
- **ffmpeg isn't installed on CI's Mac** (`brew install poppler librsvg`), so a real video preview is untested there.

### Features that look fine

**Tested on CI's Mac at 0.4.28:**
- tabs, splits, modes, mouse, scrollback, search, sync, status bar, `config.kdl`, `subscribe`, `watch`, `switch-session`
- tab names that follow `cd`; the shell's `PATH` order; the kitty keyboard keys
- sessions that come back after `tos kill`; `tos restart` from inside; Claude's conversation resumed, with a stand-in
  for Claude
- the finder: moving, hidden files, menu, rename, delete (with a stand-in for `trash`), refresh, Markdown links,
  find, and copying as far as the escape sequence `tos` sends
- previews: PDF, SVG, pictures, CSV grid, spreadsheets, Word, PowerPoint
- the docs pane, with files written by an agent's tools and by shell commands
- `tos update` and the installer's versions; nano when Neovim is missing
- `tos chief`: `init`, `start`, the issue queue, and the poller restored with its settings (up to 0.4.28 with Enter)

**Read, and nothing found:** session names and socket paths (at most 85 bytes; macOS allows 103), renaming `readme` to
`README` (Apple's code allows it), Python 3.9, the program's signature, `tos update` while sessions run, and closing
the terminal window.

**Settled leads from the macOS support plan:** tab names, and restoring after `tos kill`, by the tests above.

### Not checkable without a real Mac: what to try

Each takes a minute or less. Try them in the terminal you use, and copying in Apple's Terminal too.

1. **Copying:** in the finder, drag over a preview, then press Cmd+V in another app. In iTerm2, first look at
   Settings > General > Selection > "Applications in terminal may access clipboard".
2. **Pictures:** open a PNG in the finder in iTerm2, then in Ghostty. It shows as a picture, stays selected, and goes
   when you select another file.
3. **Trash:** in the finder, press `m`, then Delete, on a test file. It appears in the Trash. `/usr/bin/trash` comes
   with macOS 15; on an older one, expect the message about `$TOS_TRASH`.
4. **Opening:** press `o` on a PDF, then on an `.mkv` file.
5. **Linked folder:** `mkdir -p /tmp/t && echo one > /tmp/t/a.md && tos finder /tmp/t`, then in another pane
   `echo two > /tmp/t/a.md`. Does the preview change?
6. **Open files:** `ulimit -n` in a pane. 256 means that glitch 3 applies.
7. **Notifications:** `tos chief check`. If nothing appears, allow Script Editor in System Settings > Notifications.
8. **Restart:** with `tos claude` in one tab and the poller in another, run `tos restart`. Both start again.
9. **A session left alone for four days:** macOS deletes old files in `/tmp`, where the sockets are
   (`crates/tos/src/paths.rs:20`). Reports disagree on whether sockets are included. If they are, `tos ls` says
   `EXITED` though the programs still run, and attaching starts a second copy.
10. **A session started over SSH:** `tos claude` in it may ask you to log in, because macOS keeps the login in the
    Keychain, which is locked over SSH. tmux users report the same.
11. **Page keys:** in Apple's Terminal, Fn+up may scroll the window instead of the preview; `[` and `]` page too.

## Conclusions

- **The core works on a Mac:** every end-to-end test passed there at 0.4.28. What is left is at the edges, where `tos`
  meets the terminal, the file system and macOS's own programs.
- **Worth planning first:** glitch 1 (copying) and glitch 3 (35 panes), because people will meet them; glitch 11,
  because it can lose or mix up work; then glitches 5, 6 and 7, which look like small fixes (an estimate).
- **Cheap to add to CI's Mac:** `tos chief`'s Python tests, and ffmpeg.
- **Still unknown:** everything under "what to try".

## Sources

- Clipboard: [Terminal gripes](https://thiagowfx.github.io/2022/03/macos-terminal-app-gripes/),
  [iTerm2's settings](https://iterm2.com/documentation-preferences-general.html)
- Colours: [MacRumors on macOS 26's Terminal](https://www.macrumors.com/2025/06/16/apples-terminal-app-macos-tahoe/)
- Open files: [Apple Developer Forums](https://developer.apple.com/forums/thread/735798) (older macOS versions)
- Python's certificates: [CPython issue 80525](https://github.com/python/cpython/issues/80525),
  [Python discussion, 3.13](https://discuss.python.org/t/mac-os-sequola-version-15-1-1-24b91-and-python-3-12-7-qnd-3-13-ssl-certificate-issues/72625)
- Notifications: [macscripter.net](https://www.macscripter.net/t/trying-to-use-terminal-for-display-notification/76593)
- Developer tools window: [Apple Developer Forums](https://developer.apple.com/forums/thread/704099)
- Videos: [MacPaw on MKV files](https://macpaw.com/how-to/play-mkv-files-mac)
- `trash`: [its manual page](https://keith.github.io/xcode-man-pages/trash.8.html)
- `/tmp`: [Apple Developer Forums](https://developer.apple.com/forums/thread/71382)
- Keychain over SSH: [Claude Code issue 29816](https://github.com/anthropics/claude-code/issues/29816)
