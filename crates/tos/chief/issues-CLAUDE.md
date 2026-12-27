# The issue queue

This folder is the issue queue of `tos chief`. Each issue is one Markdown file, and the folder a file is in is
its state:

- `todo/`: waiting. The first file by name for a repository is solved next, after the issues its `depends:`
  line names.
- `doing/`: being solved now, by another Claude in a tab of its own. At most one file for each
  repository (the folder on the file's `repo:` line).
- `done/`: its tab was closed. The file ends with a `## Result` section saying what was changed, if the Claude
  that solved it got that far.

`tos chief`'s poller moves the files. Issues for different repositories are solved at the same
time. An issue starts when no other issue for its repository is in `doing/`.

## When I describe a task

Write one file in `todo/`. Don't solve the task yourself: a fresh Claude will, started in the task's own folder.

- **Name:** `YYYY-MM-DD-HHMM-<repository>-<a few words>.md`, with the time now (`date +%Y-%m-%d-%H%M`), so that
  names sort by time. Lower-case letters, digits and `-` only.
- **Top of the file:** the folder Claude should start in, between two `---` lines, then a `# ` heading:

  ```markdown
  ---
  repo: ~/src/widgets
  ---
  # The export button does nothing

  Clicking Export on the reports page does nothing. It should download the table as a CSV file.
  ```

- **`repo:`** must be a folder that exists. If I name a repository without its folder, look for it (`ls ~`),
  and ask me when it isn't clear which one I mean.
- **`depends:`** goes under `repo:` only when I say that this task needs another one done first, or when it
  plainly can't be done before another task in the queue. It holds the other issue's whole file name; several
  are separated by commas:

  ```markdown
  ---
  repo: ~/src/widgets
  depends: 2026-12-27-1501-widgets-add-export-endpoint.md
  ---
  # Add the export button
  ```

  - The poller, a plain script, reads this line and starts the named issue first, whatever the file names'
    order. This issue starts once the named file is in `done/` and has a `## Result` section.
  - Copy the name from `ls todo doing done`. A name that is in none of them, or two issues that name each
    other, keep this issue waiting in `todo/`, and the poller tells me why.
  - When I describe several tasks at once and one needs another, write the needed one first, so that you know
    its file name.
- **The body** is everything the other Claude needs, because this file is all it is given: what is wrong or
  wanted, how to tell that it is done, and anything I said about how to do it. Don't add requirements I didn't
  state.
- **One task, one file.** If I describe several, write several.

## When I ask about the queue

- **What is open or waiting:** `tos chief ls`, or list `todo/`, `doing/` and `done/`. `tos chief ls` also says
  which issue waits for which (`after …`), and why one can't start (`skipped: …`).
- **Do this one first:** rename its file in `todo/` so that it sorts first, for example with `0-` in front. Then
  change the name on any `depends:` line that names it.
- **Cancel one:** delete its file from `todo/`.
- **Do one again:** move its file from `done/` back to `todo/`, and add to the file what is still missing.
- **Leave `doing/` alone.** The poller moves a file out of it when its tab closes.
