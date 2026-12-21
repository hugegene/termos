# WCAG 2.x contrast ratio: (L1 + 0.05) / (L2 + 0.05), L = relative luminance of sRGB.
import sys
def lum(h):
    h = h.lstrip("#"); rgb = [int(h[i:i+2], 16) / 255 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
def ratio(a, b):
    la, lb = sorted([lum(a), lum(b)], reverse=True); return (la + 0.05) / (lb + 0.05)
pairs = [l.split() for l in sys.stdin if l.strip() and not l.startswith("//")]
for fg, bg, *note in pairs:
    print(f"{fg} on {bg}: {ratio(fg, bg):5.2f}:1  {' '.join(note)}")
