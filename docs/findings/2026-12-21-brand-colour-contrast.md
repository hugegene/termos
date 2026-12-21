# Finding: contrast of the brand colours from color_scheme.png

**Date:** 2026-12-21 · **Plan:** [the site rebrand](../plans/2026-12-21-site-rebrand.md)

## Question

The user asked to rebrand the Pages site with the colours of `color_scheme.png`: three wave bands on white. Which
of those colours can be text on the page, and which only fills, borders and stripes? Choosing the page's text,
link, button and terminal-box colours depends on that.

## Method

The three colours are the most common opaque pixels of the image (598×194 RGBA, Pillow, `Counter` over
`getdata()`):

```
#25b9db  16954   cyan
#fdfdfd  16406   the white background
#fcc316  15990   yellow
#4c157d  12023   purple
```

Contrast is WCAG 2.x's ratio, `(L1 + 0.05) / (L2 + 0.05)`, where `L` is relative luminance, computed by
[scripts/2026-12-21-contrast.py](scripts/2026-12-21-contrast.py) (Python 3, no packages). It reads
`foreground background note` lines on stdin: `python3 -I docs/findings/scripts/2026-12-21-contrast.py <<'EOF' …`.
The candidates other than the three brand colours are shades picked for the page.

## Results

```
#4c157d on #ffffff: 12.28:1  brand purple, as text on white
#25b9db on #ffffff:  2.32:1  brand cyan, as text on white
#fcc316 on #ffffff:  1.62:1  brand yellow, as text on white
#ffffff on #4c157d: 12.28:1  white text on a purple button
#ffffff on #25b9db:  2.32:1  white text on cyan
#1c0f2e on #fcc316: 11.20:1  dark ink on yellow
#1c0f2e on #25b9db:  7.81:1  dark ink on cyan
#0a7894 on #ffffff:  5.09:1  darkened cyan, for links
#0b6e88 on #ffffff:  5.83:1  darker cyan
#2a1a3d on #ffffff: 15.99:1  body text, purple-black ink
#5b4b6e on #ffffff:  7.85:1  subtext
#6f6282 on #ffffff:  5.61:1  muted text
#6f6282 on #f6f2fb:  5.08:1  muted text on the light card tint
#25b9db on #1c0f2e:  7.81:1  cyan on the dark install box
#fcc316 on #1c0f2e: 11.20:1  yellow on the dark install box
#ece6f5 on #1c0f2e: 14.87:1  install text on the dark box
#9a8cb0 on #1c0f2e:  5.84:1  the dollar sign, muted, on the dark box
```

## Conclusions

- **Purple** passes WCAG AA (4.5:1) as text on white, and white passes on purple. It can be headings, links and
  the main button.
- **Cyan and yellow fail as text on white**, at 2.3:1 and 1.6:1, and white text on cyan fails too. On a white
  page they can only be fills, borders and stripes, with dark ink on top (7.8:1 and 11.2:1).
- On a dark purple-black terminal box (`#1c0f2e`), cyan and yellow pass easily, so they can colour the install
  line's prompt and the **Copied** state.
- For a cyan-looking link colour on white, it has to darken to `#0a7894` (5.1:1) or darker.
- **Not checked:** colour blindness. The three colours differ strongly in lightness (purple dark, cyan middle,
  yellow light), so they should stay distinct in greyscale too, but that isn't measured.
