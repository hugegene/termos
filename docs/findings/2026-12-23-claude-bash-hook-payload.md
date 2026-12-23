# What Claude Code hands a hook after a `Bash` call, where the hook runs, and what it costs

**Date:** 2026-12-23 · **Related:** [the docs pane misses shell writes](2026-12-23-docs-pane-misses-shell-writes.md),
[the plan this is for](../plans/2026-12-23-docs-pane-shell-writes.md)

## Question

`tos hook` is to find the Markdown files that an agent's shell command wrote. Three decisions depend on facts
about Claude Code:

1. **Telling a file the command wrote from one it only named.** Does the payload say when the command began, so
   the file's change time can be compared with it?
2. **Which folder a relative name belongs to.** Is the payload's `cwd` the folder the agent started in, or the
   shell's folder after a `cd`?
3. **Whether running the hook after every `Bash` call is affordable.** `Bash` is called about 7 times as often
   as `Write` and `Edit` together ([finding](2026-11-17-agent-plan-sources.md): 28,708 against 3,882).

And for the other agents: what their shell tool is called, and under which key the command comes.

## Method

Machine: Linux 6.8.0-155, Claude Code 2.1.357, `tos 0.4.18` (`target/release/tos`), Gemini CLI 0.62.0,
agy 1.5.30, Codex 0.172.0.

Two runs of `claude -p --model haiku --settings FILE --allowedTools Bash Write` in an empty git repository
(`work/`), where `FILE` holds one `PostToolUse` hook with the matcher `Bash|Write`. The hook is a shell script
that appends the time, its own folder, `$CLAUDE_PROJECT_DIR` and its standard input to a log:

```sh
{ printf 'HOOK_AT %s PWD=%s CLAUDE_PROJECT_DIR=%s\n' "$(date +%s.%N)" "$(pwd)" "$CLAUDE_PROJECT_DIR"; cat; } >> payloads.log
```

- **Run 1,** one command: `echo early > early.md; sleep 3; echo late > late.md; cat early.md`.
- **Run 2,** four calls, one at a time:
  1. `Bash`: `mkdir -p sub && cd sub && echo inner > inner.md`
  2. `Write`: `work/root.md`
  3. `Bash`: `echo up > ../up.md`
  4. `Bash`: `(cd .. && echo back > subshell.md); pwd`

The hook's cost: 200 runs each of `target/release/tos hook --agent claude` from Python's `subprocess.run`, with
`TOS_SESSION` and `TOS_PANE_ID` set, on a small `Bash` payload (`cargo test --workspace`, 3,243 bytes) and on the
22,055-character command from the `yigehenren` session (28,991 bytes); and of `/bin/true` for scale.

The other agents, without running them:

```sh
grep -rhoE "run_shell_command|SHELL_TOOL_NAME ?= ?['\"][a-z_]+['\"]" <gemini's package> | sort | uniq -c
strings -n 6 ~/.local/bin/agy | grep -oE '"?(CommandLine|command_line|commandLine)"?' | sort | uniq -c
# Codex: the tool calls in the 12 newest rollouts under ~/.codex/sessions
```

## Results

**Run 1,** the payload (the transcript path and model fields trimmed):

```
HOOK_AT 1798027402.429420969
{"cwd":"…/hookprobe/work","permission_mode":"default","hook_event_name":"PostToolUse","tool_name":"Bash",
 "tool_input":{"command":"echo early > early.md; sleep 3; echo late > late.md; cat early.md","description":"Write early.md, …"},
 "tool_response":{"stdout":"early","stderr":"","interrupted":false,"isImage":false,"noOutputExpected":false},
 "tool_use_id":"toolu_01SGmpHDojFxo78dpananWxM","duration_ms":3041}

early.md   modified 20:03:19.407899243   (1798027399.408)
late.md    modified 20:03:22.409908174   (1798027402.410)
```

So the hook's time less `duration_ms` is 1798027399.388: 19 milliseconds before the command's first write. The
hook ran 19 milliseconds after its last write.

**Run 2:**

```
HOOK_AT …494.611 PWD=…/work/sub CLAUDE_PROJECT_DIR=…/work
{"cwd": "…/work/sub", "tool_name": "Bash",  "tool_input": {"command": "mkdir -p sub && cd sub && echo inner > inner.md", …}, "duration_ms": 43}
HOOK_AT …496.455 PWD=…/work/sub CLAUDE_PROJECT_DIR=…/work
{"cwd": "…/work/sub", "tool_name": "Write", "tool_input": {"file_path": "…/work/root.md", "content": "hello\n"}, "duration_ms": 26}
HOOK_AT …497.585 PWD=…/work/sub CLAUDE_PROJECT_DIR=…/work
{"cwd": "…/work/sub", "tool_name": "Bash",  "tool_input": {"command": "echo up > ../up.md", …}, "duration_ms": 16}
HOOK_AT …498.784 PWD=…/work/sub CLAUDE_PROJECT_DIR=…/work
{"cwd": "…/work/sub", "tool_name": "Bash",  "tool_input": {"command": "(cd .. && echo back > subshell.md); pwd", …}, "duration_ms": 21}

files made: work/sub/inner.md  work/root.md  work/up.md  work/subshell.md
```

**The hook's cost:**

```
small payload   3243 bytes: median 3.11 ms, 95th percentile 3.53 ms, worst 3.96 ms
big   payload  28991 bytes: median 3.22 ms, 95th percentile 4.13 ms, worst 5.62 ms
/bin/true                    : median 0.97 ms
```

