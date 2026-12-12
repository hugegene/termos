//! Finding text in the lines a preview draws, in the finder's preview and in the docs pane's open file: `/` types
//! it, every match is highlighted, and `n` and `N` go to the next and previous one.
//! Plan: docs/plans/2026-12-12-find-in-preview-and-docs.md.
//!
//! A match is found in the lines as drawn: Markdown is wrapped at the pane's width, so a phrase that wraps onto the
//! next line isn't found. Columns are display columns counted from the first column after the gutter (a code file's
//! line numbers, which aren't searched), as in `select.rs`.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthChar;

/// Lines kept above a match that is scrolled to, for context.
pub const ABOVE: usize = 2;

/// A match: display columns `from..to` of line `line`, counted after the gutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub line: usize,
    pub from: usize,
    pub to: usize,
}

/// What `/` found: the typed text, its matches in order, and the one `n` and `N` reached last.
#[derive(Debug, Clone, Default)]
pub struct Find {
    query: String,
    hits: Vec<Hit>,
    current: Option<usize>,
}

impl Find {
    /// The matches of `query` in `lines`, none of them current yet.
    pub fn new(query: &str, lines: &[Line], gutter: usize) -> Find {
        Find { query: query.to_owned(), hits: hits(lines, gutter, query), current: None }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn is_empty(&self) -> bool {
        self.hits.is_empty()
    }

    pub fn current(&self) -> Option<Hit> {
        self.current.map(|c| self.hits[c])
    }

    /// Finds again in `lines`, which changed or were drawn at another width. The current match becomes the first
    /// one on or after its line, else the last.
    pub fn refresh(&mut self, lines: &[Line], gutter: usize) {
        let line = self.current().map(|h| h.line);
        self.hits = hits(lines, gutter, &self.query);
        self.current = match line {
            Some(_) if self.hits.is_empty() => None,
            Some(l) => Some(self.hits.iter().position(|h| h.line >= l).unwrap_or(self.hits.len() - 1)),
            None => None,
        };
    }

    /// `n` lines were added above the lines (a PDF's earlier pages): the matches move down with them.
    pub fn shift(&mut self, n: usize) {
        for h in &mut self.hits {
            h.line += n;
        }
    }

    /// Makes the first match on or after `line` current, or the first of all past the end, and returns its line.
    pub fn first_from(&mut self, line: usize) -> Option<usize> {
        let i = self.hits.iter().position(|h| h.line >= line).or((!self.hits.is_empty()).then_some(0))?;
        self.current = Some(i);
        Some(self.hits[i].line)
    }

    /// `n` (`forward`) or `N`: the next or previous match, going round at the ends. With none current yet, the
    /// first on or after `top`, the screen's first line, or the last above it. Returns its line.
    pub fn step(&mut self, forward: bool, top: usize) -> Option<usize> {
        let n = self.hits.len();
        if n == 0 {
            return None;
        }
        let i = match self.current {
            Some(c) if forward => (c + 1) % n,
            Some(c) => (c + n - 1) % n,
            None if forward => self.hits.iter().position(|h| h.line >= top).unwrap_or(0),
            None => self.hits.iter().rposition(|h| h.line < top).unwrap_or(n - 1),
        };
        self.current = Some(i);
        Some(self.hits[i].line)
    }

    /// Where `n` and `N` have got to: "match 2 of 3", "3 matches" before either, or "no match".
    pub fn place(&self) -> String {
        match (self.current, self.hits.len()) {
            (_, 0) => "no match".to_owned(),
            (Some(c), n) => format!("match {} of {n}", c + 1),
            (None, 1) => "1 match".to_owned(),
            (None, n) => format!("{n} matches"),
        }
    }

    /// Colours the matches on screen: the lines from `top` drawn from `body.y`, each starting at column `x` (after
    /// the padding). Drawn after the text and before a selection, so a selection shows over them.
    pub fn draw(&self, buf: &mut Buffer, top: usize, gutter: usize, x: u16, body: Rect) {
        let match_style = Style::default().fg(Color::Black).bg(Color::Yellow);
        let current_style = Style::default().fg(Color::Black).bg(Color::Indexed(208));
        let end = top + usize::from(body.height);
        let first = self.hits.partition_point(|h| h.line < top);
        for (k, h) in self.hits.iter().enumerate().skip(first).take_while(|(_, h)| h.line < end) {
            let left = usize::from(x) + gutter + h.from;
            let right = (usize::from(x) + gutter + h.to).min(usize::from(body.right()));
            if left >= right {
                continue;
            }
            let y = body.y + (h.line - top) as u16;
            let style = if self.current == Some(k) { current_style } else { match_style };
            buf.set_style(Rect::new(left as u16, y, (right - left) as u16, 1), style);
        }
    }
}

/// The scroll position that shows `line` in a view of `rows` rows of `len` lines: `top` if the line is on screen
/// already, else with `ABOVE` lines above it.
pub fn reveal(line: usize, top: usize, rows: usize, len: usize) -> usize {
    let max = len.saturating_sub(rows);
    if line >= top && line < top + rows {
        return top.min(max);
    }
    line.saturating_sub(ABOVE).min(max)
}

/// The matches of `query` in `lines`, case ignored, in order: the typed text as it is, or if it never appears and
/// has several words, each word on its own.
pub fn hits(lines: &[Line], gutter: usize, query: &str) -> Vec<Hit> {
    let lowered = query.to_lowercase();
    let words: Vec<&str> = lowered.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let texts: Vec<Lowered> = lines.iter().map(|l| Lowered::of(l, gutter)).collect();
    let phrase = words.join(" ");
    let found = find_all(&texts, &[phrase.as_str()]);
    if !found.is_empty() || words.len() == 1 {
        return found;
    }
    find_all(&texts, &words)
}

/// Each needle's matches in each line, in order, without overlaps.
fn find_all(texts: &[Lowered], needles: &[&str]) -> Vec<Hit> {
    let mut out = Vec::new();
    for (line, t) in texts.iter().enumerate() {
        let start = out.len();
        for needle in needles {
            for (b, m) in t.text.match_indices(needle) {
                out.push(Hit { line, from: t.column_of(b).0, to: t.column_of(b + m.len() - 1).1 });
            }
        }
        // In order along the line, the longest first where two start together; then any that overlap one kept
        // already are left out.
        let mut found = out.split_off(start);
        found.sort_by_key(|h| (h.from, std::cmp::Reverse(h.to)));
        let mut end: Option<usize> = None;
        for h in found {
            if end.is_none_or(|e| h.from >= e) {
                end = Some(h.to);
                out.push(h);
            }
        }
    }
    out
}

/// A line's text lowercased, without its gutter, and the display columns each of its characters came from.
struct Lowered {
    text: String,
    /// For each character of `text`: its byte offset, and the columns of the character it came from.
    marks: Vec<(usize, usize, usize)>,
}

impl Lowered {
    fn of(line: &Line, gutter: usize) -> Lowered {
        let mut text = String::new();
        let mut marks = Vec::new();
        let mut col = 0;
        for c in line.spans.iter().flat_map(|s| s.content.chars()) {
            let w = c.width().unwrap_or(0);
            if col >= gutter {
                let from = col - gutter;
                for lc in c.to_lowercase() {
                    marks.push((text.len(), from, from + w));
                    text.push(lc);
                }
            }
            col += w;
        }
        Lowered { text, marks }
    }

