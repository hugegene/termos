//! The docs pane's `/` beyond paths: each file's title (its first `# ` heading) and its text. The lister reads the
//! titles; the text is searched on a thread of its own, so a large repository never holds up the keys.
//! Plan: docs/plans/2026-12-12-docs-pane-back-and-search.md.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Only this much of a file is read for its title: the first heading is near the top (an estimate).
const TITLE_BYTES: u64 = 16 * 1024;
/// Bigger files aren't searched: Markdown written to be read is far smaller (an estimate).
const TEXT_BYTES: u64 = 1 << 20;

fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The typed filter's words, lowercased: `OSC 52` is `osc` and `52`.
pub fn words(filter: &str) -> Vec<String> {
    filter.split_whitespace().map(str::to_lowercase).collect()
}

/// Whether `text` has every one of `words` (lowercased), anywhere, case ignored.
pub fn has_all(text: &str, words: &[String]) -> bool {
    let text = text.to_lowercase();
    !words.is_empty() && words.iter().all(|w| text.contains(w.as_str()))
}

/// A Markdown file's title: its first `# ` heading, outside front matter and code blocks, without the `` ` `` and
/// `*` of inline code and emphasis.
pub fn title_of(text: &str) -> Option<String> {
    let mut lines = text.lines().peekable();
    // Front matter: `---` on the first line, to the next `---` or `...`.
    if lines.peek().is_some_and(|l| l.trim_end() == "---") {
        lines.next();
        for l in lines.by_ref() {
            if matches!(l.trim_end(), "---" | "...") {
                break;
            }
        }
    }
    let mut fence: Option<&str> = None;
    for line in lines {
        let t = line.trim_start();
        if let Some(f) = fence {
            if t.starts_with(f) {
                fence = None;
            }
            continue;
        }
        if let Some(f) = ["```", "~~~"].into_iter().find(|f| t.starts_with(f)) {
            fence = Some(f);
            continue;
        }
        if line.len() - t.len() < 4
            && let Some(h) = t.strip_prefix("# ")
        {
            let h: String = h.trim().trim_end_matches('#').trim().chars().filter(|&c| c != '`' && c != '*').collect();
            if !h.is_empty() {
                return Some(h);
            }
        }
    }
    None
}

/// The file's title, from its first `TITLE_BYTES`.
pub fn title(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(TITLE_BYTES).read_to_end(&mut bytes).ok()?;
    title_of(&String::from_utf8_lossy(&bytes))
}

/// Files' titles, each read again only when the file changed.
#[derive(Default)]
pub struct Titles {
    cache: HashMap<PathBuf, (Option<SystemTime>, Option<String>)>,
}

impl Titles {
    /// The titles of those of `files` that have one.
    pub fn of(&mut self, files: &[PathBuf]) -> HashMap<PathBuf, String> {
        let mut out = HashMap::new();
        let mut cache = HashMap::with_capacity(files.len());
        for f in files {
            let m = mtime(f);
            let t = match self.cache.remove(f) {
                Some((was, t)) if was == m => t,
                _ => title(f),
            };
            if let Some(t) = &t {
                out.insert(f.clone(), t.clone());
            }
            cache.insert(f.clone(), (m, t));
        }
        // Files that left the list are forgotten.
        self.cache = cache;
        out
    }
}

/// A search of the files' text, for the filter typed after `/`.
#[derive(Debug)]
pub struct Query {
    pub filter: String,
    pub files: Vec<PathBuf>,
}

/// A file whose text has every word of the filter, and the first line with the most of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub path: PathBuf,
    pub line: String,
}

/// Files' text, each read again only when the file changed: (modification time, the text, the text lowercased).
#[derive(Default)]
pub struct Texts {
    cache: HashMap<PathBuf, (Option<SystemTime>, String, String)>,
}

impl Texts {
    /// The files of `q` whose text has every word of its filter, in `q`'s order.
    pub fn search(&mut self, q: &Query) -> Vec<Hit> {
        let words = words(&q.filter);
        if words.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for path in &q.files {
            let m = mtime(path);
            let fresh = matches!(self.cache.get(path), Some((was, _, _)) if *was == m);
            if !fresh {
                let small = fs::metadata(path).is_ok_and(|md| md.len() <= TEXT_BYTES);
                let Some(text) = small.then(|| fs::read(path).ok()).flatten() else {
                    self.cache.remove(path);
                    continue;
                };
                let text = String::from_utf8_lossy(&text).into_owned();
                let lower = text.to_lowercase();
                self.cache.insert(path.clone(), (m, text, lower));
            }
            let (_, text, lower) = &self.cache[path];
            if words.iter().all(|w| lower.contains(w.as_str())) {
                hits.push(Hit { path: path.clone(), line: best_line(text, &words) });
            }
        }
        if self.cache.len() > q.files.len() {
            let keep: std::collections::HashSet<&PathBuf> = q.files.iter().collect();
            self.cache.retain(|p, _| keep.contains(p));
        }
        hits
    }
}