**The other agents:**

```
gemini:   119 run_shell_command        3 SHELL_TOOL_NAME = "run_shell_command"
agy:       33 command_line   17 commandLine   1 "command_line"   1 "commandLine"
codex:    181 exec   {"<raw string>": "text(await tools.exec_command({cmd:\"pwd && rg --files …"}
            4 js     1 request_user_input_async
```

## Conclusions

1. **Claude Code says how long the command ran:** `duration_ms`, on `Bash` and `Write` alike. The hook's own time
   less `duration_ms` was 19 milliseconds before the first write, so "changed since then, with a second or two
   to spare" separates a written file from one that was only read or named.
2. **The payload's `cwd` is the shell's folder, not the agent's.** After `cd sub` it stays `…/work/sub` for every
   later call, `Write` included, and the hook itself runs there. The folder the agent started in is in
   `CLAUDE_PROJECT_DIR`.
   - **This is a second way the docs pane misses a file, older than the shell one.** `tos hook` shows only files
     inside the payload's `cwd`. In run 2 that rule drops `work/root.md` (written with `Write`) and
     `work/up.md`, because both are outside `work/sub`.
   - **A relative name can belong to either folder:** `inner.md` and `../up.md` are relative to the shell's
     folder, but `subshell.md` (written in a subshell that ran `cd ..`) exists only under the starting folder.
3. **The hook costs about 3 milliseconds a call,** whatever the payload's size, of which 1 is starting any
   program. After every `Bash` call that is nothing next to the command itself.
4. **The other agents** (not run, so these are read from their programs, not confirmed):
   - **Gemini CLI's shell tool is `run_shell_command`.**
   - **agy** names the command `command_line` or `commandLine`.
   - **Codex** runs commands through `exec`, whose input is JavaScript text such as
     `tools.exec_command({cmd:"…"})`. Under which key its hook payload carries that text is unknown.
   - **None is known to give a duration.**

**Still unknown:** whether a `Bash` call started with `run_in_background` fires `PostToolUse` when it starts or
when it ends; it was not tried. If when it starts, files it writes later are not seen.

## Added later on 2026-12-23: a trial of the built hook, and how often one command changes several files

**Question:** does the built hook work with a real Claude Code, and which file does following end on when one
command changes several? The plan's rule "files the command created go last" depends on it.

**Method:**

- **The trial.** An isolated `tos` session (`TOS_SOCKET_DIR=/tmp/tosprobe`, its own `TOS_STATE_DIR`, started with
  `target/debug/tos start trial`), a new git repository holding `strategy.md` and `money-flow.md`, and
  `TOS_SESSION=trial TOS_PANE_ID=1 TOS_HOOK_LOG=1 target/debug/tos claude -p --model haiku --allowedTools Bash Write`
  with four steps, one tool call each:
  1. `Bash`: `printf "# A fact check\n\nSee money-flow.md.\n" > fact-check.md; sed -i "s/The plan/The plan, checked/" strategy.md; grep -n plan strategy.md money-flow.md`
  2. `Bash`: `mkdir -p sub && cd sub && cat ../money-flow.md`
  3. `Write`: `plan.md` in the starting folder
  4. `Bash`: `echo "# Inner" > inner.md`
- **How often.** A script over the same transcripts as the first finding (Claude Code, this machine, since
  2026-11-21), with heredoc text left out, counting `Bash` commands by how they change Markdown files.

**Results:**

```
=== hook log (command and outcome)
Bash  cwd=…/work      44ms  'printf "# A fact check\n\nSee money-flow.md.\n" > fact-check.md; sed -i "s/The plan/The plan, c…'
      shown: ["…/work/fact-check.md", "…/work/strategy.md"]
Bash  cwd=…/work/sub  26ms  'mkdir -p sub && cd sub && cat ../money-flow.md'
      shown: []
Write cwd=…/work/sub  16ms  '…/work/plan.md'
      shown: ["…/work/plan.md"]
Bash  cwd=…/work/sub  19ms  'echo "# Inner" > inner.md'
      shown: ["…/work/sub/inner.md"]

=== panes
1 terminal …/trial/work
2 docs     …/trial/work
```

```
   165  redirects into a Markdown file
    52  edits a Markdown file in place (sed -i, perl -i)
    46  moves or copies to/from a Markdown file (mv, cp, git mv)
    23    redirects into two or more Markdown files
     7    in-place edits of two or more Markdown files
     4    redirect + in-place edit of another Markdown file
```

**Conclusions:**

- **The built hook works with a real Claude Code:** `tos claude` wrote the matcher `Write|Edit|MultiEdit|Bash`, the
  shell-written files reached the list, the docs pane opened in the starting folder, the command that only read
  a file showed nothing, and `plan.md` showed although the shell had moved to `sub`.
- **`sed -i` makes an old file look created.** It writes a new file and renames it over the old one, so the file
  system gives `strategy.md` a new creation time. In step 1 both files therefore counted as created, and the one
  changed last, `strategy.md`, went last: following would end on the old file, not on `fact-check.md`. A script
  that rewrites a file in place, as in the `yigehenren` command, keeps the creation time, and there the new file
  does go last (the unit test `a_shell_command_shows_the_markdown_it_changed_the_new_file_last`).
- **That mix is rare:** 4 of the 165 commands that redirect into a Markdown file also edit another one with
  `sed -i` or `perl -i` (2.4%). To be exact, `tos hook` would have to know which named files existed before the
  command, which needs a second hook before each `Bash` call (`PreToolUse`). Not built.
