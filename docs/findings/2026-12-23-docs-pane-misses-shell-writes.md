# The docs pane misses a Markdown file that an agent writes with a shell command

**Date:** 2026-12-23 · **Related:** [the docs pane](../plans/2026-11-17-agent-plan-pane.md),
[following filters to the agent's file](../plans/2026-11-27-docs-pane-follow-filter.md)

## Question

On 2026-12-23 the user said: "in yigehenren tos tab now, it just created a new md file but the doc plane did not
follow to the new md file". Why did the docs pane stay on the old file?

The decision that depends on it: whether, and how, `tos hook` should also catch Markdown files that an agent
writes with a shell command instead of its file-writing tools.

## Method

Machine: Linux 6.8.0-155, `tos 0.4.18` (`target/release/tos`), Claude Code 2.1.356 in the `yigehenren` tab.

```sh
tos list-panes --all                                   # the tab's panes and the docs pane's list file
tail ~/.local/state/termos/docs/1797996006131-25448-4.jsonl          # what the server was told
tos dump-screen -p docs_45 | head                      # what the docs pane showed
stat -c '%n | birth %w | modify %y' ~/jieeostocks/yigehenren/yigehenren-an*.md
cat ~/.local/state/termos/agents/claude/settings.json  # the hook that `tos claude` installs
# The tool call that made the file, from the agent's transcript:
#   ~/.claude/projects/-home-hugegene-jieeostocks-yigehenren/1e31ff73-40af-40f2-a841-ea9310b0430a.jsonl
# Then, to prove the rest of the chain works:
tos action add-doc -p terminal_44 --cwd ~/jieeostocks/yigehenren \
    ~/jieeostocks/yigehenren/yigehenren-anthropic-analysis-fact-check.md
```

How often this happens: a script read every Claude Code transcript on this machine since 2026-11-21 (451 files)
and counted `Write`/`Edit`/`MultiEdit` calls on a `.md` file against `Bash` commands with `> x.md`, `>> x.md` or
`tee x.md` (targets under `/tmp` and `/dev` left out). It does not see a Markdown file written by a script the
shell command runs, so the shell count is a lower bound.

## Results

The tab's panes (trimmed):

```
37  6  yigehenren  terminal_44  terminal  claude --settings …/agents/claude/settings.json …  /home/hugegene/jieeostocks/yigehenren
37  6  yigehenren  docs_45      docs      tos docs --list …/docs/1797996006131-25448-4.jsonl   /home/hugegene/jieeostocks/yigehenren
```

The new file was born at 17:20:02, and two minutes later the list still had one line, from 11:20:

```
yigehenren-anthropic-analysis-fact-check.md | birth 2026-12-23 17:20:02.441 +0800
yigehenren-analysis-strategy.md             | birth 2026-12-23 11:20:06.102 +0800 | modify 2026-12-23 17:20:02.451 +0800

{"cwd":"/home/hugegene/jieeostocks/yigehenren","path":"…/yigehenren-analysis-strategy.md","t":1797996006.1315193}
```

The docs pane at 17:22:21 was following, on the old file:

```
 /yigehenren-analysis-strategy.md · 1 of 158 · following · Esc lists
▾ yigehenren/yigehenren-analysis-strategy.md                                              6h
```

The hook that `tos claude` installs runs only after three tools:

```json
"PostToolUse": [ { "hooks": [ { "command": "/home/hugegene/termos/target/release/tos hook --agent claude", … } ],
                   "matcher": "Write|Edit|MultiEdit" } ]
```

The agent made the file with the `Bash` tool, in one command of 22,055 characters, at 17:20:02 (09:20:02 UTC):

```sh
cat > /home/hugegene/jieeostocks/yigehenren/yigehenren-anthropic-analysis-fact-check.md <<'E'
# How the 一个狠人 channel analyses Anthropic, with a fact check
…
E
python3 /tmp/claude-1000/s/847849615555/scratchpad/e3.py; cd /home/hugegene/jieeostocks/yigehenren; grep -n -A12 "Broadcom  │ ──" yigehenren-analysis-strategy.md; …
```

The same command also changed `yigehenren-analysis-strategy.md` (through `e3.py`), 10 milliseconds after the
new file. In that whole session the agent wrote Markdown twice: once with `Write` (11:20, shown) and once with
this shell command (17:20, not shown).

After `tos action add-doc` by hand, the list got its second line at once:

```
{"cwd":"/home/hugegene/jieeostocks/yigehenren","path":"…/yigehenren-anthropic-analysis-fact-check.md","t":1798017859.9765022}
```

(The pane did not move then, because by that time the user had selected text in it, which stops following:
its title read `Ctrl+c copy · Esc clear`.)

How often, in Claude Code transcripts on this machine since 2026-11-21:

```
  1151  Write/Edit/MultiEdit on a Markdown file
   160  Bash command redirecting into a Markdown file
sessions with a Write/Edit on Markdown: 153; with a Bash redirect into Markdown: 72
```

## Conclusions

**The hook never ran, so the server was never told.** Nothing is wrong in the server or in the docs pane.

```
 ┌──────────────────┐  1. Bash: cat > x.md <<'E' …   ┌───────────────────────────┐
 │ claude           │ ─────────────────────────────▶ │ shell writes the file     │
 │ (yigehenren tab) │                                └───────────────────────────┘
 └────────┬─────────┘
          │ 2. PostToolUse, tool "Bash": the matcher is "Write|Edit|MultiEdit", so no hook runs   ✗ stops here
          ▼
 ┌──────────┐  3. IPC add-doc   ┌────────────┐  4. appends a line  ┌───────────────┐  5. notify  ┌────────────────┐
 │ tos hook │ ─ ─ ─ ─ ─ ─ ─ ─ ▶ │ tos server │ ─ ─ ─ ─ ─ ─ ─ ─ ─ ▶ │ docs/<id>.jsonl│ ─ ─ ─ ─ ─▶ │ tos docs --list│
 └──────────┘  (never sent)     └────────────┘                     └───────────────┘             └────────────────┘
```

- **Steps 3 to 5 work:** sending `add-doc` by hand appended the line at once.
- **The docs pane did see the file,** as one of the folder's 158 Markdown files, but following only moves to
  files that came through the list. That is on purpose: since 2026-12-12 a file the agent did not write must not
  outrank the agent's ([plan](../plans/2026-11-27-docs-pane-follow-filter.md)).
- **About 1 Markdown write in 8 is at risk** (160 of 1,311), and 72 of the sessions that wrote Markdown did it
  through the shell at least once. The system prompt that `tos claude` appends tells the agent that Markdown
  files it creates "are shown to the user in a pane beside this session", which is not true for these.
- **The other agents have the same gap.** Grok (`Edit|Write`) and Gemini (`write_file|replace`) match only their
  file tools. Codex and agy run the hook after every tool, but `named_files` in `crates/tos/src/agents.rs` reads
  only values under keys that mention a path or file, and `apply_patch` headers, so a shell command's text is
  skipped there too.

**Still unknown** (the first was answered later the same day, in
[what Claude Code hands a hook after a `Bash` call](2026-12-23-claude-bash-hook-payload.md); the second is decided in
[the plan](../plans/2026-12-23-docs-pane-shell-writes.md)):

- What a `Bash` hook payload gives besides the command text (for example how long the command ran), which decides
  how `tos hook` can tell a file the command wrote from one it only read or named. In this example the command
  names `yigehenren-analysis-strategy.md` only as an argument to `grep`, and its heredoc text mentions other
  existing Markdown files that it did not touch.
- Which file following should end on when one command writes several. Here the new file was written 10
  milliseconds before the old one was changed, so "the file changed last" would have kept the pane on the old one.
