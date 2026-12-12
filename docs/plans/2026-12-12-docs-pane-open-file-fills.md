# The docs pane: an open file fills the pane, and `e` no longer edits

**Status:** built (2026-12-12) · **Date:** 2026-12-12 · **Related:**
[the docs pane](2026-11-17-agent-plan-pane.md), [following filters](2026-11-27-docs-pane-follow-filter.md),
[`Backspace` and search](2026-12-12-docs-pane-back-and-search.md)

## Decision

The user asked on 2026-12-12: "can we not allow e to edit the doc in doc plane? when we expand a doc can it fill
the whole plane, leaving no rows on top and below".

- **`e` no longer edits.** It becomes a letter that isn't a key, so the title line says
  `"e" isn't a key here · ⌫ back · Ctrl+t ← leaves`. Before, `e` opened the file in an editor in a new pane,
  one of the keys a reply typed into the pane by mistake could set off. To edit a file, open it from the finder,
  or run `tos edit FILE`.
- **An open file fills the pane:** the title line, the file's own header, then its text to the bottom row. No
  other file's header shows, above or below. Before, the open file took at least two thirds of the rows, and the
  headers nearest it showed around it.
  - **The title line stays:** it carries the hints and the notes, such as `dropped x.md · ⌫ brings it back`.
  - **The file's header stays:** it says which file is open (its whole path and age), and a click on it closes
    the file.
- **`Esc` on an open file goes back to the list,** with that file highlighted:
  - following's single-file filter goes, and following goes on, so the agent's next file opens alone again;
  - a filter typed after `/` stays, and a second `Esc` clears it.

  Before, `Esc` kept the file open and showed the other headers around it. With the file filling the pane, that
  would change nothing on screen.
- **The title line says how to get back** while a file is open: `Esc lists`, as in
  `/x.md · 1 of 189 · following · Esc lists` and `docs · 189 · f follows · Esc lists`.
- **Unchanged:**
  - `Enter`, or a click on the file's header, closes it.
  - `Tab` and `Shift+Tab` open the next or previous file in the list, which fills the pane in turn.
  - `j`/`k` and the other scroll keys scroll it.
  - `Backspace` goes back.
  - Typing after `/` still shows the box of matches over the open file.

No measurement: this depends only on what the current code does, read in `crates/tos/src/docsview.rs`.

## Example

In this repository, with nothing open, you highlight `docs/plans/2026-11-17-agent-plan-pane.md` and press
`Enter`, in a docs pane 18 rows high:

```
 before                                                  now
┌───────────────────────────────────────────────────┐  ┌───────────────────────────────────────────────────┐
│ docs · 189 · f follows                            │  │ docs · 189 · f follows · Esc lists                │
│▸ docs/plans/2026-11-21-preview-select-copy.md 21d │  │▾ docs/plans/2026-11-17-agent-plan-pane.md     19d │
│▸ docs/plans/2026-11-19-….md                   23d │  │  Plan: tos claude, tos codex, …                   │
│▾ docs/plans/2026-11-17-agent-plan-pane.md     19d │  │  Status: built (2026-11-21); …                    │
│  Plan: tos claude, tos codex, …                   │  │  …                                                │
│  …  (12 rows of the file: 2/3 of 17)              │  │  …  (16 rows of the file: all but its header)     │
│▸ docs/plans/2026-11-17-ctrl-b-to-programs.md  25d │  │  …                                                │
│▸ docs/findings/2026-11-17-….md                25d │  │  …                                                │
└───────────────────────────────────────────────────┘  └───────────────────────────────────────────────────┘
```

Then:
- **`Tab`** opens the next file in the list, `docs/plans/2026-11-17-ctrl-b-to-programs.md`, filling the pane.
- **`Esc`** goes back to the list with that file highlighted.
- **`Backspace`** would instead go back to the file before it.

## Options considered

- **Keep one header above and one below,** for context. The user asked for none.
- **Hide the file's own header too,** leaving the title line and the text. The header is what a click closes, and
  the only place the whole path and the file's age show when there's no filter.
- **Keep `Esc` as it was.** With the file filling the pane, `Esc` after following would only change the title
  line, and the list would be out of reach except by `Enter`.
- **Ask before `e` opens an editor,** rather than removing it. The user asked for it gone; the finder edits files.

**Built as planned, plus one detail:** in the list by folder, `Esc` unfolds the open file's folder, so the file
you go back from stays highlighted where you can see it.

## Steps

1. `crates/tos/src/docsview.rs`:
   - drop `e` and `Outcome::Edit`;
   - draw an open file over the whole pane below its header;
   - `Esc` on an open file goes back to the list;
   - add `Esc lists` to the title line while a file is open.
2. Update the unit tests that clicked or checked headers beside an open file, and add one for the whole pane and
   `Esc`. Check the end-to-end tests in `crates/tos/tests/e2e.rs`.
3. `docs/cli.md`: the keys, `Esc`, and the open file filling the pane.
