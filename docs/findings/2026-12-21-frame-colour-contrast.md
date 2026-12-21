# Finding: the brand colours as tos's frame lines, on dark and light terminals

**Date:** 2026-12-21 · **Plan:** [the frame colours](../plans/2026-12-21-frame-colours.md)

## Question

The user asked for the box lines tos draws (pane frames and separators) in the brand colours of `color_scheme.png`:
purple `#4c157d`, cyan `#25b9db`, yellow `#fcc316`. Today they're ANSI colours (green, yellow, dark grey and
the default foreground), which follow the terminal's theme. Fixed 24-bit colours don't, and tos doesn't know the
terminal's background (nothing in `crates/tos/src/client.rs` asks for it with OSC 11). So which colours stay
visible on both dark and light terminals? Which colour goes on focused frames, frames during a mode and
unfocused lines depends on that.

## Method

[scripts/2026-12-21-contrast.py](scripts/2026-12-21-contrast.py) (WCAG 2.x contrast ratio) for each line colour on
the default backgrounds of common terminal themes:
- **Dark:** black `#000000`, Catppuccin Mocha `#1e1e2e` (the demo's Ghostty), One Dark `#282c34`, Solarized dark
  `#002b36`, GNOME Terminal's dark `#171421`
- **Light:** white `#ffffff` (macOS Terminal's Basic), Catppuccin Latte `#eff1f5`, Solarized light `#fdf6e3`

The tints are the brand purple lightened in steps. For lines, the usual minimum is 3:1 (WCAG 1.4.11, non-text
contrast).

## Results

```
                    black    Mocha  OneDark  SolDark    GNOME    white    Latte SolLight
cyan #25b9db         9.04     7.06     6.03     6.46     7.80     2.32     2.05     2.15
yellow #fcc316      12.96    10.12     8.64     9.26    11.18     1.62     1.43     1.50
purple #4c157d       1.71     1.34     1.14     1.22     1.48    12.28    10.86    11.38
tint #7a45b8         3.37     2.63     2.25     2.41     2.91     6.23     5.51     5.78
tint #8e5cd0         4.59     3.59     3.06     3.28     3.96     4.57     4.04     4.24
tint #9d6fe0         5.78     4.52     3.86     4.13     4.99     3.63     3.21     3.37
tint #a982e6         7.02     5.48     4.68     5.02     6.06     2.99     2.64     2.77
```

## Conclusions

- **The brand purple itself can't be a line colour.** On dark terminals it's 1.1 to 1.7:1, close to invisible.
- **`#8e5cd0`**, the brand purple lightened, is the only candidate at 3:1 or more on all eight backgrounds, from
  3.06 (One Dark) to 4.59 (black). It can be the colour of every line that isn't the focused one.
- **Cyan and yellow** are strong on dark terminals, at 6.0 to 13.0:1, so they can mark the focused frame, and
  the focused frame during a mode, as green and yellow do now.
- **On light terminals, cyan (2.1 to 2.3:1) and yellow (1.4 to 1.6:1) are weak**, and lighter than the purple
  lines around them. The focused frame is still marked by its bold title, but its lines stand out less than
  today. Fixing that would mean asking the terminal for its background (OSC 11) and choosing colours from the
  answer. That isn't done here.
- **Not measured:** how the colours look in a terminal without 24-bit colour. tos already sends 24-bit colours
  for syntax highlighting and `set-pane-color`, so this adds no new requirement.
