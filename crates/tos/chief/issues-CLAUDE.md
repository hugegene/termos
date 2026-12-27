# The issue queue

This folder is the issue queue of `tos chief`. Each issue is one Markdown file, and the folder a file is in is
its state:

- `todo/`: waiting. The first file by name is solved next.
- `doing/`: being solved now, by another Claude in a tab of its own. At most one file.
- `done/`: its tab was closed. The file ends with a `## Result` section saying what was changed.

`tos chief`'s poller moves the files. It starts the next issue when `doing/` is empty.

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
- **The body** is everything the other Claude needs, because this file is all it is given: what is wrong or
  wanted, how to tell that it is done, and anything I said about how to do it. Don't add requirements I didn't
  state.
- **One task, one file.** If I describe several, write several.

## When I ask about the queue

- **What is open or waiting:** `tos chief ls`, or list `todo/`, `doing/` and `done/`.
- **Do this one first:** rename its file in `todo/` so that it sorts first, for example with `0-` in front.
- **Cancel one:** delete its file from `todo/`.
- **Do one again:** move its file from `done/` back to `todo/`, and add to the file what is still missing.
- **Leave `doing/` alone.** The poller moves a file out of it when its tab closes.
