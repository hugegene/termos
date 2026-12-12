# How often a typed word matches file paths in the docs pane

## Question

In the docs pane, `/` over an open file lists, in this order:
1. files whose path has the typed letters in order;
2. then files whose title has the words;
3. then the open file, if its text has them;
4. then other files whose text has them.

`Enter` opens the first. So `/word` `Enter` stays in the open file only when no path or title matches the word. How often is that, for ordinary words? Whether `/` over an open file should find in that file instead depends on it.

## Method

Commit `a97cd74` (tos 0.4.14), Linux 6.8, Python 3. `git ls-files '*.md'` stands in for the pane's list of this repository's Markdown files; the pane's own list is close to it. A path matches when the word's letters, spaces included, appear in it in order with case ignored. That's what `finder_core::filter_names` does.

```sh
git ls-files '*.md' > md.txt
python3 -I - md.txt <<'EOF'
import sys
labels=[l.strip() for l in open(sys.argv[1])]
def sub(name,q):
    it=iter(name.lower()); return all(c in it for c in q.lower())
for w in ["osc 52","clipboard","highlight","search","needle","scroll","wrap","finder","the","copy mode","keys"]:
    print(f"{w!r}: {sum(sub(l,w) for l in labels)} paths match letters in order")
EOF
```

## Results

192 files.

```
'osc 52': 0 paths match letters in order
'clipboard': 0 paths match letters in order
'highlight': 0 paths match letters in order
'search': 3 paths match letters in order
'needle': 3 paths match letters in order
'scroll': 11 paths match letters in order
'wrap': 1 paths match letters in order
'finder': 30 paths match letters in order
'the': 10 paths match letters in order
'copy mode': 0 paths match letters in order
'keys': 9 paths match letters in order
```

## Conclusions

- **Short words often match paths.** 7 of the 11 words match at least one path, so for those `/word` `Enter` opens another file, not the open one. Titles weren't counted; they only add matches.
- **The tests didn't catch it.** The tests used "clipboard" and "osc 52", which match no path.
- **The workaround breaks too.** Pressing `↓` to the open file's line, then `Enter`, finds in it. But if the open file's own path or title matches the word, it's listed as a name or title match, and it opens without highlights.
- **Still unknown:** the same counts for the user's other folders. This is an **estimate** that they're similar.
