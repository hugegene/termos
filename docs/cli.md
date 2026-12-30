# The `tos` command line: termos's extension API

Other people extend `tos` by writing programs that call its command line, in any language. `tos` has no plugin
system. An extension is an ordinary program that:
- **acts** with `tos action …`: zellij's actions, with the same names and flags
- **reads** state as JSON (`list-tabs -j`, `list-panes -j`)
- **reacts** to what happens with `tos subscribe`
- **shows** text in the status bar with `tos action set-status`

A user starts it from a key with a `Run` binding in `~/.config/termos/config.kdl`.

zellij scripts port by changing `zellij` to `tos` and `ZELLIJ_SESSION_NAME`/`ZELLIJ_PANE_ID` to
`TOS_SESSION`/`TOS_PANE_ID`.

**[docs/cli/](cli/README.md) has a page for every command,** with its usage, options and examples. The pages
are generated from the same definitions as `tos … --help`. This page covers what spans commands.

## Stability

`tos --version` prints the extension API's version: `tos 0.3.1 (extension API 2)`. Within one API version,
commands, flags, JSON fields and events are only ever **added**. They are never renamed, removed or changed in
meaning. Failures exit non-zero with the message on stderr.

## Which session

| Where the extension runs | How `tos` finds the session |
|---|---|
| In a `tos` pane | `TOS_SESSION` is set in every pane, so plain `tos action …` works. `TOS_PANE_ID` names the pane it runs in |
| Anywhere else | `tos -s NAME action …` (also `tos action -s NAME …`). Without either, the session is "main" |

## Ids

- **Tabs and panes have ids that never change while they exist.** Tab numbers and positions change as tabs
  open, close and move; ids don't.
- **Finder tabs come first and have no number.** A tab that holds a finder always sits left of the other tabs.
  The tab bar numbers the other tabs from 1, and `go-to-tab N` (and `GoToTab N` in `config.kdl`) uses those
  numbers. `position` in JSON and events counts every tab from 0, finders included.
- **Creating prints the new id:** `new-tab` prints a tab id (`3`), and `new-pane`, `run` and `edit` print a
  pane id (`terminal_7`).
- **Pane ids are accepted as `7`, `terminal_7`, `finder_7` or `preview_8`.** zellij has neither of the last
  two kinds.
  - **A finder is two panes:** its file list (kind `finder`) and its preview (kind `preview`).
  - **Closing either closes both.**
  - **Keys you send to either one** go to the finder, as if typed there.

## Commands

### Sessions