/// The first line of `text` with the most of `words`, as plain text.
fn best_line(text: &str, words: &[String]) -> String {
    let mut best = (0, "");
    for line in text.lines() {
        let lower = line.to_lowercase();
        let n = words.iter().filter(|w| lower.contains(w.as_str())).count();
        if n > best.0 {
            best = (n, line);
            if n == words.len() {
                break;
            }
        }
    }
    plain(best.1)
}

/// A line of Markdown without its markup: no heading, quote or list marks in front, and no `` ` `` or `*`.
fn plain(line: &str) -> String {
    let mut t = line.trim();
    loop {
        let digits = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let rest = match t.as_bytes().get(digits) {
            Some(b'.' | b')') if digits > 0 => &t[digits + 1..],
            _ => t.trim_start_matches(['#', '>', '-', '+']),
        };
        let rest = rest.strip_prefix("* ").unwrap_or(rest).trim_start();
        if rest.len() == t.len() {
            break;
        }
        t = rest;
    }
    t.chars().filter(|&c| c != '`' && c != '*').collect()
}

/// `line`, cut to `width` columns around the first of `words` in it: `…copies with OSC 52, which tos…`.
pub fn snippet(line: &str, words: &[String], width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    if line.width() <= width {
        return line.to_owned();
    }
    let chars: Vec<char> = line.chars().collect();
    let lower: Vec<char> = line.to_lowercase().chars().collect();
    // Where the first word starts, in characters (lowercasing can change the count; then from the start).
    let at = (lower.len() == chars.len())
        .then(|| {
            let lower: String = lower.iter().collect();
            words.iter().filter_map(|w| lower.find(w.as_str())).min().map(|b| lower[..b].chars().count())
        })
        .flatten()
        .unwrap_or(0);
    let start = at.saturating_sub(width / 4);
    let mut out = String::new();
    let mut used = 0;
    if start > 0 {
        out.push('…');
        used += 1;
    }
    for &c in &chars[start..] {
        let w = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        if used + w + 1 > width {
            out.push('…');
            return out;
        }
        used += w;
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_the_first_heading() {
        assert_eq!(title_of("# Selecting and copying text\n\nbody").as_deref(), Some("Selecting and copying text"));
        assert_eq!(
            title_of("intro\n\n## Sub\n# Plan: `tos claude` **now** #\n").as_deref(),
            Some("Plan: tos claude now")
        );
        // Front matter and code blocks don't count, nor `#` without a space.
        assert_eq!(title_of("---\ntitle: x\n---\n```sh\n# a comment\n```\n#tag\n# Real\n").as_deref(), Some("Real"));
        assert_eq!(title_of("no heading\n"), None);
    }

    #[test]
    fn text_has_every_word_and_the_best_line_shows() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.md");
        let b = dir.path().join("b.md");
        fs::write(&a, "# Copying\n\nIt copies with OSC 52.\nThe clipboard gets it, with OSC 52 too.\n").unwrap();
        fs::write(&b, "# Other\n\n- Only the **clipboard** (`OSC`).\n").unwrap();
        let mut texts = Texts::default();
        let q = |filter: &str| Query { filter: filter.into(), files: vec![a.clone(), b.clone()] };
        let hits = texts.search(&q("CLIPBOARD"));
        assert_eq!(
            hits.iter().map(|h| h.line.as_str()).collect::<Vec<_>>(),
            ["The clipboard gets it, with OSC 52 too.", "Only the clipboard (OSC)."]
        );
        // Every word, in any order: only a.md, on the line with both.
        let hits = texts.search(&q("52 clipboard"));
        assert_eq!(hits, [Hit { path: a.clone(), line: "The clipboard gets it, with OSC 52 too.".into() }]);
        // Read again when the file changes.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&b, "# Other\n\nclipboard and 52\n").unwrap();
        assert_eq!(texts.search(&q("52 clipboard")).len(), 2);
    }

    #[test]
    fn lines_show_without_markup() {
        assert_eq!(plain("  - **You type `/clipboard`.** Today"), "You type /clipboard. Today");
        assert_eq!(plain("12. ## > step"), "step");
        assert_eq!(plain("* item"), "item");
        assert_eq!(plain("2026-12-12 was a day"), "2026-12-12 was a day");
    }

    #[test]
    fn snippets_cut_around_the_word() {
        let w = words("clipboard");
        assert_eq!(snippet("short line", &w, 20), "short line");
        let line = "Selecting stops following. The pane copies with OSC 52, which tos passes to your clipboard";
        let s = snippet(line, &w, 30);
        assert!(s.starts_with('…') && s.contains("clipboard"), "{s}");
        assert!(unicode_width::UnicodeWidthStr::width(s.as_str()) <= 30, "{s}");
    }
}