    /// The columns of the character that byte `b` of `text` belongs to.
    fn column_of(&self, b: usize) -> (usize, usize) {
        let k = self.marks.partition_point(|m| m.0 <= b).saturating_sub(1);
        self.marks.get(k).map_or((0, 0), |m| (m.1, m.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::text::Span;

    fn lines(text: &[&str]) -> Vec<Line<'static>> {
        text.iter().map(|t| Line::from(t.to_string())).collect()
    }

    fn at(hits: &[Hit]) -> Vec<(usize, usize, usize)> {
        hits.iter().map(|h| (h.line, h.from, h.to)).collect()
    }

    #[test]
    fn every_match_case_ignored_in_order() {
        let l = lines(&["Search here", "no", "a search, another SEARCH"]);
        assert_eq!(at(&hits(&l, 0, "search")), [(0, 0, 6), (2, 2, 8), (2, 18, 24)]);
        assert!(hits(&l, 0, "  ").is_empty());
        assert!(hits(&l, 0, "absent").is_empty());
    }

    #[test]
    fn the_phrase_else_each_word() {
        let l = lines(&["it passes OSC 52 on", "osc then 52"]);
        // The phrase is there: only it matches, extra spaces typed or not.
        assert_eq!(at(&hits(&l, 0, "osc  52")), [(0, 10, 16)]);
        // "52 osc" never appears: each word does.
        assert_eq!(at(&hits(&l, 0, "52 osc")), [(0, 10, 13), (0, 14, 16), (1, 0, 3), (1, 9, 11)]);
    }

    #[test]
    fn a_code_files_line_numbers_are_not_searched() {
        let l = vec![
            Line::from(vec![Span::raw(" 9 │ "), Span::raw("let x = 9;")]),
            Line::from(vec![Span::raw("10 │ "), Span::raw("run(x);")]),
        ];
        assert_eq!(at(&hits(&l, 5, "9")), [(0, 8, 9)]);
        assert_eq!(at(&hits(&l, 5, "x")), [(0, 4, 5), (1, 4, 5)]);
    }

    #[test]
    fn wide_characters_count_two_columns() {
        let l = lines(&["日本語 text"]);
        assert_eq!(at(&hits(&l, 0, "本")), [(0, 2, 4)]);
        assert_eq!(at(&hits(&l, 0, "text")), [(0, 7, 11)]);
    }

    #[test]
    fn overlapping_words_count_once() {
        let l = lines(&["an ant"]);
        // "an" is also the start of "ant": the longer match is kept there.
        assert_eq!(at(&hits(&l, 0, "ant an")), [(0, 0, 2), (0, 3, 6)]);
    }

    #[test]
    fn n_and_shift_n_go_round() {
        let l = lines(&["x", "", "x", "", "x"]);
        let mut f = Find::new("x", &l, 0);
        assert_eq!(f.place(), "3 matches");
        // With none current, from the screen's top line.
        assert_eq!(f.step(true, 1), Some(2));
        assert_eq!(f.place(), "match 2 of 3");
        assert_eq!(f.step(true, 0), Some(4));
        assert_eq!(f.step(true, 0), Some(0));
        assert_eq!(f.step(false, 0), Some(4));
        let mut g = Find::new("x", &l, 0);
        assert_eq!(g.step(false, 3), Some(2));
        assert_eq!(g.first_from(5), Some(0));
        assert_eq!(Find::new("y", &l, 0).place(), "no match");
    }

    #[test]
    fn finding_again_keeps_the_current_line() {
        let mut f = Find::new("x", &lines(&["x", "x", "x"]), 0);
        f.first_from(1);
        f.refresh(&lines(&["", "", "x", "x"]), 0);
        assert_eq!(f.current().map(|h| h.line), Some(2));
        f.shift(3);
        assert_eq!(f.current().map(|h| h.line), Some(5));
        f.refresh(&lines(&["y"]), 0);
        assert_eq!(f.current(), None);
    }

    #[test]
    fn reveal_scrolls_only_when_the_line_is_off_screen() {
        assert_eq!(reveal(5, 0, 10, 100), 0);
        assert_eq!(reveal(40, 0, 10, 100), 38);
        assert_eq!(reveal(1, 20, 10, 100), 0);
        // Never past the end.
        assert_eq!(reveal(99, 0, 10, 100), 90);
    }

    #[test]
    fn the_current_match_is_orange_and_the_others_yellow() {
        let l = lines(&["zero x", "x one", "two x"]);
        let mut f = Find::new("x", &l, 0);
        f.first_from(1);
        let area = Rect::new(0, 0, 10, 2);
        let mut buf = Buffer::empty(area);
        // Line 0 is scrolled off; lines 1 and 2 are on rows 0 and 1, text from column 1.
        f.draw(&mut buf, 1, 0, 1, area);
        assert_eq!(buf[(1, 0)].bg, Color::Indexed(208));
        assert_eq!(buf[(2, 0)].bg, Color::Reset);
        assert_eq!(buf[(5, 1)].bg, Color::Yellow);
    }
}
