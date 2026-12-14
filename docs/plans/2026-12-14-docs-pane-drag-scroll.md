# Dragging a selection to the docs pane's edge scrolls it

## Decision

In the docs pane (`tos docs`), a mouse selection dragged to the open file's **last row**, or anywhere below it,
scrolls the file down. A selection dragged onto the **title or header row** above the text, or above the pane,
scrolls it up. **It keeps scrolling while the button stays down there**, one line every 50 ms (an **estimate**, to
tune), and the selection's end follows. It stops when the pointer moves back into the text, when the button
comes up (which copies, as now) or when the file's end or top is reached.

Only the docs viewer (`crates/tos/src/docsview.rs`) changes. The server keeps clamping the rows it forwards, as
real terminals do.

## Why: what happens today

Found by reading the code at `0e29ad0` (tos 0.4.15), not by running it.

```
 outer terminal ──1. SGR drag, row 40──▶ tos client ──2. InputEvent──▶ tos server ──3. SGR drag, row 37──▶ tos docs
 (pointer on the                                                       Drag::Forward                  (docs pane's
  status bar row)                                                      clamps to the pane             program)
```

1. The user drags from a line in the open file down past the docs pane, onto the status bar.
2. The client passes the drag to the server.
3. The server forwards it to the docs pane's program, with the row clamped to the pane's last row
   (`server/mod.rs`, `Drag::Forward`: `ev.row.clamp(rect.y, rect.y + rect.height - 1)`).
4. The docs viewer scrolls down only for a row *below* its text (`docsview.rs`, `mouse_inner`:
   `m.row >= self.body_area.bottom()`). But an open file's text runs to the pane's last row (`draw_open`), so a
   clamped row is never below it. Nothing scrolls, and the selection stops at the last line on screen.

Dragging up does scroll, because the title and header rows sit above the text. But it scrolls one line per mouse
event, and a terminal sends a drag event only when the pointer moves to another cell. So holding still above the
text stops the scrolling too.

## Example: selecting from line 10 to line 60 of a 100-line plan

The pane is 30 rows: the title, the file's header, and 28 rows of text (rows 2 to 29). Lines 0 to 27 show.

1. Press on line 10 (row 12) and drag down to row 29, the last row. The viewer scrolls one line at once: lines
   1 to 28 show, and the selection ends on line 28.
2. Keep the button down there, even with the pointer still or on the status bar. Every 50 ms the viewer scrolls
   one more line and moves the selection's end to the last line on screen.
3. After about 1.6 s (32 more lines), line 60 is on the last row. Move the pointer up into the text: the
   scrolling stops, and the selection's end follows the pointer as before.
4. Let go: the selection, lines 10 to 60, is copied (OSC 52), and the title says `Ctrl+c copy · Esc clear`.

## Options considered

| Option | For | Against |
|---|---|---|
| The server forwards rows below the pane unclamped | The viewer could keep its last row for text | Real terminals clamp; other programs in panes (vim, htop) may not expect a row past their screen; and a pointer held still still stops it |
| **The viewer counts its last row as the edge, and scrolls on a timer while held there** (chosen) | Works with clamped rows; scrolls with the pointer still; what tmux's copy mode does | Holding on the last row to end a selection there scrolls past it; move up one row to stop |
| Leave a blank row below the text as the edge | The last line of text can be selected without scrolling | Costs a row of text in every open file |

## Steps

1. **`docsview.rs`:**
   - A new `edge` field: while a mouse selection is dragged at the top or bottom edge, where the pointer is, which
     way it scrolls, and when it next scrolls.
   - `drag_to(col, row, now)`: the drag handler. On the last body row or below, or above the body, it scrolls one
     line if due (at once on reaching the edge, then every 50 ms) and moves the selection's end. Elsewhere it
     clears `edge`. When the file can't scroll further that way, `edge` clears, so the timer stops.
   - `edge_due()` and `edge_tick(now)`: the run loop waits with `recv_timeout` until the next scroll is due, then
     calls `edge_tick`, which drags to the same spot again.
   - Any mouse event but a drag clears `edge`, and it does nothing once the selection is no longer being made
     with the mouse (`Esc`, or the file changing).
2. **Tests:**
   - Unit, in `docsview.rs`: a drag to the last row scrolls one line; held there, ticks scroll on and the copied
     text runs past the first screen; a tick before it's due does nothing; moving back into the text stops it; a
     drag onto the header scrolls up and stops at the top.
   - End to end, `drag_held_below_the_docs_pane_scrolls_it`: one drag event onto the status bar, then nothing
     until line 30 of 60 is on screen; the copy runs from line 1 past line 30.
3. **Docs:** the docs pane's copying section of `docs/cli.md`. The README doesn't go into it.

## Changes

- **2026-12-14, while building it:** the end-to-end test fails on the viewer before this change (waiting 10 s
  for line 30, which never scrolls into view) and passes after it.