| Command | Does |
|---|---|
| `tos attach [NAME]` (`a`), `tos -s NAME` | Attach, starting the session if needed. `-b` starts it without attaching, `--forget` drops its saved layout first, `-f` runs restored commands, `-c` is accepted |
| `tos start [NAME]` | Start without attaching |
| `tos list-sessions` (`ls`) | zellij's shape: `NAME [2 tabs, 1 attached] (current)`, `NAME (EXITED - attach to restore)`. `-s` names only, `-r` reversed, `-n` accepted |
| `tos restart [NAME]`, `tos restart --all` | End a session and start it again in the same terminal, restoring its layout: moves it to a newly installed `tos`. Asks first, unless `-y`. See [Upgrading](#upgrading-tos-update) |
| `tos kill-session [NAME]` (`k`), `tos kill-all-sessions` (`ka`) | End sessions; layouts are kept for next time. `kill-all-sessions` asks first, unless `-y` |
| `tos delete-session [NAME]` (`d`), `tos delete-all-sessions` (`da`) | Forget saved layouts. `-f` also ends running sessions |
| `tos watch [NAME]` (`w`) | Show a session read-only; `q` or Ctrl+C stops |
| `tos run [-d right\|down] [-n NAME] [--cwd DIR] [-s] [--] COMMAND…` (`r`) | A new pane running COMMAND; prints its id. `-s` types it at a shell's prompt without running it |
| `tos edit [-l LINE] [-d DIR] [--cwd DIR] FILE` (`e`) | FILE in the editor in a new pane; prints its id |
| `tos subscribe` | Events, below |
| `tos finder [DIR]` | A finder tab |
| `tos update [--version X] [--force]` | Install the newest release, or X, over a `tos` that the one-line installer put there (below) |
| `tos claude`, `tos codex`, `tos agy`, `tos agent`, `tos grok`, `tos gemini` `[ARGS…]` | Start that agent with the docs pane's hook (below). Every argument goes to the agent |
| `tos hook --agent NAME` | What those agents' hooks run, with the tool call as JSON on stdin (below) |

### `tos action …` (`tos ac …`)

Pane actions take `-p/--pane-id` (default: the focused pane), and tab actions take `-t/--tab-id` (default: the
active tab).

**Tabs**

| Action | Does |
|---|---|
| `new-tab [-n NAME] [-c DIR] [--start-suspended] [--] [COMMAND…]` | A new tab; prints its id |
| `close-tab [-t ID]`, `close-tab-by-id ID` | Close a tab and everything in it |
| `go-to-tab N`, `go-to-tab-by-id ID`, `go-to-tab-name NAME [-c]` | Go to a tab; `-c` creates it if there's none |
| `go-to-next-tab`, `go-to-previous-tab` | Wrapping around |
| `rename-tab NAME [-t ID]`, `rename-tab-by-id ID NAME`, `undo-rename-tab [-t ID]` | Name a tab, or let it follow its folder again |
| `move-tab left\|right [-t ID]` | Move a tab one place |
| `toggle-active-sync-tab [-t ID]` | Type into every pane of a tab at once |
| `list-tabs [-j] [-s] [-p] [-d] [-l] [-a]` | zellij's columns, or JSON |
| `query-tab-names` | One name per line |
| `current-tab-info [-j]` | The active tab |

**Panes**

| Action | Does |
|---|---|
| `new-pane [-d right\|down] [-n NAME] [--cwd DIR] [-s] [--] [COMMAND…]` | A new pane (default: where there's most room); prints its id |
| `split right\|down [--cwd DIR] [-- COMMAND…]` | `tos`'s older form of `new-pane` |
| `edit FILE [-l LINE] [-d DIR] [--cwd DIR]` | As `tos edit` |
| `close-pane [-p ID]` (`close`) | Close a pane |
| `focus-pane-id ID`, `focus-next-pane`, `focus-previous-pane`, `move-focus DIR`, `move-focus-or-tab DIR` | Move focus |
| `focus TARGET` | `tos`'s form: left, right, up, down, next, prev or an id |
| `move-pane [DIR] [-p ID]`, `move-pane-backwards [-p ID]` | Swap a pane with a neighbour, or the next or previous pane |
| `rename-pane NAME [-p ID]`, `undo-rename-pane [-p ID]` | The name in the pane's frame |
| `toggle-fullscreen [-p ID]` (`zoom`) | Show a pane alone in its tab |
| `toggle-pane-frames` | Frames on or off |
| `resize increase\|decrease [DIR] [-p ID]`, `resize DIR [CELLS]` | zellij's form (5% steps), or `tos`'s (move the border by CELLS) |
| `clear [-p ID]` | Clear the screen and scrollback |
| `edit-scrollback [-p ID]` | Open the scrollback in the editor, in the pane's place |
| `set-pane-color [-p ID] [--fg COLOR] [--bg COLOR] [--reset]` | Default colours, `#00e000` or `rgb:00/e0/00`. Default pane: the one it runs in |
| `scroll-up`, `scroll-down`, `page-scroll-up`, `page-scroll-down`, `half-page-scroll-up`, `half-page-scroll-down`, `scroll-to-top`, `scroll-to-bottom` | `[-p ID]` |
| `list-panes [-j] [-t] [-c] [-s] [-g] [-a]` | zellij's columns, or JSON. `tos list-panes [-j] [-a]` too |
| `dump-screen [-p ID] [-f] [-a] [--path FILE]` | The pane's text; `-f` with scrollback, `-a` with colours. `tos dump-screen` too |
| `dump-layout` | The session's layout, as `tos` saves it (JSON) |
| `list-clients` | Attached clients |

**Input**

| Action | Does |
|---|---|
| `write-chars TEXT [-p ID] [--enter]` | Type text; `--enter` presses Enter after it (`tos`) |
| `write BYTE… [-p ID]` | Bytes as numbers: `write 27 91 65` |
| `paste TEXT [-p ID]` | Paste, bracketed if the program asked for it |
| `send-keys KEY… [-p ID]` | Keys as zellij names them: `"Ctrl a"`, `F1`, `"Alt Shift b"`, `Enter`, `PageDown` |

**Session**

| Action | Does |
|---|---|
| `switch-mode MODE` | normal, locked, pane, tab, resize, move, scroll, search, session, tmux |
| `switch-session NAME` | Move your client (the one that typed last) to another session, starting it if needed |
| `rename-session NAME` | Its socket, saved layout and log follow. Panes keep the old `TOS_SESSION` until restarted |
| `save-session` | Save the layout now (it's also saved every 2 seconds) |
| `detach` | Detach every attached client |

**`tos`'s own**

| Action | Does |
|---|---|
| `set-status [--id ID] [--ttl SECS] TEXT` | Show TEXT at the right of the status bar. Each `--id` is one segment, so extensions share the bar. Default id: `default` |
| `clear-status [--id ID]` | Remove a segment, or all |
| `reload-config` | Read `config.kdl` again; prints what it skipped |
| `add-doc [-p ID] [--cwd DIR] FILE` | Show FILE in the docs pane of the pane's tab, opening it if needed (below). Default pane: the one it runs in |
| `toggle-docs [-t ID]` | Show the tab's docs pane, or hide it |

## JSON

**`list-tabs -j`**: an array. Each tab has zellij's fields:
- `tab_id`, `position`, `name`, `active`
- `is_fullscreen_active`, `is_sync_panes_active`
- `viewport_rows`, `viewport_columns`, `display_area_rows`, `display_area_columns`
- `selectable_tiled_panes_count`

Fields for features `tos` lacks have fixed values: `panes_to_hide` (0), `are_floating_panes_visible` (false),
`other_focused_clients` ([]), `active_swap_layout_name` (null), `is_swap_layout_dirty` (false),
`selectable_floating_panes_count` (0), `has_bell_notification` and `is_flashing_bell` (false).

`tos` adds `auto_name`: true while the name is automatic. A finder tab is then `finder`, or `finder: <folder>`
when there are several; another tab follows its folder (the last part of the focused pane's working folder,
or `~` for home).

**`list-panes -j`**: an array. Each pane has zellij's fields:
- `id`, `is_plugin` (false), `is_focused`, `is_fullscreen`, `title`
- `exited` (false) and `exit_status` (null); exits come as events instead
- `pane_x`, `pane_y`, `pane_rows`, `pane_columns`, and the same with `content_` (inside the frame)
- `cursor_coordinates_in_pane`: `[column, row]`
- `terminal_command`: the command it was started with, or null for a shell
- `pane_command`: what runs now
- `pane_cwd`, `default_fg`, `default_bg`
- `tab_id`, `tab_position`, `tab_name`

`tos` adds:
- `kind`: `terminal`, `finder` (a finder's file list), `preview` (a finder's preview) or `docs` (a docs pane)
- `tab`: position from 1
- `name`: given with `rename-pane`
- `focused`, `visible`
- `x`, `y`, `cols`, `rows`
- `cwd`

`editor_pane`, a finder's Neovim pane, went on 2026-12-27, when the finder stopped editing files.

**`list-clients`**: `client_id`, `pane_id`, `running_command`, `active`, `cols`, `rows`, `images`.

## Agents and the docs pane

`tos claude` starts Claude Code with these additions, for that session only. Nothing is written to Claude's own
settings, and plain `claude` is unchanged.
- **A hook** that runs `tos hook --agent claude` after each `Write`, `Edit`, `MultiEdit` or `Bash`.
- **The same hook when a conversation starts,** also after `/clear`, `/resume` and `/branch`. It tells the session
  which conversation the pane has, so that a [restarted session](#upgrading-tos-update) resumes it.
- **A few lines at the end of its system prompt,** in three parts:
  - you're inside `tos`, and the `.md` files you write in this folder show beside you;
  - how to explain, in replies and in the files it writes: draw relationships as plain-text diagrams with one
    box for each logically separate part (a second arrow to the same part connects to the same box), walk
    through one concrete example, don't use short forms such as "option B" or coined abbreviations, and keep
    each reply self-contained;
  - before answering, measure when the answer depends on a fact that can be checked and isn't already known:
    run the command or read the file instead of guessing.

  If `~/.config/termos/agent-prompt.md` exists, its text replaces all three parts; an empty file means none. The
  default text is `DEFAULT_PROMPT` in `crates/tos/src/agents.rs`, to copy and change.

Each `.md` file the agent then creates or edits **inside its working folder** shows in the tab's **docs pane**, on
the tab's right, open. Files in agents' own folders (`~/.claude`, `~/.codex`, `~/.gemini`, `~/.cursor`,
`~/.grok`) never show, so Claude's memory doesn't.

- **Written with a file tool** (`Write`, `Edit`, a patch): the file the call names.
- **Written with a shell command** (since 2026-12-23): each file that the command's text names and that changed
  while the command ran.
  - `cat > docs/plan.md <<'E' …`, `sed -i 's/a/b/' notes.md` and `mv draft.md plan.md` show their file.
  - `grep -n x README.md` shows nothing: `README.md` is named, but it didn't change.
  - When one command changes several files, the ones it created go last, so the pane ends on a new file; among
    the rest, the one changed last goes last. A file that `sed -i` replaces counts as created.
  - Missed: a file the command doesn't name (a script that picks its own output name), and a name with a blank
    in it or built from a variable (`$OUT/plan.md`).
- **The working folder** is the folder the agent started in. For Claude Code it's also the folder its shell is
  in: after `cd crates/tos`, a file written to `docs/plans/` (outside `crates/tos`) still shows, and a relative
  name such as `notes.md` is looked for in `crates/tos` first, then in the starting folder.

[The plan](plans/2026-12-23-docs-pane-shell-writes.md) has the rule's reasons and what else it misses.

**The docs pane also lists the repository's other Markdown files,** together with the agent's, sorted by folder
and then by last modified. It lists the git repository it starts in, from its top folder: the tracked files and
the new ones that `.gitignore` doesn't ignore. Outside a repository it lists the folder and three levels of
subfolders, at most 1,000 files. `Ctrl+t d` starts it in the focused pane's folder, so it works without an agent
too. With nothing open, `j`/`k` move through the list and `Enter` opens a file; with one open, `Tab` and
`Shift+Tab` step through them.

For example, in `~/termos/crates/tos` press `Ctrl+t d`. The pane lists the 183 `.md` files of `~/termos`, such as
`docs/plans/2026-11-17-agent-plan-pane.md` and `README.md`, with nothing open. Then `tos claude` in the other pane
writes `docs/plans/2026-11-23-x.md`: it opens, alone. `Esc` lists every file, and it's the first one in
`docs/plans/`.

```
 $ tos claude
     │ (1) writes ~/.local/state/termos/agents/claude/settings.json (the hook), then becomes:
     ▼
 claude --settings …/claude/settings.json --append-system-prompt "You are running inside tos, …"
     │ (2) Write docs/plans/x.md
     │ (3) the hook runs: tos hook --agent claude   (the call on stdin; TOS_PANE_ID says which pane)
     ▼
 tos server ── (4) add-doc: appends the file to the tab's list, and opens the docs pane if it's closed
```

**How each agent gets the hook and the instructions:**

| Command | Hook | Instructions |
|---|---|---|
| `tos claude` | `--settings FILE` | `--append-system-prompt` |
| `tos codex` | `-c hooks.PostToolUse=[…]`. Codex asks once to trust it | `-c developer_instructions=…`, which replaces your own for that session if you set any |
| `tos agy` | `--settings FILE` | none: no flag adds to its system prompt |
| `tos agent` (Cursor) | `--plugin-dir DIR`, a plugin with an `afterFileEdit` hook | none: no flag adds to its system prompt |
| `tos grok` (xAI Grok Build) | `--plugin-dir DIR` | `--rules` |
| `tos gemini` | `GEMINI_CLI_SYSTEM_SETTINGS_PATH=FILE`, a settings file holding only the hook | none: `GEMINI_SYSTEM_MD` would replace its whole system prompt |

Only `tos claude`'s flags have been checked against a real Claude Code; the others follow each agent's
documentation. The same goes for shell commands: `tos gemini`'s hook also runs after `run_shell_command`, and
`tos codex` and `tos agy` run theirs after every tool, but only Claude Code's `Bash` has been tried. The files are in `~/.local/state/termos/agents/`.
[The plan](plans/2026-11-17-agent-plan-pane.md) and
[the finding](findings/2026-11-21-agent-launch-flags.md) have the details.

**The docs pane** is an ordinary pane running `tos docs`, one per tab, 40% of the tab's width:
- **A header line per file, sorted by folder,** then by when the file was last modified, most recent first. The
  folders are in alphabetical order, and the top folder's own files go last. The agent's files are in their
  folders like the rest.
  - For example, `docs/plans/a.md` modified at 10:00, `docs/cli/c.md` at 11:00 and `docs/plans/b.md` at 12:00 are
    listed as `docs/cli/c.md`, `docs/plans/b.md`, `docs/plans/a.md`. Modify `docs/plans/a.md`, in any program, and
    it moves above `docs/plans/b.md`.
  - In the folder of [`tos chief`'s issue queue](chief.md), `todo/` comes first, then `doing/`, then `done/`, then
    the rest. When the poller moves an issue from `todo/` to `doing/`, it moves to that group in the list. This
    applies to any listed folder with all three of these folders directly in it.
    [The plan](plans/2026-12-30-docs-pane-issue-queue-order.md).
  - The time on the right of each header is when the file was last modified.
  - A change shows at once on Linux, in the first 200 folders with Markdown files. In further folders, and on
    macOS in folders where the agent has written nothing, it can take 20 seconds.
  - [The plan](plans/2026-12-29-docs-pane-sorted-by-folder.md).
- **One file open at a time, filling the pane:** the title line, the file's header, then its text to the bottom
  row, with no other header above or below. It's rendered as the finder renders Markdown, and redrawn when the
  file changes. `Esc` goes back to the list, with that file highlighted; the title line says so (`Esc lists`).
  [The plan](plans/2026-12-12-docs-pane-open-file-fills.md).
- **Following:** while the title says `following`, the file written last opens by itself, alone, as if
  filtered for it: the title reads `/2026-11-27-x.md · 1 of 184 · following · Esc lists`. `Esc` goes back to the
  list of every file and goes on following. Opening another file yourself stops following and keeps what shows; `f` starts it again,
  opening the file the agent wrote last. A Markdown file you write yourself never outranks it, however new; only
  when no agent has written anything in this tab does `f` open the file changed last.
  [The plan](plans/2026-11-27-docs-pane-follow-filter.md).
- **Keys:**
  - `Tab`/`Shift+Tab` open the next or previous file.
  - `Enter` or a click on a header opens or closes that file.
  - `j`/`k`, the arrows, `PgUp`/`PgDn`, `g`/`G` and the wheel scroll the open file, or with none open, move
    through the list.
  - `Esc` clears the highlighted matches of a word found in the open file (below); without them, it goes back
    from an open file to the list; with a filter kept, a second `Esc` clears it.
  - `x` drops the highlighted file from the list. (The docs pane doesn't edit files, and nor does the finder: use
    `tos edit FILE`.)
  - `Backspace` goes back to what showed before the last change: the open file, the filter and the scroll. It
    undoes `x`, `Enter`, `Tab`, `f`, `/`, `Esc` and a click on a header, and goes back from the file following
    opened to the one before it (stopping following). It remembers 50 steps.
  - `/` in the list filters it. (With a file open, `/` finds a word in that file instead: see below. `Esc` goes
    back to the list.) Type part of a path, such as `agent`: the files whose path has those letters in order
    show, best match first, as in the finder. Then come the files whose title (first `# ` heading) has the typed
    words, and the files whose text has them, each with the title or line that matched under its header.
    `↑`/`↓` move, `Enter` opens the highlighted file and keeps the filter, and `Esc` cancels. `Enter` with no
    match does nothing. With a filter kept, `Esc` clears it (from an open file, the first `Esc` goes back to the
    matches), and `f` replaces it with following's.
    [The plan](plans/2026-11-23-docs-pane-filter.md) and
    [titles and text](plans/2026-12-12-docs-pane-back-and-search.md).
  - **Finding a word in a file:** with a file open, `/` and a word, such as `/osc 52`, finds it in that file as
    you type, as in the finder's preview. Every match is highlighted, the current one in orange, and the file
    scrolls to the first below where you were: `/osc 52▏ · match 1 of 3 · Enter keeps · Esc cancels`.
    - `Enter` keeps the matches: `/osc 52 · match 1 of 3 · n next · N previous · Esc clears`. `n` and `N` go to
      the next and previous match, round at the ends. `Esc` clears them; the next `Esc` lists the files.
    - `Esc` while typing puts the file back where it was. `Enter` with no match says
      `not found: osc 52 · Esc, then / finds files`.
    - Finding stops following, as selecting does, so the agent's next file doesn't replace the one you're reading;
      `f` follows again. `Esc` while typing follows again too.
    - A file opened from the list's `/` by a match in its text opens the same way, its matches highlighted.
    - The typed text matches as it is, case ignored, or if it never appears, word by word. A match is found in
      the lines as shown, so a phrase wrapped onto the next line isn't found.
    [The plan](plans/2026-12-12-find-in-preview-and-docs.md).
  - `t` folds the folders: the agent's files on top, then one folded line per folder with its count,
    then the top folder's own files. `Enter` or a click unfolds a folder; `Tab` passes over folders. A filter, or
    following's single file, shows as a plain list; `t` again goes back to the list of every file.
  - A letter that isn't a key, as in a reply typed into this pane by mistake, says so in the title line:
    `"i" isn't a key here · ⌫ back · Ctrl+t ← leaves`.
  - `q` closes the pane.
- **Copying, as in the finder's preview:**
  - **Drag** over the open file to select from one character to another; letting go copies it, and it stays
    highlighted until `Esc`. Dragging to the last row or below, or onto the header above the text, scrolls the
    file, and it keeps scrolling while you hold the button there.
  - **`v` or `V`** selects whole lines from the top of the screen. `j`/`k` extend them, and `y`, `Ctrl+c` or
    `Enter` copy them.
  - **`Ctrl+c`** copies the selection again; it never closes the pane.
  - Selecting stops following. The pane copies with OSC 52, which `tos` passes to your terminal's clipboard
    (`copied 15 characters`).
- **Once closed, it stays closed:** new files only count up in the status bar (`▤ docs: 2 new`). To open it
  again: **`Ctrl+t` then `d`**, a click on that segment, or `tos action toggle-docs`. `Ctrl+t d` also hides it.
  In `config.kdl` the same is the action `ToggleDocs`.

**`tos hook --agent NAME`** reads the hook's JSON from stdin, in the agent's shape. The file can be in
`tool_input`, `toolCall.args`, `toolArgs` or a top-level `file_path`, or named in an `apply_patch` patch. It
sends one `add-doc` per Markdown file inside the `cwd` the JSON names. It never fails and prints nothing; for
`agy` it prints the `{}` that `agy` expects. With `TOS_HOOK_LOG=1` in the agent's environment, each call goes to
`~/.local/state/termos/agents/hook.log`.

## Events: `tos subscribe`

```
tos subscribe [-f raw|json] [-p PANE…] [-s [N]] [--ansi]
```

`tos subscribe` prints one JSON object per line as things change, until the session ends.
- **Format:** with `-f json`, everything is JSON. With `raw` (the default), pane text prints as plain lines
  and other events as JSON.
- **Pane text:** `-p` also sends those panes' text: once at the start (with `-s`, plus all of the scrollback,
  or its last N lines), then whenever it changes. A subscription to panes ends when they've all closed.

| Event | Fields |
|---|---|
| `tab_opened` | `tab_id`, `name`, `position` |
| `tab_closed` | `tab_id` |
| `tab_renamed` | `tab_id`, `name` |
| `tab_moved` | `tab_id`, `position` |
| `tab_focused` | `tab_id` |
| `pane_opened` | `pane_id`, `tab_id`, `kind`, `title` |
| `pane_closed` | `pane_id`, `tab_id`, `exit_status` (the program's status, 128 + signal if killed, or null) |
| `pane_retitled` | `pane_id`, `title` |
| `pane_renamed` | `pane_id`, `name` |
| `pane_moved` | `pane_id`, `tab_id` (to another tab) |
| `pane_focused` | `pane_id` |
| `pane_text` | `pane_id`, `lines` |
| `mode_changed` | `mode` |
| `client_attached`, `client_detached` | `client_id` |
| `status_clicked` | `id` (the segment), `button` (`left`, `right`, `middle`) |

**How events are made:**
- They are differences from the session as it was when you subscribed: nothing is replayed. Read the current
  state with `list-tabs -j` and `list-panes -j`.
- Changes are collected for up to 0.1 seconds. Something that appears and disappears within that time may
  not be reported.

## Key bindings: `~/.config/termos/config.kdl`

The file is `$TOS_CONFIG` if set, else `$XDG_CONFIG_HOME/termos/config.kdl`, else `~/.config/termos/config.kdl`. It's
read when a session starts, and by `tos action reload-config`. It uses zellij's keybind syntax, so zellij
`bind` blocks copy across:

```kdl
keybinds {
    tab {
        bind "p" { Run "tos" "chief" "ls" { direction "Down"; name "chief"; }; SwitchToMode "Normal"; }
    }
    shared_except "locked" {
        bind "Alt y" { WriteChars "make test"; Write 13; }
    }
}
```

- **Blocks:**
  - modes: `normal`, `locked`, `pane`, `tab`, `resize`, `move`, `scroll`, `search`, `session`, `tmux`
  - `shared`, `shared_except "mode"…` and `shared_among "mode"…`
- **A binding replaces `tos`'s own key in that mode.** `clear-defaults=true` is ignored: `tos` keeps its keys.
- **tmux's keys are opt-in.** `Ctrl+b` goes to the program unless you bind it. zellij's binding turns tmux mode
  on (`c` `%` `"` `,` `[` `o` `n` `p` `z` `x` `d`, `f` finder, and `Ctrl+b` again to send a real `Ctrl+b`), and
  leaves `Ctrl+b` as page up in scroll and search mode:

  ```kdl
  keybinds {
      shared_except "locked" "scroll" "search" "tmux" {
          bind "Ctrl b" { SwitchToMode "tmux"; }
      }
  }
  ```
- **Actions:**
  - `Run "cmd" "arg"…`, with `cwd`, `direction`, `name`, `start_suspended` and `close_on_exit`
  - `NewTab`, with `name` and `cwd`
  - `SwitchToMode`, `NewPane`, `CloseFocus`, `CloseTab`
  - `MoveFocus`, `MoveFocusOrTab`, `FocusNextPane`, `FocusPreviousPane`, `SwitchFocus`
  - `GoToTab`, `GoToNextTab`, `GoToPreviousTab`, `ToggleTab`
  - `ToggleFocusFullscreen`, `TogglePaneFrames`, `ToggleActiveSyncTab`
  - `Resize`, `MovePane`, `MovePaneBackwards`, `MoveTab`
  - `BreakPane`, `BreakPaneLeft`, `BreakPaneRight`
  - `Clear`, `EditScrollback`
  - the eight scroll actions, `Search`, `SearchToggleOption`
  - `UndoRenamePane`, `UndoRenameTab`
  - `Write`, `WriteChars`, `Detach`, `Quit` (asks first)
  - `ToggleDocs`: show or hide the tab's docs pane (`tos`'s own)
- **Skipped, with a warning naming the line:** a binding that uses anything else (plugins, floating panes,
  swap layouts, pane groups). The warnings show briefly in the status bar when you attach, and in full from
  `tos action reload-config`.

## Upgrading: `tos update`

The one-line installer keeps each version in its own folder and makes `tos` a symlink to the current one,
as Claude Code does:

```
~/.local/bin/tos  ──symlink──▶  ~/.local/share/termos/versions/0.3.1/tos
                                ~/.local/share/termos/versions/0.3.0/tos   (the one before, kept)
```

- **`tos update`** asks for the newest release first, and stops with `tos 0.3.1 is already the newest
  release` if there's nothing newer. Otherwise it downloads the newest `install.sh` and runs it.
  `tos update --version 0.3.0` installs a particular release, for example to go back. Releases before 0.3.0
  have no `tos update`, so they need `--force`: after installing one, only the one-line installer comes back.
  Releases before 0.2.0 were called `tb` and can't be installed this way. The installer keeps the version that was current before, so a
  session still running it is unaffected. Afterwards `tos update` names the sessions still running and how
  to move them to the new version: `tos restart`. A `tos` that the installer didn't put there, such as a `cargo build`, is never
  replaced: `tos update` says so and stops.
- **`tos restart`**, typed in a pane, ends the session it is in and brings it back in the same terminal, run
  by the `tos` you typed: the newly installed one. No detach, and nothing to type in the outer shell.
  - It asks first, because every program in the session ends (`-y` skips the question). The tabs, panes,
    folders and commands are restored as `tos attach` restores them: commands are typed at the prompt and wait
    for Enter, or run again with `-f` (`--force-run-commands`).
  - Where `tos claude` was running, `tos claude --resume ID` is typed and run, with the options you gave it, without
    waiting for Enter or `-f`: it only opens the conversation, and sends no message. So
    each tab gets its own conversation back, also after a `/clear` or `/resume` in it. If nothing was said yet, it is
    `tos claude` alone, which waits for Enter. A Claude started by tos 0.4.26 or earlier has no hook that
    tells tos its conversation: it
    comes back as a new one. [The plan](plans/2026-12-29-restart-resumes-claude.md).
  - Where the poller of `tos chief` was running, `tos chief poll` is typed and run, also without `-f`.
    [The plan](plans/2026-12-30-restored-poller-starts.md).
  - `tos restart NAME` restarts another session, and `tos restart --all` every running one.
  - Every terminal attached to the session comes back to it. A terminal that only watches (`tos watch`) stops.
  - How it comes back: `tos restart` leaves a file, `<session>.restart`, beside the session's socket. An
    attached client whose session ends looks for it, and if it is there, replaces itself with
    `<that tos> attach <session>`, which starts the server again.
  - A client from before `tos restart` existed (0.4.22 and earlier) doesn't look: the outer terminal shows
    `[session main ended]`, the session is started again in the background about 3 seconds later, and
    `tos attach` there shows it. So the first update that brings `tos restart` needs that one command.
  - Since 2026-12-27; [the plan](plans/2026-12-27-restart-session-from-inside.md).
- **A session left running** keeps the program it started with. When it needs more of that program (the
  viewer of a docs pane, or the server of a session you switch to), it starts the file at the path it started
  from. That is the same version after one `tos update`, since the version before is kept, and the new file
  after a `cargo build`. Once nothing is at that path (a second `tos update` removes the folder of the version
  before last), it starts the `tos` on `PATH`. Since 2026-12-24;
  [the plan](plans/2026-12-24-replaced-program-file.md).
- **The notice:** each session's server checks for a newer release, asking GitHub at most once a day per
  machine. The answer is kept in `~/.local/state/termos/update-check`. A newer release shows in the status
  bar as `tos 0.3.2 is available: run tos update`, a segment with the id `update`.
  `tos action clear-status --id update` hides it. Extensions see its clicks as `status_clicked` events like
  any other segment.
- **`TOS_NO_UPDATE_CHECK=1`** turns the check off. It's one request to
  `https://github.com/hugegene/termos/releases/latest`, which redirects to the newest tag. Nothing else is
  sent.
- **`TOS_RELEASES_URL`** (for tests) replaces `https://github.com/hugegene/termos/releases`.

## Not copied from zellij

- `attach --index`, and zellij's remote-session options.
- **Plugins:** `plugin`, `pipe`, `launch-plugin`, `launch-or-focus-plugin`, `start-or-reload-plugin`.
- **Layout files:** `override-layout`, `new-tab --layout`.
- **`web`:** the phone plan covers phones.
- **Config commands:** `setup`, `options`, `convert-*`, `list-aliases`.
- **Arriving with floating panes (rebuild step 8):** floating, stacked and pinned panes, swap layouts and
  borderless panes, and their 12 actions.

## Example extension

[`examples/exit-watcher.py`](examples/exit-watcher.py) shows a status-bar warning when a pane's command fails,
and goes back to its tab when you click the warning:

```sh
python3 docs/examples/exit-watcher.py          # inside a tos session
```

It subscribes with `tos subscribe --format json`, remembers pane titles from `pane_opened` and
`pane_retitled`, and on a `pane_closed` with a non-zero `exit_status` runs
`tos action set-status --id exit-watcher --ttl 30 "✗ make exited 2"`. On a `status_clicked` with that id, it
clears the warning and runs `tos action go-to-tab-by-id`.

For a full-size example, see `tos chief` ([guide](chief.md), source `crates/tos/chief/chief.py`), a feature of
`tos` that is built on these commands alone. Its poller watches GitHub for pull requests that need you, and a
folder of issues, and opens a tab with Claude for each, in the session you start it in, or in a background
session it starts with `tos attach --create-background`.
It finds its own tab through `TOS_PANE_ID` and `list-panes -j`. Because `tos` copied zellij's commands, the same
script drives zellij too: only the program name and the pane variables change.
