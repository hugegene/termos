# Typing /clear into a Claude Code tab from a hook, and reading its input box

**Date:** 2026-12-30 · **For:** [tabs where issues are written clear themselves](../plans/2026-12-30-clear-issue-writing-tabs.md)

## Question

Can a hook clear Claude Code's conversation from outside, and can it tell first that nothing is typed in the input box?

## Method

Claude Code 2.1.358, tos 0.4.30, Linux 6.8.0-155.

1. Before the issue was written, by the Claude that wrote it: a `Stop` hook in a throwaway tos session started a
   detached `tos -s $TOS_SESSION action write-chars -p $TOS_PANE_ID --enter /clear` 2 seconds later. Copied here
   from the issue, not run again.
2. For the plan: `tos action dump-screen -p PANE --ansi | tail -12 | cat -v`, on two idle Claude tabs and a
   working one.

3. After building it: two real `tos claude --model haiku --permission-mode acceptEdits --allowedTools Bash` in a
   throwaway session and queue folder, opened with `tos action new-tab -c QUEUE -- tos claude …`, told tasks with
   `write-chars` and `send-keys Enter`. The wait was 60 seconds for the first case and 12 for the others.

## Results

1. From the issue:
   - `SessionStart` fires with `"source":"clear"`, and Claude no longer knew a word it was told before.
   - With "also please" typed and not sent, the draft was submitted as a message with `/clear` at its end.
     `UserPromptSubmit` doesn't fire for a draft.
   - Once, a message sent with `write-chars --enter` stayed unsent. The cause wasn't found. Typing, waiting 0.5
     seconds, then `send-keys Enter` worked each time.
2. The input box is the last thing between two lines of `─`. The upper one can end in the conversation's name.

   ```
   idle, with a suggestion:  ❯ ESC[0;2mclose the tabESC[0m
   working:                  ❯
   under it, working:          ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt
   under it, idle:             ⏵⏵ auto mode on (shift+tab to cycle)
   ```

3. The feature with Claude Code 2.1.358:

   | Case | Result |
   |---|---|
   | Two tabs, both told an issue at once; both replies ended at 09:50:48 to 09:50:49 | 09:51:50: one cleared, the other closed |
   | One tab, issue written, left alone | cleared, and the tab stays |
   | Issue written, then "also please" typed and not sent | nothing cleared; the draft still there, unsent |
   | Issue changed, then a question sent in the wait | nothing cleared |
   | Only a question | nothing cleared |

   `tos action list-panes --json` gave `pane_command` as `tos claude --model haiku …` for these tabs, the command
   they were opened with, and not `claude --settings …`, which is what runs. The first version looked only for the
   latter, so it would never have cleared them.

## Conclusions

- A suggestion is drawn dim (style 2), so text that isn't dim is a draft.
- Text and Enter are sent separately, and Enter only when `/clear` is all there is in the box.
- The box is read correctly with `/clear` typed: Enter was sent and the conversation cleared, in both cases where it was typed.
- `pane_command` says what runs in a pane only where a shell started it.
- **Still unknown:** how a later Claude Code will draw its input box. If tos can't find the box, it clears nothing.
