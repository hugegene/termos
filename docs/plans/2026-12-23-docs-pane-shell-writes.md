# The docs pane also shows Markdown files that an agent writes with a shell command

**Status:** built, and released in tos 0.4.19 (2026-12-23) · **Date:** 2026-12-23 · **Related:**
[the docs pane and the agent launchers](2026-11-17-agent-plan-pane.md),
[following filters to the agent's file](2026-11-27-docs-pane-follow-filter.md) · **Findings:**
[the docs pane misses shell writes](../findings/2026-12-23-docs-pane-misses-shell-writes.md),
[what Claude Code hands a hook after a `Bash` call](../findings/2026-12-23-claude-bash-hook-payload.md)

**Changes:**
- **2026-12-23, after building:** a trial with a real Claude Code showed that `sed -i` makes the file it edits
  look created, because it replaces the file with a new one. A command that creates one Markdown file and edits
  another with `sed -i` therefore ends on whichever changed last. Measured at 4 of 165 such commands, so it is
  listed under "What it still misses" and not fixed
  ([finding](../findings/2026-12-23-claude-bash-hook-payload.md), the section added later).
- **2026-12-23, tagged:** the user said "Commit push tag and build local release". The fix is commit
  `2d9ecfb`; it passed CI on Linux and on a Mac; tos 0.4.19 is the tag `v0.4.19`, and `target/release/tos` was
  built from it.
  - **The GitHub release was published at 21:26 (+08), on the fourth attempt,** with the tarballs for the three
    targets. The release workflow built both Linux targets at once, but GitHub cancelled the macOS build three
    times after 15 minutes each: "The job was not acquired by Runner of type hosted … capacity constraints,
    jobs targeting macOS arm64 runners". Nothing in the code was involved. Each new attempt was
    `GH_TOKEN=$(gh auth token --user hugegene) gh run rerun 51332735776 --repo hugegene/termos --failed`.
  - **A session that was running during the build** cannot open a new docs pane until it is started again
    ([finding](../findings/2026-12-23-rebuilt-program-and-running-server.md)).
- **2026-12-24:** that last point has its own plan, built the same day:
  [a running `tos` keeps working after its program file is replaced](2026-12-24-replaced-program-file.md).

## Decision

The user said on 2026-12-23: "in yigehenren tos tab now, it just created a new md file but the doc plane did not
follow to the new md file". The agent had written the file with a shell command (`cat > x.md <<'E' …`), and
`tos claude`'s hook ran only after `Write`, `Edit` and `MultiEdit`. Asked whether to build the fix, the user said
"Yes".

1. **`tos claude`'s hook also runs after `Bash`.** `tos gemini`'s also runs after `run_shell_command`. `tos codex`
   and `tos agy` already run it after every tool.
2. **After a shell command, `tos hook` shows each Markdown file that the command names and that changed while it
   ran.**
   - **Names:** a word of the command's text that ends in `.md` or `.markdown`. Words end at a blank, a quote or
     a shell operator, so `> plan.md`, `--output=plan.md`, `"plan.md"` and `` `plan.md` `` all name `plan.md`.
   - **Changed while it ran:** the file's content, name or attributes changed at or after the command's start.
     Claude Code gives the time the command ran (`duration_ms`); the start is the hook's own time less that, less
     2 seconds to spare (measured: the hook starts 19 milliseconds after the command ends). An agent that gives no
     duration gets the last 10 seconds (an **estimate**, to tune).
   - **So a file that is only read stays out:** `grep -n x README.md` names `README.md`, but it did not change.
3. **When one command changes several files, the ones it created go last,** so following ends on a new file.
   Among the rest, and among the created ones, the file changed last goes last. "Created" is what the file
   system says: a creation time at or after the command's start.
4. **The agent's folder is the one it started in, not only the shell's.** Claude Code's `cwd` follows a `cd`; the
   starting folder is in `CLAUDE_PROJECT_DIR`. A file shows when it is inside either folder, and a relative name
   is looked for in the shell's folder first, then the starting folder. The docs pane is told the starting
   folder. This fixes a second, older cause found while measuring: after `cd sub`, a file written to the
   starting folder, even with `Write`, was outside `cwd` and never shown.

Cost: about 3 milliseconds after each `Bash` call (measured), and no message to the server unless a named file
changed.

## Example

The command from the `yigehenren` tab, shortened. Before it ran, `yigehenren-analysis-strategy.md` and
`bitcoin-to-anthropic-money-flow.md` existed; the docs pane was following, on the first.

```sh
cat > /home/hugegene/jieeostocks/yigehenren/yigehenren-anthropic-analysis-fact-check.md <<'E'
# How the 一个狠人 channel analyses Anthropic, with a fact check
… explained in `bitcoin-to-anthropic-money-flow.md` …
E
python3 /tmp/…/e3.py; cd /home/hugegene/jieeostocks/yigehenren; grep -n -A12 "Broadcom" yigehenren-analysis-strategy.md; …
```

`e3.py` edits `yigehenren-analysis-strategy.md`. What `tos hook` does with it, step by step:

```
 word in the command                                  exists in     changed while   created while
                                                      the folder?   it ran?         it ran?
 ───────────────────────────────────────────────────  ────────────  ──────────────  ──────────────
 /home/…/yigehenren-anthropic-analysis-fact-check.md  yes           yes  17:20:02.441  yes
 bitcoin-to-anthropic-money-flow.md  (in the text)    yes           no   10:41          –     → dropped
 yigehenren-analysis-strategy.md     (grep's file)    yes           yes  17:20:02.451  no

 sent to the server, in this order:   1. yigehenren-analysis-strategy.md          (changed, not created)
                                      2. yigehenren-anthropic-analysis-fact-check.md   (created: last)
 the docs pane, following, ends on:   /yigehenren-anthropic-analysis-fact-check.md · 1 of 158 · following
```

By change time alone the pane would have ended on the old file, changed 10 milliseconds after the new one was
created. That is why created files go last.

How the write now reaches the pane; only the first two steps are new:

```
 ┌──────────────────┐ 1. Bash: cat > x.md <<'E' …     ┌───────────────────────┐
 │ claude           │ ──────────────────────────────▶ │ shell writes the file │
 │ (tos claude)     │                                 └───────────────────────┘
 └────────┬─────────┘
          │ 2. PostToolUse JSON on stdin: tool "Bash", the command's text, duration_ms   (matcher now has Bash)
          ▼
 ┌─────────────────────────────────────────────┐ 3. IPC add-doc, once  ┌────────────┐ 4. appends   ┌─────────────────┐
 │ tos hook                                    │    per file           │ tos server │    a line    │ docs/<id>.jsonl │
 │  words ending .md  →  exist in the folder?  │ ────────────────────▶ │            │ ───────────▶ └────────┬────────┘
 │  →  changed since the command began?        │    (socket)           └────────────┘                       │ 5. notify
 │  →  created ones last                       │                                       ┌────────────────────▼───────┐
 └─────────────────────────────────────────────┘                                       │ tos docs --list FILE       │
                                                                                       │ following: opens the last  │
                                                                                       └────────────────────────────┘
```

## Options considered

| Option | For | Against |
|---|---|---|
| **A. Named in the command, and changed while it ran** (chosen) | Covers `>`, `>>`, `tee`, `sed -i`, `mv`, `cp`, `pandoc -o` and a script given the name, with one rule. Looks only at the few files named, so it costs nothing | Misses a file that a script writes without the command naming it |
| B. Every Markdown file of the folder that changed while the command ran | Also catches files the command does not name | `git checkout`, `git pull` or `TOS_UPDATE_DOCS=1 cargo test` (which rewrites the pages in `docs/cli/`) would flood the pane with files the agent did not write as documents. It lists the whole repository after every `Bash` call |
| C. Only the targets of `>`, `>>` and `tee` | Never shows a file that was only read, without looking at times | Misses `sed -i`, `mv`, `cp`, `-o FILE` and scripts; needs a shell parser to be right about quotes and heredocs |
| D. The docs pane follows any new file in the folder (it already watches it) | No hook change | It cannot tell the agent's file from yours. On 2026-12-12 you decided that a file the agent did not write must not outrank the agent's ([plan](2026-11-27-docs-pane-follow-filter.md)) |
| E. A line in the starting prompt: "write Markdown with your file tools" | One sentence | The agent may still use the shell, and agy, Cursor and Gemini take no added prompt. Not done |

## What it still misses

- **A new file can lose to an old one that `sed -i` or `perl -i` edited later in the same command.** Those tools
  replace the file with a new one, so the old file looks created too, and the one changed last wins. Measured: 4
  of 165 commands that redirect into a Markdown file. An exact answer needs `tos hook` to run before each `Bash`
  call as well (`PreToolUse`), to note which named files exist. Not built.
- **A file the command writes without naming it,** such as a script that chooses its own output name.
- **A name with a blank in it,** or built from a variable (`$OUT/plan.md`).
- **A relative name in a third folder:** written in a folder the command entered and left again, when that folder
  is neither the shell's at the end nor the starting one.
- **A command started in the background** (`run_in_background`), if its hook fires when it starts: not tried.
- **It can show a file that someone else changed** during the same seconds, if the command names it.
- **Agents other than Claude Code are not confirmed** (they were not run). Codex's `exec` carries its command
  inside JavaScript text under a key that is not known. Grok and Cursor still hook only their file tools: their
  shell tools' names are not known.

## Steps

1. `crates/tos/src/agents.rs`:
   - the matchers: `Write|Edit|MultiEdit|Bash` for Claude, `write_file|replace|run_shell_command` for Gemini;
   - `command_texts` (strings, or lists of strings, under keys that mention `command` or `cmd`) and
     `markdown_words`;
   - `command_began` (from `duration_ms`, else 10 seconds) and the change and creation times of a file;
   - `written`: the files a tool call names by path, then the shell command's, created ones last;
   - `keep` takes the folders (the shell's, then the starting one); `tos hook --agent claude` reads
     `CLAUDE_PROJECT_DIR`.
2. Unit tests: the words of the real command above; each agent's command key; a command that creates one file,
   edits another and only names a third; the order; a file in the starting folder while the shell is in a
   subfolder; the start time with and without a duration.
3. End-to-end test (`crates/tos/tests/e2e.rs`): a `Bash` payload that names a file just written opens the docs
   pane on it; one that only reads a file opens nothing.
4. `docs/cli.md`: the hook runs after `Bash` too, the rule above, and the starting folder.
5. Tried with a real Claude Code in an isolated session: the four cases of the finding's added section.
6. Released as tos 0.4.19, and `target/release/tos` built (2026-12-23).
7. Yours, to have it in your own session: start `tos claude` again in a tab, so that it writes the new hook
   (whether a running Claude Code reads the hook's file again is not known). A tab whose docs pane is closed
   also needs the session started again before the pane can open, because the running server was started from
   the program file that the build replaced.
