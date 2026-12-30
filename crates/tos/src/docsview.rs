//! `tos docs --list FILE`: the docs pane's program. It follows the list that the server appends to (one JSON
//! line per Markdown file an agent wrote, `server/docs_pane.rs`) and shows the files as an accordion: a header
//! line per file, and one file open below its header, drawn with the finder's Markdown renderer. With the agent's
//! files come the other Markdown files of the git repository the pane starts in (or of its folder, outside a
//! repository), listed again by a thread of their own. The list is sorted by folder, then by last modified;
//! in `tos chief`'s issue queue the folders go `todo`, `doing`, `done`.
//! Text in the open file is selected and copied as in the finder's preview, with the same code (`select.rs`);
//! being a program, it copies by writing OSC 52, which `tos` passes on to the clipboard.
//! In the list, `/` filters the headers by path, with the finder's matching, and by title and text (`search.rs`).
//! With a file open, `/` finds a word in it, as in the finder's preview: every match is highlighted, and `n` and
//! `N` go through them (`find.rs`, shared with the preview); a file opened from a match in its text starts so.
//! While following, the file the agent wrote last shows alone, as if filtered for it. `Backspace` goes back to
//! what showed before, and `t` folds each folder into one line.
//! Plans: docs/plans/2026-11-17-agent-plan-pane.md, docs/plans/2026-11-21-preview-select-copy.md,
//! docs/plans/2026-11-23-docs-pane-filter.md, docs/plans/2026-11-27-docs-pane-follow-filter.md,
//! docs/plans/2026-12-12-docs-pane-back-and-search.md, docs/plans/2026-12-12-find-in-preview-and-docs.md,
//! docs/plans/2026-12-14-docs-pane-drag-scroll.md, docs/plans/2026-12-29-docs-pane-sorted-by-folder.md,
//! docs/plans/2026-12-30-docs-pane-issue-queue-order.md.

mod search;

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsStr;
use std::io::{self, Stdout};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, thread};

use anyhow::Context;
use crossterm::event::{
    self as ct, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
    MouseButton, MouseEvent, MouseEventKind,
};
use crossterm::{cursor, execute, terminal};
use notify::{RecursiveMode, Watcher};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use crate::server::finder::find::{self, Find};
use crate::server::finder::select::{self, Making, Selection};
use crate::server::finder::view::markdown;
use crate::{agents, paths};

/// The folder is listed again at least this often, and no sooner than this after the last time (estimates).
const RELIST_EVERY: Duration = Duration::from_secs(20);
const RELIST_GAP: Duration = Duration::from_secs(2);
/// Outside a git repository, the walk goes this many folders deep, and stops after this many folders or files
/// (estimates): enough for a project, cheap in `~`.
const WALK_DEPTH: usize = 3;
const WALK_DIRS: usize = 1000;
const WALK_FILES: usize = 1000;
/// The listed files' folders are watched, up to this many folders (an estimate), so that a change re-sorts the list
/// at once. Not on macOS, where adding each folder restarts the watcher's event stream: there, the next listing
/// notices the change.
const WATCH_DIRS: usize = if cfg!(target_os = "macos") { 0 } else { 200 };
/// How many steps `Backspace` can go back (an estimate).
const HISTORY: usize = 50;
/// The text is searched once the filter is this long: shorter, nearly every file has it.
const TEXT_MIN: usize = 2;
/// A selection held at the open file's top or bottom edge scrolls it one line this often (an estimate).
const EDGE_SCROLL_EVERY: Duration = Duration::from_millis(50);
/// The letters that are keys, for the note on those that aren't.
const KEYS: &str = "qvVjkgGfxtynN/ ";

/// One file in the list.
#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    /// The path as shown: relative to the repository (or the agent's folder), else under `~`.
    pub label: String,
    /// When the agent last wrote it (seconds since 1970, from the list); for the folder's other files, when
    /// they last changed as they were listed.
    pub written: f64,
    /// When the file was last modified, which the list is sorted by within a folder.
    pub modified: Option<SystemTime>,
    /// The file's modification time when it was last on screen, open, or when it was listed.
    pub seen: Option<SystemTime>,
    /// The agent wrote it, rather than it being one of the folder's other files.
    pub by_agent: bool,
}

/// What a key or click asks the program to do beyond redrawing.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Redraw,
    Quit,
    /// Text for the clipboard.
    Copy(String),
}

/// A selection in the open file, and which file and version of it: it clears when either changes.
struct Selected {
    sel: Selection,
    path: PathBuf,
    mtime: Option<SystemTime>,
}

/// What the pane showed: `Backspace` goes back to it, and `Esc` after `/` brings it back.
#[derive(Debug, Default, Clone)]
struct Step {
    open: Option<PathBuf>,
    filter: String,
    pin: Option<PathBuf>,
    following: bool,
    /// The open file's scroll position.
    scroll: usize,
    /// A file `x` dropped from what showed: going back puts it back.
    dropped: Option<Entry>,
}

impl Step {
    /// The same file open and the same headers showing.
    fn same(&self, other: &Step) -> bool {
        self.open == other.open && self.filter == other.filter && self.pin == other.pin
    }
}

/// A mouse selection dragged to the open file's top or bottom edge: where the pointer is, which way the file
/// scrolls (-1 up, 1 down), and when it scrolls next.
#[derive(Debug, Clone, Copy)]
struct Edge {
    col: u16,
    row: u16,
    dir: isize,
    next: Instant,
}

/// While a filter is typed after `/` in the list: what was showing before, for Esc to bring back.
#[derive(Default)]
struct Typing {
    before: Step,
}

/// The words typed after `/` in the open file, or in the list for the file that opened from them: highlighted,
/// and `n` and `N` go through them.
struct Finding {
    path: PathBuf,
    find: Find,
    /// While they're typed in the open file: what `Esc` puts back.
    typing: Option<FindTyping>,
    /// The lines they were found in: the file's modification time and the width it was drawn at. `None` until the
    /// file is drawn.
    drawn: Option<(Option<SystemTime>, usize)>,
    /// When it's next drawn, scroll to the first match from this line.
    jump: Option<usize>,
}

/// While words are typed after `/` in the open file: its scroll position when `/` was pressed, from which each
/// letter finds the first match, and whether the pane was following, which finding stops.
#[derive(Debug, Clone, Copy)]
struct FindTyping {
    top: usize,
    following: bool,
}

/// Why a file's header shows.
#[derive(Debug, Clone, PartialEq)]
enum Why {
    /// No filter; the path has the typed letters in order; or it's following's file.
    Name,
    /// The title has the typed words: the title.
    Title(String),
    /// The text has them: the first line with the most of them.
    Text(String),
}

/// A line of the list: a file's header, or in the list by folder, a folder's.
#[derive(Debug, Clone, PartialEq)]
enum Item {
    /// Entry `i`. `nested`: under its folder's header, so shown by its name alone.
    File {
        i: usize,
        why: Why,
        nested: bool,
    },
    Folder {
        name: String,
        count: usize,
        unfolded: bool,
    },
}

impl Item {
    fn file(&self) -> Option<usize> {
        match self {
            Item::File { i, .. } => Some(*i),
            Item::Folder { .. } => None,
        }
    }
}

/// A row of the list on screen.
enum Row {
    Item(Item),
    /// Under a match while typing: the title or the line of text that matched, for entry `usize`.
    Note(usize, String),
}

/// The folder a label is in: `docs/plans` for `docs/plans/x.md`, `` for `README.md`.
fn folder_of(label: &str) -> &str {
    label.rsplit_once('/').map_or("", |(d, _)| d)
}

/// The folders of `tos chief`'s issue queue, in the order they are listed.
const QUEUE: [&str; 3] = ["todo", "doing", "done"];

/// Whether `root` is an issue queue: it has the three folders that the poller makes.
fn is_queue(root: &Path) -> bool {
    QUEUE.iter().all(|state| root.join(state).is_dir())
}

/// What a label's folder is sorted by: alphabetical, with the top folder last. In an issue queue, `todo`, `doing`
/// and `done` (and folders inside them) come before the others, in that order.
fn folder_order(label: &str, queue: bool) -> (bool, usize, &str) {
    let folder = folder_of(label);
    let state = folder.split('/').next();
    let rank = if queue { QUEUE.iter().position(|q| Some(*q) == state).unwrap_or(QUEUE.len()) } else { 0 };
    (folder.is_empty(), rank, folder)
}

/// The accordion's state.
#[derive(Default)]
pub struct Docs {
    /// Sorted by folder (`folder_order`), then most recently modified first (`arrange`).
    pub entries: Vec<Entry>,
    /// The open section.
    pub open: Option<usize>,
    /// The section Tab and Enter work on.
    pub sel: usize,
    /// The file written last opens by itself.
    pub following: bool,
    /// Lines of the list already read.
    read: usize,
    /// Each file's scroll position.
    scroll: HashMap<PathBuf, usize>,
    /// Rendered files: (modification time, width, lines).
    cache: HashMap<PathBuf, (Option<SystemTime>, usize, Vec<Line<'static>>)>,
    /// From the last draw: the screen row of each header shown, for clicks.
    header_rows: Vec<(u16, usize)>,
    /// From the last draw: the open section's height on screen, and its length.
    body_rows: usize,
    body_len: usize,
    /// From the last draw: where the open section's lines are on screen, the column their text starts in, and
    /// the width they were rendered at.
    body_area: Rect,
    body_x: u16,
    body_width: usize,
    /// Text selected in the open section.
    selection: Option<Selected>,
    /// The mouse selection is held at the open section's top or bottom edge, scrolling it.
    edge: Option<Edge>,
    /// Said in the title line until the next key: why nothing was copied.
    note: Option<String>,
    /// The folder whose Markdown files are listed: the git repository the pane is in, or the pane's folder.
    root: Option<PathBuf>,
    /// `root` is an issue queue (`is_queue`), as of the last listing.
    queue: bool,
    /// Files dropped with `x`: listing the folder again doesn't bring them back, the agent writing them does.
    dropped: HashSet<PathBuf>,
    /// With nothing open, the list of headers: the first one on screen, and how many rows it had last time.
    list_top: usize,
    list_rows: usize,
    /// Typed after `/`: only the headers whose label has its letters in order show, best match first.
    filter: String,
    /// The filter is being typed: keys go to it.
    typing: Option<Typing>,
    /// The file following opened: only it shows, as if filtered for (by its whole path, not letters in order).
    pin: Option<PathBuf>,
    /// What showed before each change, newest last, for `Backspace`.
    history: Vec<Step>,
    /// The file `x` dropped while handling this key, for `history`.
    just_dropped: Option<Entry>,
    /// Each file's title, its first `# ` heading, from the lister.
    titles: HashMap<PathBuf, String>,
    /// The files whose text has the filter's words, and the line that shows; for the filter `text_for`.
    text_hits: HashMap<PathBuf, String>,
    text_for: String,
    /// The filter whose text search was last asked for; `None` asks again.
    asked: Option<String>,
    /// The words found in the open file: typed after `/` there, or the filter's, in the file that opened from it.
    find: Option<Finding>,
    /// `t`: one line per folder, each folder folded unless in `unfolded`.
    by_folder: bool,
    unfolded: HashSet<String>,
    /// In the list by folder, the highlighted folder header (rather than `sel`'s file).
    sel_folder: Option<String>,
    /// From the last draw: the screen row of each folder header, for clicks.
    folder_rows: Vec<(u16, String)>,
}

/// How a path shows: relative to `root` or else `cwd` if inside one, else with `~` for the home folder.
fn label(path: &Path, root: Option<&Path>, cwd: Option<&Path>) -> String {
    for dir in [root, cwd].into_iter().flatten() {
        if let Ok(rel) = path.strip_prefix(dir) {
            return rel.to_string_lossy().into_owned();
        }
    }
    for home in paths::home_dirs() {
        if let Ok(rel) = path.strip_prefix(home) {
            return format!("~/{}", rel.to_string_lossy());
        }
    }
    path.to_string_lossy().into_owned()
}

fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// "now", "5m", "3h" or "2d": how long ago `t` (seconds since 1970) was.
fn age(t: f64, now: f64) -> String {
    let s = (now - t).max(0.0) as u64;
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86400),
    }
}

fn secs(t: SystemTime) -> f64 {
    t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

fn now_secs() -> f64 {
    secs(SystemTime::now())
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("markdown"))
}

/// The folder the docs pane lists: the top of the git repository that `dir` is in, else `dir`.
pub fn root_of(dir: &Path) -> PathBuf {
    let top = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--show-toplevel"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match top {
        Ok(out) if out.status.success() && out.stdout.len() > 1 => {
            PathBuf::from(OsStr::from_bytes(out.stdout.strip_suffix(b"\n").unwrap_or(&out.stdout)))
        }
        _ => dir.to_path_buf(),
    }
}

/// The Markdown files under `root`. In a git repository, its tracked files and the new ones that `.gitignore`
/// doesn't ignore; elsewhere, a walk of the folder that stops early (`WALK_*`). Never files in agents' own
/// folders, such as Claude's memory in `~/.claude`.
pub fn markdown_files(root: &Path) -> Vec<PathBuf> {
    let git = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let found = match git {
        Ok(out) if out.status.success() => out
            .stdout
            .split(|&b| b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| root.join(OsStr::from_bytes(p)))
            .filter(|p| is_markdown(p))
            .collect(),
        _ => walk(root),
    };
    let mut files: Vec<PathBuf> =
        found.into_iter().filter(|p| p.is_file() && !agents::in_agent_dir(p, paths::home_dirs())).collect();
    // A file with a merge conflict comes once per side.
    files.dedup();
    files
}

/// The Markdown files in `root` and its folders, nearest first, skipping hidden folders, `node_modules` and
/// `target`, within the `WALK_*` limits.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = std::collections::VecDeque::from([(root.to_path_buf(), 0)]);
    let mut read = 0;
    while let Some((dir, depth)) = dirs.pop_front() {
        read += 1;
        if read > WALK_DIRS {
            break;
        }
        let Ok(items) = fs::read_dir(&dir) else { continue };
        for item in items.flatten() {
            let name = item.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = item.file_type() else { continue };
            if name.starts_with('.') {
                continue;
            }
            let path = item.path();
            if kind.is_dir() {
                if depth < WALK_DEPTH && name != "node_modules" && name != "target" {
                    dirs.push_back((path, depth + 1));
                }
            } else if is_markdown(&path) {
                out.push(path);
                if out.len() >= WALK_FILES {
                    return out;
                }
            }
        }
    }
    out
}

/// Cuts `text` to `width` columns from the left, keeping the end: `…/plans/2026-11-21-x.md`.
fn fit_left(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    let mut out: Vec<char> = Vec::new();
    let mut used = 1;
    for c in text.chars().rev() {
        let w = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        if used + w > width {
            break;
        }
        used += w;
        out.push(c);
    }
    std::iter::once('…').chain(out.into_iter().rev()).collect()
}

impl Docs {
    pub fn new() -> Docs {
        Docs { following: true, ..Docs::default() }
    }

    /// A docs pane that labels files relative to `root`, the folder it lists.
    pub fn with_root(root: Option<PathBuf>) -> Docs {
        let queue = root.as_deref().is_some_and(is_queue);
        Docs { root, queue, ..Docs::new() }
    }

    /// Reads the list's new lines. Only whole lines count: a line still being written waits for next time.
    pub fn ingest(&mut self, text: &str) {
        let before = self.before();
        let lines: Vec<&str> = text.split_inclusive('\n').filter(|l| l.ends_with('\n')).collect();
        for line in lines.iter().skip(self.read) {
            self.read += 1;
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let Some(path) = v["path"].as_str().map(PathBuf::from) else { continue };
            let cwd = v["cwd"].as_str().map(Path::new);
            let t = v["t"].as_f64().unwrap_or_else(now_secs);
            self.dropped.remove(&path);
            let modified = mtime(&path);
            let i = match self.entries.iter().position(|e| e.path == path) {
                Some(i) => i,
                None => {
                    let label = label(&path, self.root.as_deref(), cwd);
                    self.entries.push(Entry { path, label, written: t, modified, seen: None, by_agent: true });
                    self.entries.len() - 1
                }
            };
            let e = &mut self.entries[i];
            (e.by_agent, e.written, e.modified) = (true, t, modified);
            let i = self.arrange(i);
            if self.following {
                self.follow_to(i);
            }
        }
        self.remember(before);
    }

    /// Following opens entry `i`, alone: the filter becomes that file.
    fn follow_to(&mut self, i: usize) {
        self.open = Some(i);
        self.sel = i;
        self.sel_folder = None;
        self.filter.clear();
        self.pin = Some(self.entries[i].path.clone());
    }

    /// `f`, or Esc after `/` with following on: the file the agent wrote last opens, alone.
    fn follow(&mut self) {
        self.following = true;
        self.filter.clear();
        self.pin = None;
        if let Some(newest) = self.newest() {
            self.follow_to(newest);
        }
    }

    /// Some headers are hidden: by a filter typed after `/`, or because following shows one file alone.
    fn filtered(&self) -> bool {
        self.pin.is_some() || !self.filter.is_empty()
    }

    /// Adds the folder's Markdown files that aren't listed yet.
    pub fn add_files(&mut self, files: Vec<PathBuf>) {
        self.queue = self.root.as_deref().is_some_and(is_queue);
        let known: HashSet<&Path> = self.entries.iter().map(|e| e.path.as_path()).collect();
        let new: Vec<PathBuf> =
            files.into_iter().filter(|f| !known.contains(f.as_path()) && !self.dropped.contains(f)).collect();
        let first = self.entries.is_empty();
        for path in new {
            let m = mtime(&path);
            let label = label(&path, self.root.as_deref(), None);
            let written = m.map_or(0.0, secs);
            self.entries.push(Entry { path, label, written, modified: m, seen: m, by_agent: false });
        }
        self.arrange(0);
        // The first files listed: the highlight starts at the top.
        if first {
            self.sel = 0;
        }
    }

    /// Sorts the entries: by folder (`folder_order`), and in a folder the most recently modified first. The open and highlighted ones stay the same files, and so do those on screen, for
    /// a click before the next draw. Returns where entry `i` went.
    fn arrange(&mut self, i: usize) -> usize {
        let queue = self.queue;
        let compare = |a: &Entry, b: &Entry| {
            let (fa, fb) = (folder_order(&a.label, queue), folder_order(&b.label, queue));
            (fa, Reverse(a.modified), &a.label).cmp(&(fb, Reverse(b.modified), &b.label))
        };
        if self.entries.is_sorted_by(|a, b| compare(a, b).is_le()) {
            return i;
        }
        let mut order: Vec<(usize, Entry)> = std::mem::take(&mut self.entries).into_iter().enumerate().collect();
        order.sort_by(|a, b| compare(&a.1, &b.1));
        let mut to = vec![0; order.len()];
        for (new, (old, _)) in order.iter().enumerate() {
            to[*old] = new;
        }
        self.entries = order.into_iter().map(|(_, e)| e).collect();
        let moved = |x: usize| to.get(x).copied().unwrap_or(x);
        self.open = self.open.map(moved);
        self.sel = moved(self.sel);
        for (_, x) in &mut self.header_rows {
            *x = moved(*x);
        }
        moved(i)
    }

    /// The entries whose headers show, in order, and why: all of them; with a filter, those whose path has its
    /// letters in order (best first), then those whose title has its words, then those whose text has them; or the
    /// file following opened.
    fn matches(&self) -> Vec<(usize, Why)> {
        if let Some(pin) = &self.pin {
            return self.entries.iter().position(|e| &e.path == pin).map(|i| (i, Why::Name)).into_iter().collect();
        }
        let names = finder_core::filter_names(self.entries.iter().map(|e| e.label.as_str()), &self.filter);
        let mut out: Vec<(usize, Why)> = names.into_iter().map(|i| (i, Why::Name)).collect();
        if self.filter.is_empty() {
            return out;
        }
        let words = search::words(&self.filter);
        let mut taken: HashSet<usize> = out.iter().map(|m| m.0).collect();
        for (i, e) in self.entries.iter().enumerate() {
            if let Some(t) = self.titles.get(&e.path).filter(|t| !taken.contains(&i) && search::has_all(t, &words)) {
                out.push((i, Why::Title(t.clone())));
                taken.insert(i);
            }
        }
        if self.text_for == self.filter {
            for (i, e) in self.entries.iter().enumerate() {
                if let Some(line) = self.text_hits.get(&e.path).filter(|_| !taken.contains(&i)) {
                    out.push((i, Why::Text(line.clone())));
                }
            }
        }
        out
    }

    /// The list has a line per folder: `t`, with no filter and not following's single file.
    fn grouped(&self) -> bool {
        self.by_folder && !self.filtered() && self.typing.is_none()
    }

    /// The lines of the list, in order. With a line per folder: the agent's files on top, then each folder
    /// (`folder_order`) with its files under it when unfolded (or when one of them is open), then the top folder's files.
    fn items(&self) -> Vec<Item> {
        if !self.grouped() {
            return self.matches().into_iter().map(|(i, why)| Item::File { i, why, nested: false }).collect();
        }
        let mut out = Vec::new();
        let mut folders: BTreeMap<(bool, usize, &str), Vec<usize>> = BTreeMap::new();
        for (i, e) in self.entries.iter().enumerate() {
            if e.by_agent {
                out.push(Item::File { i, why: Why::Name, nested: false });
            } else {
                folders.entry(folder_order(&e.label, self.queue)).or_default().push(i);
            }
        }
        for ((top, _, name), files) in folders {
            if top {
                out.extend(files.into_iter().map(|i| Item::File { i, why: Why::Name, nested: false }));
                continue;
            }
            let unfolded = self.unfolded.contains(name) || self.open.is_some_and(|o| files.contains(&o));
            out.push(Item::Folder { name: name.to_owned(), count: files.len(), unfolded });
            if unfolded {
                out.extend(files.into_iter().map(|i| Item::File { i, why: Why::Name, nested: true }));
            }
        }
        out
    }

    /// The entries whose headers show, in order.
    fn shown(&self) -> Vec<usize> {
        self.items().iter().filter_map(Item::file).collect()
    }

    /// Whether the highlighted entry's header shows (and not a folder's is highlighted).
    fn sel_shown(&self) -> bool {
        self.sel_folder.is_none() && self.shown().contains(&self.sel)
    }

    /// Where the highlighted line is among `items`.
    fn sel_item(&self, items: &[Item]) -> Option<usize> {
        items.iter().position(|it| match it {
            Item::Folder { name, .. } => self.sel_folder.as_deref() == Some(name.as_str()),
            Item::File { i, .. } => self.sel_folder.is_none() && *i == self.sel,
        })
    }

    fn select(&mut self, item: &Item) {
        match item {
            Item::Folder { name, .. } => self.sel_folder = Some(name.clone()),
            Item::File { i, .. } => {
                self.sel = *i;
                self.sel_folder = None;
            }
        }
    }

    /// Moves the highlight `delta` lines down (or up) among those that show.
    fn move_sel(&mut self, delta: isize) {
        let items = self.items();
        if let Some(last) = items.len().checked_sub(1) {
            let at = self.sel_item(&items).map_or(0, |at| at.saturating_add_signed(delta));
            self.select(&items[at.min(last)]);
        }
    }

    /// Unfolds folder `name`, or folds it, closing its open file.
    fn toggle_folder(&mut self, name: &str) {
        let unfolded =
            self.items().iter().any(|it| matches!(it, Item::Folder { name: n, unfolded: true, .. } if n == name));
        if unfolded {
            self.unfolded.remove(name);
            if self.open.is_some_and(|o| !self.entries[o].by_agent && folder_of(&self.entries[o].label) == name) {
                self.open = None;
            }
        } else {
            self.unfolded.insert(name.to_owned());
        }
        self.sel_folder = Some(name.to_owned());
    }

    /// What shows now.
    fn showing(&self) -> Step {
        let open = self.open_path().map(Path::to_path_buf);
        let scroll = open.as_ref().and_then(|p| self.scroll.get(p)).copied().unwrap_or(0);
        Step {
            open,
            filter: self.filter.clone(),
            pin: self.pin.clone(),
            following: self.following,
            scroll,
            dropped: None,
        }
    }

    /// What showed before a key, a click or the agent's write: while typing after `/`, what showed before `/`.
    fn before(&self) -> Step {
        match &self.typing {
            Some(t) => t.before.clone(),
            None => self.showing(),
        }
    }

    /// Remembers `before` for `Backspace` if what shows changed since, or a file was dropped.
    fn remember(&mut self, mut before: Step) {
        if self.typing.is_some() {
            return;
        }
        let dropped = self.just_dropped.take();
        if dropped.is_none() && before.same(&self.showing()) {
            return;
        }
        before.dropped = dropped;
        self.history.push(before);
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
    }

    /// `Backspace`: what showed before the last change comes back, a dropped file included. It stops following, so
    /// the agent's next write doesn't move it again.
    fn back(&mut self) {
        self.selection = None;
        let Some(step) = self.history.pop() else {
            self.note = Some("nothing to go back to".into());
            return;
        };
        if let Some(e) = step.dropped {
            self.dropped.remove(&e.path);
            if e.path.exists() && !self.entries.iter().any(|x| x.path == e.path) {
                self.entries.push(e);
                self.arrange(0);
            }
        }
        self.following = false;
        self.filter = step.filter;
        self.pin = step.pin.filter(|p| self.entries.iter().any(|e| &e.path == p));
        self.open = step.open.and_then(|p| self.entries.iter().position(|e| e.path == p));
        self.sel_folder = None;
        self.list_top = 0;
        match self.open {
            Some(o) => {
                self.sel = o;
                self.scroll.insert(self.entries[o].path.clone(), step.scroll);
            }
            None => {
                if !self.sel_shown()
                    && let Some(&first) = self.shown().first()
                {
                    self.sel = first;
                }
            }
        }
    }

    /// The search of the files' text that the filter needs, once per filter: the caller runs it and hands the
    /// hits to `found`.
    fn search_wanted(&mut self) -> Option<search::Query> {
        if self.asked.as_deref() == Some(self.filter.as_str()) {
            return None;
        }
        self.asked = Some(self.filter.clone());
        if self.pin.is_some() || self.filter.trim().chars().count() < TEXT_MIN {
            self.text_hits.clear();
            self.text_for = self.filter.clone();
            return None;
        }
        Some(search::Query {
            filter: self.filter.clone(),
            files: self.entries.iter().map(|e| e.path.clone()).collect(),
        })
    }

    /// The files whose text has `filter`'s words. If nothing was highlighted among the names, the first one is.
    fn found(&mut self, filter: String, hits: Vec<search::Hit>) {
        if filter != self.filter {
            return;
        }
        self.text_for = filter;
        self.text_hits = hits.into_iter().map(|h| (h.path, h.line)).collect();
        if self.sel_folder.is_none()
            && !self.sel_shown()
            && let Some(&first) = self.shown().first()
        {
            self.sel = first;
        }
    }

    /// The files' titles, listed again: their text may have changed too, so a kept filter searches it again.
    pub fn set_titles(&mut self, titles: HashMap<PathBuf, String>) {
        self.titles = titles;
        self.asked = None;
    }

    /// `/` in the list: starts typing a filter.
    fn start_filter(&mut self) {
        let before = self.showing();
        self.typing = Some(Typing { before });
        self.filter.clear();
        self.pin = None;
        self.open = None;
        self.following = false;
        self.selection = None;
        self.sel_folder = None;
    }

    /// A key while the filter is typed.
    fn filter_key(&mut self, k: KeyEvent) {
        match k.code {
            KeyCode::Char(c) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                self.filter.push(c);
                self.refilter();
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.refilter();
            }
            KeyCode::Down => self.move_sel(1),
            KeyCode::Up => self.move_sel(-1),
            // Keep the filter and open the highlighted file. A match in its text highlights the typed words there
            // and scrolls to the first. With no match, nothing happens: the list says so.
            KeyCode::Enter => {
                if let Some((i, why)) = self.matches().into_iter().find(|m| m.0 == self.sel) {
                    self.typing = None;
                    self.open = Some(i);
                    let path = self.entries[i].path.clone();
                    if let Why::Text(_) = why {
                        let find = Find::new(&self.filter, &[], 0);
                        self.find = Some(Finding { path, find, typing: None, drawn: None, jump: Some(0) });
                    }
                }
            }
            // Cancel: what was showing before comes back, or with following, the file written last, alone.
            KeyCode::Esc => {
                let before = self.typing.take().unwrap_or_default().before;
                if before.following {
                    self.follow();
                    return;
                }
                self.filter = before.filter;
                self.pin = before.pin.filter(|p| self.entries.iter().any(|e| &e.path == p));
                self.open = before.open.and_then(|p| self.entries.iter().position(|e| e.path == p));
                if let Some(o) = self.open {
                    self.sel = o;
                }
            }
            _ => {}
        }
    }

    /// The filter changed: the best match is highlighted.
    fn refilter(&mut self) {
        if let Some(&best) = self.shown().first() {
            self.sel = best;
        }
        self.sel_folder = None;
        self.list_top = 0;
    }

    /// Drops files that no longer exist, and puts those modified since in their new place.
    pub fn refresh(&mut self) {
        let mut i = 0;
        while i < self.entries.len() {
            match fs::metadata(&self.entries[i].path) {
                Ok(m) => {
                    self.entries[i].modified = m.modified().ok();
                    i += 1;
                }
                Err(_) => self.remove(i),
            }
        }
        self.arrange(0);
    }

    fn remove(&mut self, i: usize) {
        // Following's filter goes with its file, rather than leaving "(no match)".
        if self.pin.as_ref() == Some(&self.entries[i].path) {
            self.pin = None;
        }
        self.entries.remove(i);
        self.open = match self.open {
            Some(o) if o == i => None,
            Some(o) if o > i => Some(o - 1),
            o => o,
        };
        if self.sel > i || self.sel >= self.entries.len() {
            self.sel = self.sel.saturating_sub(1);
        }
    }

    /// Opens or closes section `i`. Choosing a section yourself stops following.
    fn toggle(&mut self, i: usize) {
        self.open = if self.open == Some(i) { None } else { Some(i) };
        self.sel = i;
        self.sel_folder = None;
        self.following = false;
    }

    /// Opens the next (`down`) or previous file among those that show, passing over folders' headers. At either
    /// end it stays.
    fn step(&mut self, down: bool) {
        let items = self.items();
        let at = self.sel_item(&items);
        let mut files = items.iter().enumerate().filter(|(_, it)| it.file().is_some()).map(|(k, _)| k);
        let next = match at {
            None => files.next(),
            Some(a) if down => files.find(|&k| k > a),
            Some(a) => files.rfind(|&k| k < a),
        };
        if let Some(k) = next {
            self.select(&items[k]);
        }
        if self.sel_shown() {
            self.open = Some(self.sel);
            self.following = false;
        }
    }

    fn scroll_by(&mut self, delta: isize) {
        let Some(o) = self.open else { return };
        let max = self.body_len.saturating_sub(self.body_rows);
        let s = self.scroll.entry(self.entries[o].path.clone()).or_insert(0);
        *s = s.saturating_add_signed(delta).min(max);
    }

    fn scroll_to(&mut self, end: bool) {
        let Some(o) = self.open else { return };
        let to = if end { self.body_len.saturating_sub(self.body_rows) } else { 0 };
        self.scroll.insert(self.entries[o].path.clone(), to);
    }

    /// What was found in the open file, if anything.
    fn found_here(&self) -> Option<&Finding> {
        let path = self.open_path()?;
        self.find.as_ref().filter(|f| f.path == path)
    }

    /// `n` (`forward`) or `N` in the open file: the next or previous match, scrolled to if it's off screen.
    fn find_step(&mut self, forward: bool) {
        let top = self.scroll_top();
        let (rows, len) = (self.body_rows, self.body_len);
        let Some(path) = self.open_path().map(Path::to_path_buf) else { return };
        let Some(f) = self.find.as_mut().filter(|f| f.path == path) else {
            self.note = Some("/ and a word, then n and N go through it".into());
            return;
        };
        if let Some(line) = f.find.step(forward, top) {
            self.scroll.insert(path, find::reveal(line, top, rows, len));
        }
    }

    /// `/` with a file open: starts typing what to find in it, from the line at the top. It stops following, as
    /// selecting does, so the agent's next file doesn't replace this one; `Esc` while typing follows again.
    fn start_find(&mut self) {
        let Some(path) = self.open_path().map(Path::to_path_buf) else { return };
        let typing = FindTyping { top: self.scroll_top(), following: self.following };
        self.following = false;
        self.selection = None;
        self.find = Some(Finding { path, find: Find::default(), typing: Some(typing), drawn: None, jump: None });
    }

    /// What is being typed after `/` in the open file, if anything.
    fn find_typing(&self) -> Option<FindTyping> {
        self.found_here().and_then(|f| f.typing)
    }

    /// A key while what to find in the open file is typed: each letter finds again and scrolls to the first match
    /// from where `/` was pressed. `Enter` keeps the matches, `Esc` cancels and scrolls back.
    fn find_key(&mut self, k: KeyEvent) {
        let (Some(o), Some(typing)) = (self.open, self.find_typing()) else { return };
        let path = self.entries[o].path.clone();
        let Some(mut query) = self.find.as_ref().map(|f| f.find.query().to_owned()) else { return };
        match k.code {
            KeyCode::Enter => {
                if let Some(f) = self.find.as_mut() {
                    f.typing = None;
                }
                if self.find.as_ref().is_some_and(|f| f.find.is_empty()) {
                    self.find = None;
                    if !query.trim().is_empty() {
                        self.note = Some(format!("not found: {} · Esc, then / finds files", query.trim()));
                    }
                }
                return;
            }
            KeyCode::Esc => {
                self.find = None;
                self.scroll.insert(path, typing.top);
                self.following = typing.following;
                return;
            }
            KeyCode::Backspace => {
                query.pop();
            }
            KeyCode::Char(c) if !k.modifiers.contains(KeyModifiers::CONTROL) => query.push(c),
            _ => return,
        }
        // Found in the lines as last drawn; drawing at another width finds again.
        let width = self.body_width.max(1);
        let lines = self.body(o, width).to_vec();
        let drawn = (self.cache.get(&path).and_then(|c| c.0), width);
        let mut found = Find::new(&query, &lines, 0);
        let to = found.first_from(typing.top).map(|line| find::reveal(line, typing.top, self.body_rows, lines.len()));
        self.scroll.insert(path.clone(), to.unwrap_or(typing.top));
        self.find = Some(Finding { path, find: found, typing: Some(typing), drawn: Some(drawn), jump: None });
    }

    pub fn key(&mut self, k: KeyEvent) -> Outcome {
        self.check_selection();
        self.note = None;
        let before = self.before();
        if self.typing.is_some() {
            self.filter_key(k);
            self.remember(before);
            return Outcome::Redraw;
        }
        if self.find_typing().is_some() {
            self.find_key(k);
            return Outcome::Redraw;
        }
        // Words typed in a file that has since closed.
        if self.find.as_ref().is_some_and(|f| f.typing.is_some()) {
            self.find = None;
        }
        let out = self.command(k);
        // Going back isn't itself a step to go back to.
        if k.code != KeyCode::Backspace {
            self.remember(before);
        }
        out
    }

    /// A key while no filter is being typed.
    fn command(&mut self, k: KeyEvent) -> Outcome {
        let page = self.body_rows.max(2) as isize - 1;
        let list_page = self.list_rows.max(2) as isize - 1;
        // Nothing open: the keys that scroll a file move the highlight through the list instead.
        let listing = self.open.is_none();
        // More than the list's lines, folders' headers included.
        let all = 2 * self.entries.len() as isize + 1;
        let ctrl_c = k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL);
        if let Some(making) = self.selection.as_ref().map(|s| s.sel.making) {
            // Selecting lines with `v`: the scroll keys move its end; y, Ctrl+c or Enter copy it.
            if making == Making::Keys {
                match k.code {
                    KeyCode::Char('j') | KeyCode::Down => self.extend(1),
                    KeyCode::Char('k') | KeyCode::Up => self.extend(-1),
                    KeyCode::PageDown | KeyCode::Char(' ') => self.extend(page),
                    KeyCode::PageUp => self.extend(-page),
                    KeyCode::Char('g') | KeyCode::Home => self.extend(-(self.body_len as isize)),
                    KeyCode::Char('G') | KeyCode::End => self.extend(self.body_len as isize),
                    KeyCode::Char('y') | KeyCode::Enter => return self.copy(true),
                    _ if ctrl_c => return self.copy(true),
                    KeyCode::Esc => self.selection = None,
                    KeyCode::Char('q') => return Outcome::Quit,
                    _ => {}
                }
                return Outcome::Redraw;
            }
            // A selection made with the mouse stays until Esc: y or Ctrl+c copy it again.
            match k.code {
                KeyCode::Char('y') => return self.copy(false),
                _ if ctrl_c => return self.copy(false),
                KeyCode::Esc => {
                    self.selection = None;
                    return Outcome::Redraw;
                }
                _ => {}
            }
        }
        match k.code {
            KeyCode::Char('q') => return Outcome::Quit,
            // Ctrl+c copies, when something is selected (above); it never closes the pane.
            _ if ctrl_c => {}
            KeyCode::Char('v' | 'V') => self.select_lines(),
            KeyCode::Char('j') | KeyCode::Down if listing => self.move_sel(1),
            KeyCode::Char('k') | KeyCode::Up if listing => self.move_sel(-1),
            KeyCode::PageDown | KeyCode::Char(' ') if listing => self.move_sel(list_page),
            KeyCode::PageUp if listing => self.move_sel(-list_page),
            KeyCode::Char('g') | KeyCode::Home if listing => self.move_sel(-all),
            KeyCode::Char('G') | KeyCode::End if listing => self.move_sel(all),
            KeyCode::Char('j') | KeyCode::Down => self.scroll_by(1),
            KeyCode::Char('k') | KeyCode::Up => self.scroll_by(-1),
            KeyCode::PageDown | KeyCode::Char(' ') => self.scroll_by(page),
            KeyCode::PageUp => self.scroll_by(-page),
            KeyCode::Char('g') | KeyCode::Home => self.scroll_to(false),
            KeyCode::Char('G') | KeyCode::End => self.scroll_to(true),
            KeyCode::Tab => self.step(true),
            KeyCode::BackTab => self.step(false),
            KeyCode::Backspace => self.back(),
            KeyCode::Enter if self.sel_folder.is_some() => {
                let name = self.sel_folder.clone().unwrap_or_default();
                self.toggle_folder(&name);
            }
            KeyCode::Enter if self.sel_shown() => self.toggle(self.sel),
            KeyCode::Char('/') if listing => self.start_filter(),
            KeyCode::Char('/') => self.start_find(),
            KeyCode::Char('t') => {
                self.by_folder = !self.by_folder;
                self.sel_folder = None;
                self.list_top = 0;
            }
            // An open file fills the pane: Esc goes back to the list, the file highlighted. Following's single
            // file goes; a filter typed after `/` stays, for the next Esc. Following, if on, goes on.
            KeyCode::Char('n') if !listing => self.find_step(true),
            KeyCode::Char('N') if !listing => self.find_step(false),
            // The first Esc clears what was found; the next goes back to the list.
            KeyCode::Esc if self.found_here().is_some() => self.find = None,
            KeyCode::Esc if self.open.is_some() => {
                if let Some(o) = self.open.take() {
                    self.sel = o;
                    self.sel_folder = None;
                    // By folder, its folder stays unfolded, so the highlight shows.
                    if self.by_folder && !self.entries[o].by_agent {
                        self.unfolded.insert(folder_of(&self.entries[o].label).to_owned());
                    }
                }
                self.pin = None;
            }
            // Every header again; following, if on, goes on.
            KeyCode::Esc if self.filtered() => {
                self.filter.clear();
                self.pin = None;
            }
            KeyCode::Char('f') => self.follow(),
            KeyCode::Char('x') if self.sel_shown() => {
                let shown = self.shown();
                if let Some(at) = shown.iter().position(|&i| i == self.sel) {
                    let e = self.entries[self.sel].clone();
                    let name = e.path.file_name().map_or_else(|| e.label.clone(), |n| n.to_string_lossy().into_owned());
                    self.note = Some(format!("dropped {name} · ⌫ brings it back"));
                    self.dropped.insert(e.path.clone());
                    self.just_dropped = Some(e);
                    self.remove(self.sel);
                    // The highlight goes to the header that took the dropped one's place.
                    let shown = self.shown();
                    if let Some(&i) = shown.get(at.min(shown.len().saturating_sub(1))) {
                        self.sel = i;
                    }
                }
            }
            // A letter that isn't a key: maybe typed into this pane by mistake, meant for the agent beside it.
            KeyCode::Char(c)
                if !KEYS.contains(c) && !k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.note = Some(format!("\"{c}\" isn't a key here · ⌫ back · Ctrl+t ← leaves"));
            }
            _ => {}
        }
        Outcome::Redraw
    }

    /// The open section's file.
    fn open_path(&self) -> Option<&Path> {
        self.open.and_then(|o| self.entries.get(o)).map(|e| e.path.as_path())
    }

    /// Forgets a selection whose file closed or changed.
    fn check_selection(&mut self) {
        let stale = match &self.selection {
            Some(s) => self.open_path() != Some(s.path.as_path()) || mtime(&s.path) != s.mtime,
            None => false,
        };
        if stale {
            self.selection = None;
        }
    }

    /// Starts a selection in the open section. Selecting stops following, so the agent's next file doesn't
    /// replace what you're selecting.
    fn start_selection(&mut self, sel: Selection) {
        let Some(path) = self.open_path().map(Path::to_path_buf) else { return };
        let mtime = mtime(&path);
        self.selection = Some(Selected { sel, path, mtime });
        self.following = false;
    }

    /// `v`: whole lines, starting at the line `/` found, if it's on screen, else at the first line on screen.
    fn select_lines(&mut self) {
        if self.body_rows > 0 {
            let top = self.scroll_top();
            let found = self.found_here().and_then(|f| f.find.current()).map(|hit| hit.line);
            let line = found.filter(|l| (top..top + self.body_rows).contains(l)).unwrap_or(top);
            self.start_selection(Selection::keys(line));
        }
    }

    fn scroll_top(&self) -> usize {
        self.open_path().and_then(|p| self.scroll.get(p)).copied().unwrap_or(0)
    }

    /// Moves a line selection's end `n` lines, scrolling to keep it on screen.
    fn extend(&mut self, n: isize) {
        let len = self.body_len;
        let Some(s) = self.selection.as_mut() else { return };
        s.sel.extend(n, len);
        let head = s.sel.head.0;
        let top = self.scroll_top();
        if head < top {
            self.scroll_by(head as isize - top as isize);
        } else if head >= top + self.body_rows {
            self.scroll_by((head + 1 - self.body_rows) as isize - top as isize);
        }
    }

    /// The selection's text for the clipboard; `clear` ends the selection (one made with keys).
    fn copy(&mut self, clear: bool) -> Outcome {
        let (Some(o), Some(s)) = (self.open, self.selection.as_ref()) else { return Outcome::Redraw };
        let sel = s.sel.clone();
        let width = self.body_width.max(1);
        let text = sel.text(self.body(o, width), 0);
        if clear {
            self.selection = None;
        }
        if text.len() > select::MAX_COPY {
            self.note = Some(format!("too big to copy ({:.1} MB)", text.len() as f64 / f64::from(1 << 20)));
            Outcome::Redraw
        } else if text.is_empty() {
            self.note = Some("nothing to copy: the lines are blank".into());
            Outcome::Redraw
        } else {
            Outcome::Copy(text)
        }
    }

    /// The point in the open section's text at screen cell (`col`, `row`). Outside the section, `None`, unless
    /// `clamp`, which takes the nearest line.
    fn point_at(&self, col: u16, row: u16, clamp: bool) -> Option<select::Point> {
        let a = self.body_area;
        if self.body_rows == 0 || self.body_len == 0 {
            return None;
        }
        if !clamp && (row < a.y || row >= a.bottom() || col < a.x || col >= a.right()) {
            return None;
        }
        let r = row.clamp(a.y, a.bottom() - 1) - a.y;
        let line = self.scroll_top() + usize::from(r);
        if line >= self.body_len {
            return Some((self.body_len - 1, usize::MAX));
        }
        Some((line, usize::from(col.saturating_sub(self.body_x))))
    }

    /// The file the agent wrote last; if it wrote none, the folder's file changed last when listed. A file you
    /// write yourself never outranks the agent's, however new.
    fn newest(&self) -> Option<usize> {
        let latest = |agent: bool| {
            (0..self.entries.len())
                .filter(|&i| self.entries[i].by_agent == agent)
                .max_by(|&a, &b| self.entries[a].written.total_cmp(&self.entries[b].written))
        };
        latest(true).or_else(|| latest(false))
    }

    pub fn mouse(&mut self, m: MouseEvent) -> Outcome {
        self.check_selection();
        let before = self.before();
        let out = self.mouse_inner(m);
        self.remember(before);
        out
    }

    fn mouse_inner(&mut self, m: MouseEvent) -> Outcome {
        // While words are typed in the open file, a click ends the typing, keeping what was found, as Enter.
        if self.find_typing().is_some() && matches!(m.kind, MouseEventKind::Down(_)) {
            self.find_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        }
        let making = self.selection.as_ref().map(|s| s.sel.making);
        if !matches!(m.kind, MouseEventKind::Drag(MouseButton::Left)) {
            self.edge = None;
        }
        if self.typing.is_some() {
            // While typing after `/`: the wheel moves the highlight, and a click on a match opens it, as Enter.
            match m.kind {
                MouseEventKind::ScrollDown => self.move_sel(3),
                MouseEventKind::ScrollUp => self.move_sel(-3),
                MouseEventKind::Down(MouseButton::Left) => {
                    if let Some(&(_, i)) = self.header_rows.iter().find(|(y, _)| *y == m.row) {
                        self.sel = i;
                        self.filter_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                    }
                }
                _ => {}
            }
            return Outcome::Redraw;
        }
        match m.kind {
            MouseEventKind::ScrollDown if self.open.is_none() => self.move_sel(3),
            MouseEventKind::ScrollUp if self.open.is_none() => self.move_sel(-3),
            MouseEventKind::ScrollDown => self.scroll_by(3),
            MouseEventKind::ScrollUp => self.scroll_by(-3),
            MouseEventKind::Down(MouseButton::Left) => {
                self.selection = None;
                if let Some((_, name)) = self.folder_rows.iter().find(|(y, _)| *y == m.row) {
                    let name = name.clone();
                    self.toggle_folder(&name);
                } else if let Some(&(_, i)) = self.header_rows.iter().find(|(y, _)| *y == m.row) {
                    self.toggle(i);
                } else if let Some(at) = self.point_at(m.column, m.row, false) {
                    self.start_selection(Selection::press(at));
                }
            }
            // Dragging to the open section's top or bottom edge scrolls it.
            MouseEventKind::Drag(MouseButton::Left) if making == Some(Making::Mouse) => {
                self.drag_to(m.column, m.row, Instant::now());
            }
            MouseEventKind::Up(MouseButton::Left) if making == Some(Making::Mouse) => {
                let shown = self.selection.as_ref().is_some_and(|s| s.sel.shown());
                if !shown {
                    // A click in the text selects nothing.
                    self.selection = None;
                    return Outcome::Redraw;
                }
                if let Some(s) = self.selection.as_mut() {
                    s.sel.making = Making::Done;
                }
                return self.copy(false);
            }
            _ => {}
        }
        Outcome::Redraw
    }

    /// The mouse selection is dragged to screen cell (`col`, `row`) at `now`: its end moves there. Above the open
    /// section's text, or on its last row or below, the section scrolls a line: at once on reaching the edge, then
    /// every `EDGE_SCROLL_EVERY` while the pointer stays there (`edge_tick`). The last row counts as the edge
    /// because the server clamps the rows it sends to the pane, so a pointer below the pane comes as its last row.
    fn drag_to(&mut self, col: u16, row: u16, now: Instant) {
        let a = self.body_area;
        let dir = match () {
            _ if self.body_rows == 0 => 0,
            _ if row < a.y => -1,
            _ if row + 1 >= a.bottom() => 1,
            _ => 0,
        };
        let held = self.edge.take().filter(|e| e.dir == dir);
        if dir != 0 {
            let due = held.map_or(now, |e| e.next);
            if now < due {
                self.edge = Some(Edge { col, row, dir, next: due });
            } else {
                let top = self.scroll_top();
                self.scroll_by(dir);
                // At the file's end or top, nothing more to scroll: no timer.
                if self.scroll_top() != top {
                    self.edge = Some(Edge { col, row, dir, next: now + EDGE_SCROLL_EVERY });
                }
            }
        }
        if let (Some(at), Some(s)) = (self.point_at(col, row, true), self.selection.as_mut()) {
            s.sel.drag(at);
        }
    }

    /// When the mouse selection held at the open section's edge scrolls next, if it's held there.
    pub fn edge_due(&self) -> Option<Instant> {
        let making = self.selection.as_ref().map(|s| s.sel.making);
        self.edge.filter(|_| making == Some(Making::Mouse)).map(|e| e.next)
    }

    /// The pointer stayed at the edge until `now`: the section scrolls on, as for a drag to the same cell.
    pub fn edge_tick(&mut self, now: Instant) {
        self.check_selection();
        match (self.edge_due(), self.edge) {
            (Some(_), Some(e)) => self.drag_to(e.col, e.row, now),
            _ => self.edge = None,
        }
    }

    /// The open file's lines at `width`, rendered again only when the file or the width changed.
    fn body(&mut self, i: usize, width: usize) -> &[Line<'static>] {
        let path = self.entries[i].path.clone();
        let m = mtime(&path);
        let fresh = matches!(self.cache.get(&path), Some((t, w, _)) if *t == m && *w == width);
        if !fresh {
            let lines = match fs::read_to_string(&path) {
                Ok(src) => markdown(&src, width).0,
                Err(e) => vec![Line::from(format!("can't read {}: {e}", path.display()))],
            };
            self.cache.insert(path.clone(), (m, width, lines));
        }
        &self.cache[&path].2
    }

    pub fn draw(&mut self, area: Rect, buf: &mut Buffer, now: f64) {
        self.check_selection();
        self.header_rows.clear();
        self.folder_rows.clear();
        self.body_rows = 0;
        self.body_len = 0;
        if area.height == 0 || area.width < 4 {
            return;
        }
        let dim = Style::default().fg(Color::DarkGray);
        let n = self.entries.len();
        let items = self.items();
        let matching = items.iter().filter(|it| it.file().is_some()).count();
        let in_text = items.iter().filter(|it| matches!(it, Item::File { why: Why::Text(_), .. })).count();
        let follow = if self.following { "following" } else { "f follows" };
        let open = self.open.filter(|o| items.iter().any(|it| it.file() == Some(*o)));
        if let Some(o) = open {
            let width = usize::from(area.width).saturating_sub(2).max(1);
            self.prepare_find(o, width, usize::from(area.height).saturating_sub(2));
        }
        let found = self.found_here().filter(|_| open.is_some()).map(|f| {
            let query = f.find.query();
            match f.typing {
                Some(_) if query.is_empty() => " /▏ · find in this file · Esc cancels".to_owned(),
                Some(_) => format!(" /{query}▏ · {} · Enter keeps · Esc cancels", f.find.place()),
                None => format!(" /{} · {} · n next · N previous · Esc clears", query.trim(), f.find.place()),
            }
        });
        let esc = if open.is_some() { " · Esc lists" } else { "" };
        let title = match (&self.note, self.selection.as_ref().filter(|s| s.sel.shown()).map(|s| s.sel.making)) {
            (Some(note), _) => format!(" {note}"),
            (None, Some(Making::Keys)) => " j/k extend · y copy · Esc cancel".to_owned(),
            (None, Some(_)) => " Ctrl+c copy · Esc clear".to_owned(),
            (None, None) if self.typing.is_some() => {
                let counts = match in_text {
                    0 => format!("{matching} of {n}"),
                    t => format!("{} of {n} · {t} in the text", matching - t),
                };
                format!(" /{}▏ · {counts} · Enter opens · Esc cancels", self.filter)
            }
            (None, None) if found.is_some() => found.unwrap_or_default(),
            (None, None) if self.filtered() => {
                // Following's filter shows as the file's name, cut from the left to leave room for the rest.
                let text = match &self.pin {
                    Some(p) => p.file_name().map_or_else(|| p.to_string_lossy(), |f| f.to_string_lossy()).into_owned(),
                    None => self.filter.clone(),
                };
                let following = if self.following { " · following" } else { "" };
                let esc = if open.is_some() { "Esc lists" } else { "Esc clears" };
                let rest = format!(" · {matching} of {n}{following} · {esc}");
                let room = usize::from(area.width).saturating_sub(2 + rest.width()).max(12);
                format!(" /{}{rest}", fit_left(&text, room))
            }
            (None, None) if self.grouped() => format!(" docs · {n} · by folder · {follow}{esc}"),
            (None, None) => format!(" docs · {n} · {follow}{esc}"),
        };
        buf.set_stringn(area.x, area.y, &title, usize::from(area.width), dim);
        let avail = usize::from(area.height - 1);
        self.list_rows = avail;
        if n == 0 {
            let place = self.root.as_deref().map_or_else(|| "this folder".to_owned(), |r| label(r, None, None));
            let lines = [
                " No Markdown files yet.".to_owned(),
                String::new(),
                format!(" The .md files in {place},"),
                " and those an agent in this tab writes,".to_owned(),
                " show here.".to_owned(),
                String::new(),
                " q closes · Ctrl+t d reopens".to_owned(),
            ];
            for (k, l) in lines.iter().enumerate().take(avail) {
                buf.set_stringn(area.x, area.y + 1 + k as u16, l, usize::from(area.width), dim);
            }
            return;
        }
        if items.is_empty() {
            if avail > 0 {
                buf.set_stringn(area.x, area.y + 1, " (no match)", usize::from(area.width), dim);
            }
            return;
        }
        // An open file fills the pane: its header, then its text to the bottom row.
        if let Some(o) = open {
            self.draw_open(area, buf, o, now);
            return;
        }
        // A list: each header that shows, scrolled to keep the highlighted one on screen.
        let rows = self.rows(&items);
        let start = self.list_start(&rows, &items, avail);
        for (r, row) in rows.iter().enumerate().skip(start).take(avail) {
            let y = area.y + 1 + (r - start) as u16;
            match row {
                Row::Item(item) => self.draw_item(buf, area, y, item, now),
                Row::Note(i, text) => self.draw_note(buf, area, y, *i, text),
            }
        }
    }

    /// Entry `o`, open, over the whole pane below the title line: its header, then its text, and the selection.
    fn draw_open(&mut self, area: Rect, buf: &mut Buffer, o: usize, now: f64) {
        let y = area.y + 1;
        self.header_rows.push((y, o));
        self.draw_header(buf, area, y, o, true, false, now);
        let body_h = usize::from(area.height).saturating_sub(2);
        if body_h == 0 {
            return;
        }
        let text_w = usize::from(area.width).saturating_sub(2).max(1);
        let body = self.body(o, text_w).to_vec();
        self.body_rows = body_h;
        self.body_len = body.len();
        self.body_width = text_w;
        self.body_x = area.x + 2;
        self.body_area = Rect::new(area.x, y + 1, area.width, body_h as u16);
        let scroll = self.scroll_of(o, &body, body_h);
        self.entries[o].seen = mtime(&self.entries[o].path);
        for (k, line) in body.iter().skip(scroll).take(body_h).enumerate() {
            buf.set_line(self.body_x, y + 1 + k as u16, line, area.width.saturating_sub(2));
        }
        if let Some(f) = self.found_here() {
            f.find.draw(buf, scroll, 0, self.body_x, self.body_area);
        }
        if let Some(s) = self.selection.as_ref().filter(|s| s.sel.shown()) {
            s.sel.draw(buf, &body, scroll, 0, self.body_x, self.body_area);
        }
    }

    /// Before the open file `o` is drawn `width` columns wide in `rows` rows: what was found is found in its lines
    /// as drawn, and if the file just opened from it, scrolled to. Another file's is dropped, and so is one with no
    /// match in the lines as drawn, unless it's still being typed.
    fn prepare_find(&mut self, o: usize, width: usize, rows: usize) {
        let Some(mut f) = self.find.take() else { return };
        if f.path != self.entries[o].path {
            return;
        }
        let lines = self.body(o, width).to_vec();
        let drawn = (self.cache.get(&f.path).and_then(|c| c.0), width);
        if f.drawn != Some(drawn) {
            f.find.refresh(&lines, 0);
            f.drawn = Some(drawn);
        }
        if f.find.is_empty() && f.typing.is_none() {
            return;
        }
        if let Some(from) = f.jump.take()
            && let Some(line) = f.find.first_from(from)
        {
            let top = self.scroll.get(&f.path).copied().unwrap_or(0);
            self.scroll.insert(f.path.clone(), find::reveal(line, top, rows, lines.len()));
        }
        self.find = Some(f);
    }

    /// The rows of `items`: each one's header, and while typing, under a match by title or text, the title or the
    /// line that matched.
    fn rows(&self, items: &[Item]) -> Vec<Row> {
        let notes = self.typing.is_some();
        let mut rows = Vec::with_capacity(items.len());
        for it in items {
            rows.push(Row::Item(it.clone()));
            if let Item::File { i, why: Why::Title(t) | Why::Text(t), .. } = it
                && notes
            {
                rows.push(Row::Note(*i, t.clone()));
            }
        }
        rows
    }

    /// The first row of a list of `avail` rows, scrolled as little as keeps the highlighted line, and its note, on
    /// screen.
    fn list_start(&mut self, rows: &[Row], items: &[Item], avail: usize) -> usize {
        if rows.len() <= avail {
            self.list_top = 0;
            return 0;
        }
        let sel = self.sel_item(items).map(|k| &items[k]);
        let first = sel.and_then(|s| rows.iter().position(|r| matches!(r, Row::Item(it) if it == s))).unwrap_or(0);
        let last = if matches!(rows.get(first + 1), Some(Row::Note(..))) { first + 1 } else { first };
        if first < self.list_top {
            self.list_top = first;
        } else if last >= self.list_top + avail {
            self.list_top = last + 1 - avail;
        }
        self.list_top = self.list_top.min(rows.len() - avail);
        self.list_top
    }

    /// The open file's scroll position for `body` in `rows` rows, kept in range.
    fn scroll_of(&mut self, o: usize, body: &[Line<'static>], rows: usize) -> usize {
        let path = self.entries[o].path.clone();
        let max = body.len().saturating_sub(rows);
        let s = self.scroll.entry(path).or_insert(0);
        *s = (*s).min(max);
        *s
    }

    /// A file's header, or a folder's, on row `y`.
    fn draw_item(&mut self, buf: &mut Buffer, area: Rect, y: u16, item: &Item, now: f64) {
        let width = usize::from(area.width);
        match item {
            Item::File { i, nested, .. } => {
                self.header_rows.push((y, *i));
                self.draw_header(buf, area, y, *i, false, *nested, now);
            }
            Item::Folder { name, count, unfolded } => {
                self.folder_rows.push((y, name.clone()));
                let mut style = Style::default();
                if self.sel_folder.as_deref() == Some(name.as_str()) {
                    style = style.bg(Color::Indexed(236));
                    for x in area.x..area.x + area.width {
                        buf[(x, y)].set_style(style);
                    }
                }
                let arrow = if *unfolded { "▾ " } else { "▸ " };
                let right = format!("{count} ");
                let room = width.saturating_sub(arrow.width() + right.width() + 1);
                buf.set_stringn(area.x, y, format!("{arrow}{}", fit_left(&format!("{name}/"), room)), width, style);
                let rx = area.x + area.width - right.width() as u16;
                buf.set_stringn(rx, y, &right, right.width(), style.fg(Color::DarkGray));
            }
        }
    }

    /// Entry `i`'s header on row `y`: its path (by name alone when `nested` under its folder's header), and on the
    /// right, a dot if it changed since it was last seen, and its age.
    #[allow(clippy::too_many_arguments)]
    fn draw_header(&self, buf: &mut Buffer, area: Rect, y: u16, i: usize, is_open: bool, nested: bool, now: f64) {
        let width = usize::from(area.width);
        let e = &self.entries[i];
        let m = mtime(&e.path);
        let changed = !is_open && m.is_some_and(|m| e.seen.is_none_or(|s| m > s));
        let when = m.map_or(e.written, secs);
        let right = format!("{}{} ", if changed { "● " } else { "" }, age(when, now));
        let arrow = match (nested, is_open) {
            (false, true) => "▾ ",
            (false, false) => "▸ ",
            (true, true) => "  ▾ ",
            (true, false) => "  ▸ ",
        };
        let room = width.saturating_sub(arrow.width() + right.width() + 1);
        let name = match nested {
            true => e.path.file_name().map_or_else(|| e.label.clone(), |n| n.to_string_lossy().into_owned()),
            false => e.label.clone(),
        };
        let name = fit_left(&name, room);
        let mut style = Style::default();
        if is_open {
            style = style.add_modifier(Modifier::BOLD);
        }
        if i == self.sel && self.sel_folder.is_none() {
            style = style.bg(Color::Indexed(236));
            for x in area.x..area.x + area.width {
                buf[(x, y)].set_style(style);
            }
        }
        buf.set_stringn(area.x, y, format!("{arrow}{name}"), width, style);
        let rx = area.x + area.width - right.width() as u16;
        let right_style = if changed { style.fg(Color::Yellow) } else { style.fg(Color::DarkGray) };
        buf.set_stringn(rx, y, &right, right.width(), right_style);
    }

    /// Under a match while typing: the title or the line of text that matched, cut around the typed words. A click
    /// on it opens the file, as on its header.
    fn draw_note(&mut self, buf: &mut Buffer, area: Rect, y: u16, i: usize, text: &str) {
        self.header_rows.push((y, i));
        let width = usize::from(area.width).saturating_sub(4);
        let text = search::snippet(text, &search::words(&self.filter), width);
        buf.set_stringn(area.x + 4, y, text, width, Style::default().fg(Color::DarkGray));
    }
}

/// Puts the terminal back as it was, also after a panic.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), DisableMouseCapture, terminal::LeaveAlternateScreen, cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

/// Copies `text` the way a program does: OSC 52, which `tos` passes on to the clipboard and announces in the
/// status bar.
fn osc52(text: &str) {
    use base64::Engine;
    use std::io::Write;
    let encoded = base64::engine::general_purpose::STANDARD.encode(text);
    let mut out = io::stdout();
    let _ = write!(out, "\x1b]52;c;{encoded}\x07");
    let _ = out.flush();
}

enum Msg {
    Term(Event),
    Changed,
    /// The folder's Markdown files, listed again, and their titles.
    Files(Vec<PathBuf>, HashMap<PathBuf, String>),
    /// The files whose text has the words of a filter.
    Found(String, Vec<search::Hit>),
}

/// Runs the docs pane on `list` until `q`.
pub fn run(list: PathBuf) -> anyhow::Result<()> {
    // The pane starts in the agent's folder, or the focused pane's: list the Markdown files of its repository.
    let root = std::env::current_dir().ok().map(|d| root_of(&d));
    let (tx, rx) = mpsc::channel::<Msg>();
    let keys = tx.clone();
    thread::spawn(move || {
        while let Ok(ev) = ct::read() {
            if keys.send(Msg::Term(ev)).is_err() {
                break;
            }
        }
    });
    // The lister: the folder's Markdown files, every RELIST_EVERY, or after a change but at most every RELIST_GAP.
    // Its own thread, so a slow git never holds up the keys. Each listing also moves the headers' ages ("5m") on.
    let (relist, wanted) = mpsc::channel::<()>();
    let files = tx.clone();
    let dir = root.clone();
    thread::spawn(move || {
        let mut titles = search::Titles::default();
        loop {
            let found = dir.as_deref().map(markdown_files).unwrap_or_default();
            let titles = titles.of(&found);
            if files.send(Msg::Files(found, titles)).is_err() {
                break;
            }
            thread::sleep(RELIST_GAP);
            match wanted.recv_timeout(RELIST_EVERY - RELIST_GAP) {
                Ok(()) | Err(RecvTimeoutError::Timeout) => while wanted.try_recv().is_ok() {},
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
    // The search of the files' text, for `/`: only the newest query waiting is run.
    let (ask, asked) = mpsc::channel::<search::Query>();
    let found = tx.clone();
    thread::spawn(move || {
        let mut texts = search::Texts::default();
        while let Ok(mut q) = asked.recv() {
            while let Ok(newer) = asked.try_recv() {
                q = newer;
            }
            let hits = texts.search(&q);
            if found.send(Msg::Found(q.filter, hits)).is_err() {
                break;
            }
        }
    });
    let changes = tx;
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if res.is_ok_and(|e| !matches!(e.kind, notify::EventKind::Access(_))) {
            let _ = changes.send(Msg::Changed);
            let _ = relist.send(());
        }
    })
    .context("watching files")?;
    let mut watched: HashSet<PathBuf> = HashSet::new();
    let mut watch = |dir: &Path, watcher: &mut notify::RecommendedWatcher, most: usize| {
        if watched.len() < most && watched.insert(dir.to_path_buf()) {
            let _ = watcher.watch(dir, RecursiveMode::NonRecursive);
        }
    };
    if let Some(dir) = list.parent() {
        watch(dir, &mut watcher, usize::MAX);
    }
    // The repository's top folder, not all of it: a recursive watch of target/ alone takes thousands of watches.
    if let Some(dir) = &root {
        watch(dir, &mut watcher, usize::MAX);
    }

    terminal::enable_raw_mode()?;
    let _restore = Restore;
    execute!(io::stdout(), terminal::EnterAlternateScreen, EnableMouseCapture, cursor::Hide)?;
    let mut term: Terminal<CrosstermBackend<Stdout>> = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut docs = Docs::with_root(root);
    loop {
        docs.ingest(&fs::read_to_string(&list).unwrap_or_default());
        docs.refresh();
        // The folders of the agent's files and of the open file, so that their changes redraw at once; then those of
        // the other files, within WATCH_DIRS.
        let open = docs.open.and_then(|o| docs.entries.get(o));
        for e in docs.entries.iter().filter(|e| e.by_agent).chain(open) {
            if let Some(dir) = e.path.parent() {
                watch(dir, &mut watcher, usize::MAX);
            }
        }
        for dir in docs.entries.iter().filter_map(|e| e.path.parent()) {
            watch(dir, &mut watcher, WATCH_DIRS);
        }
        if let Some(q) = docs.search_wanted() {
            let _ = ask.send(q);
        }
        term.draw(|f| {
            let area = f.area();
            docs.draw(area, f.buffer_mut(), now_secs());
        })?;
        // While a selection is held at the open file's edge, it scrolls on without a mouse event.
        let mut msg = match docs.edge_due() {
            Some(due) => match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
                Ok(msg) => msg,
                Err(RecvTimeoutError::Timeout) => {
                    docs.edge_tick(Instant::now());
                    continue;
                }
                Err(e @ RecvTimeoutError::Disconnected) => return Err(e.into()),
            },
            None => rx.recv()?,
        };
        loop {
            match msg {
                Msg::Term(Event::Key(k)) if k.kind != KeyEventKind::Release => match docs.key(k) {
                    Outcome::Quit => return Ok(()),
                    Outcome::Copy(text) => osc52(&text),
                    Outcome::Redraw => {}
                },
                Msg::Term(Event::Mouse(m)) => {
                    if let Outcome::Copy(text) = docs.mouse(m) {
                        osc52(&text);
                    }
                }
                Msg::Files(found, titles) => {
                    docs.add_files(found);
                    docs.set_titles(titles);
                }
                Msg::Found(filter, hits) => docs.found(filter, hits),
                Msg::Term(_) | Msg::Changed => {}
            }
            // Take whatever else is waiting before drawing, so a burst of changes draws once.
            match rx.try_recv() {
                Ok(next) => msg = next,
                Err(_) => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list_line(path: &Path, cwd: &Path, t: f64) -> String {
        format!("{}\n", serde_json::json!({ "path": path, "cwd": cwd, "t": t }))
    }

    /// Writes a file last modified `t` seconds after 1970.
    fn write_at(path: &Path, text: &str, t: u64) {
        fs::write(path, text).unwrap();
        let f = fs::File::options().write(true).open(path).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs(t)).unwrap();
    }

    fn screen(docs: &mut Docs, w: u16, h: u16) -> Vec<String> {
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        docs.draw(area, &mut buf, 1000.0);
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_owned()).collect::<String>().trim_end().to_owned())
            .collect()
    }

    #[test]
    fn following_opens_the_latest_write_and_esc_lists_it_first() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        write_at(&w.join("a.md"), "# Alpha\n\nfirst file", 990);
        write_at(&w.join("b.md"), "# Beta\n\nsecond file", 995);
        let mut docs = Docs::new();
        let mut list = list_line(&w.join("a.md"), w, 990.0);
        docs.ingest(&list);
        list += &list_line(&w.join("b.md"), w, 995.0);
        docs.ingest(&list);
        let rows = screen(&mut docs, 40, 10);
        assert_eq!(rows[0], " /b.md · 1 of 2 · following · Esc lists");
        assert!(rows[1].starts_with("▾ b.md") && rows[1].ends_with("now"), "{rows:?}");
        assert!(rows.iter().any(|r| r.contains("Beta")), "{rows:?}");
        // Esc goes back to the list: both headers, b.md highlighted, and following goes on.
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 40, 10);
        assert_eq!(rows[0], " docs · 2 · following");
        assert!(rows[1].starts_with("▸ b.md") && rows[2].starts_with("▸ a.md"), "{rows:?}");
        assert_eq!((docs.open, docs.sel), (None, 0));

        // a.md is written again: it moves above b.md, and following opens it, alone, filling the pane.
        write_at(&w.join("a.md"), "# Alpha\n\nfirst file", 999);
        list += &list_line(&w.join("a.md"), w, 999.0);
        docs.ingest(&list);
        assert_eq!(labels(&docs), ["a.md", "b.md"]);
        let rows = screen(&mut docs, 40, 10);
        assert_eq!(rows[0], " /a.md · 1 of 2 · following · Esc lists");
        assert!(rows[1].starts_with("▾ a.md") && rows.iter().any(|r| r.contains("Alpha")), "{rows:?}");
        assert!(!rows.iter().any(|r| r.contains("b.md")), "no other header: {rows:?}");
    }

    #[test]
    fn choosing_a_section_stops_following_and_marks_changes() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        write_at(&w.join("a.md"), "# A", 990);
        write_at(&w.join("b.md"), "# B", 991);
        let mut docs = Docs::new();
        let mut list = list_line(&w.join("a.md"), w, 990.0) + &list_line(&w.join("b.md"), w, 991.0);
        docs.ingest(&list);
        // Following shows b.md alone; Esc goes back to the list.
        screen(&mut docs, 40, 8);
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 40, 8);
        // A click on a.md's header opens it, filling the pane, and stops following.
        let (x, y) = cell_of(&rows, "a.md");
        docs.mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), x, y));
        assert_eq!((docs.open, docs.following), (Some(1), false));
        // b.md changes on disk and in the list: a.md stays open, and back in the list b.md's header has ●.
        std::thread::sleep(Duration::from_millis(20));
        fs::write(w.join("b.md"), "# B again").unwrap();
        list += &list_line(&w.join("b.md"), w, 998.0);
        docs.ingest(&list);
        let rows = screen(&mut docs, 40, 8);
        assert!(rows[1].starts_with("▾ a.md"), "{rows:?}");
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 40, 8);
        assert!(rows[1].starts_with("▸ b.md") && rows[1].contains("●"), "{rows:?}");
        assert!(!rows[2].contains("●"), "{rows:?}");
        // f follows again: b.md opens.
        docs.key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
        assert_eq!(docs.open, Some(0));
    }

    #[test]
    fn deleted_files_and_x_leave_the_list() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        for (f, t) in [("a.md", 990), ("b.md", 991), ("c.md", 995)] {
            write_at(&w.join(f), "x", t);
        }
        let mut docs = Docs::new();
        let list: String =
            ["a.md", "b.md", "c.md"].iter().enumerate().map(|(i, f)| list_line(&w.join(f), w, i as f64)).collect();
        docs.ingest(&list);
        assert_eq!(docs.open, Some(0)); // c.md
        fs::remove_file(w.join("c.md")).unwrap();
        docs.refresh();
        assert_eq!(docs.entries.iter().map(|e| e.label.as_str()).collect::<Vec<_>>(), ["b.md", "a.md"]);
        assert_eq!(docs.open, None);
        docs.sel = 1;
        docs.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        assert_eq!(docs.entries.len(), 1);
        assert_eq!(docs.sel, 0);
    }

    fn mouse_at(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
        MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    /// The screen cell where `word` starts.
    fn cell_of(rows: &[String], word: &str) -> (u16, u16) {
        let (row, line) = rows.iter().enumerate().find(|(_, l)| l.contains(word)).expect(word);
        (line[..line.find(word).unwrap()].chars().count() as u16, row as u16)
    }

    /// A docs pane showing one file, open.
    fn one_file(text: &str) -> (tempfile::TempDir, Docs, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.md"), text).unwrap();
        let mut docs = Docs::new();
        docs.ingest(&list_line(&dir.path().join("a.md"), dir.path(), 999.0));
        let rows = screen(&mut docs, 40, 10);
        (dir, docs, rows)
    }

    #[test]
    fn dragging_in_the_open_file_copies_it_and_it_stays_selected() {
        let (_dir, mut docs, rows) = one_file("alpha beta\n\ngamma delta\n");
        let (bx, by) = cell_of(&rows, "beta");
        let (dx, dy) = cell_of(&rows, "delta");
        let left = MouseButton::Left;
        assert_eq!(docs.mouse(mouse_at(MouseEventKind::Down(left), bx, by)), Outcome::Redraw);
        assert!(!docs.following, "selecting stops following");
        docs.mouse(mouse_at(MouseEventKind::Drag(left), dx + 4, dy));
        let copied = docs.mouse(mouse_at(MouseEventKind::Up(left), dx + 4, dy));
        assert_eq!(copied, Outcome::Copy("beta\n\ngamma delta".into()));

        // It stays highlighted, the title says how to copy it again, and Ctrl+c does.
        let area = Rect::new(0, 0, 40, 10);
        let mut buf = Buffer::empty(area);
        docs.draw(area, &mut buf, 1000.0);
        assert!(buf[(bx, by)].modifier.contains(Modifier::REVERSED));
        assert!(!buf[(bx - 1, by)].modifier.contains(Modifier::REVERSED));
        assert_eq!(screen(&mut docs, 40, 10)[0], " Ctrl+c copy · Esc clear");
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(docs.key(ctrl_c), Outcome::Copy("beta\n\ngamma delta".into()));
        // Esc clears it; then Ctrl+c does nothing, and never closes the pane.
        docs.key(key(KeyCode::Esc));
        assert!(docs.selection.is_none());
        assert_eq!(docs.key(ctrl_c), Outcome::Redraw);
    }

    /// Thirty short paragraphs: rendered line `2k` is `line{k:02}`, and the lines between are blank.
    fn long_text() -> String {
        (0..30).map(|i| format!("line{i:02}\n\n")).collect()
    }

    #[test]
    fn dragging_to_the_bottom_edge_scrolls_while_held() {
        // 40 by 10: the title, the header, and the text on rows 2 to 9.
        let (_dir, mut docs, rows) = one_file(&long_text());
        let left = MouseButton::Left;
        let (x, y) = cell_of(&rows, "line01");
        docs.mouse(mouse_at(MouseEventKind::Down(left), x, y));
        // The server sends a pointer below the pane as its last row, 9: the file scrolls a line at once.
        docs.mouse(mouse_at(MouseEventKind::Drag(left), 39, 9));
        assert_eq!(docs.scroll_top(), 1);
        let due = docs.edge_due().expect("held at the edge");
        // Before it's due, nothing; then each tick scrolls a line, with no mouse event.
        docs.edge_tick(due - Duration::from_millis(1));
        assert_eq!(docs.scroll_top(), 1);
        for k in 0..20 {
            docs.edge_tick(due + EDGE_SCROLL_EVERY * k);
        }
        assert_eq!(docs.scroll_top(), 21);
        // Back in the text, the scrolling stops, and the selection's end follows the pointer: line 26 is line13.
        docs.mouse(mouse_at(MouseEventKind::Drag(left), 39, 7));
        assert!(docs.edge_due().is_none());
        docs.edge_tick(due + EDGE_SCROLL_EVERY * 100);
        assert_eq!(docs.scroll_top(), 21);
        let want = (1..=13).map(|i| format!("line{i:02}")).collect::<Vec<_>>().join("\n\n");
        assert_eq!(docs.mouse(mouse_at(MouseEventKind::Up(left), 39, 7)), Outcome::Copy(want));
        assert!(docs.edge_due().is_none());
    }

    #[test]
    fn dragging_onto_the_header_scrolls_up_and_stops_at_the_top() {
        let (_dir, mut docs, _) = one_file(&long_text());
        docs.scroll_by(4);
        let rows = screen(&mut docs, 40, 10);
        let left = MouseButton::Left;
        let (x, y) = cell_of(&rows, "line04");
        docs.mouse(mouse_at(MouseEventKind::Down(left), x, y));
        docs.mouse(mouse_at(MouseEventKind::Drag(left), x, 1));
        assert_eq!(docs.scroll_top(), 3);
        let due = docs.edge_due().expect("held at the edge");
        for k in 0..10 {
            docs.edge_tick(due + EDGE_SCROLL_EVERY * k);
        }
        assert_eq!(docs.scroll_top(), 0);
        assert!(docs.edge_due().is_none(), "at the top, the timer stops");
        // From the top of the file to where the drag started, at the "l" of line04.
        let Outcome::Copy(text) = docs.mouse(mouse_at(MouseEventKind::Up(left), x, 1)) else { panic!("no copy") };
        assert_eq!(text, "line00\n\nline01\n\nline02\n\nline03\n\nl");
    }

    #[test]
    fn a_click_in_the_text_selects_nothing() {
        let (_dir, mut docs, rows) = one_file("alpha beta\n");
        let (x, y) = cell_of(&rows, "beta");
        docs.mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), x, y));
        assert_eq!(docs.mouse(mouse_at(MouseEventKind::Up(MouseButton::Left), x, y)), Outcome::Redraw);
        assert!(docs.selection.is_none());
    }

    #[test]
    fn v_selects_lines_from_the_top_and_y_copies_them() {
        let (_dir, mut docs, _) = one_file("one\n\ntwo\n\nthree\n");
        docs.key(key(KeyCode::Char('v')));
        assert_eq!(screen(&mut docs, 40, 10)[0], " j/k extend · y copy · Esc cancel");
        docs.key(key(KeyCode::Char('j')));
        docs.key(key(KeyCode::Char('j')));
        assert_eq!(docs.key(key(KeyCode::Char('y'))), Outcome::Copy("one\n\ntwo".into()));
        assert!(docs.selection.is_none(), "copying lines ends the selection");
        // Esc cancels without copying.
        docs.key(key(KeyCode::Char('V')));
        docs.key(key(KeyCode::Esc));
        assert!(docs.selection.is_none());
    }

    #[test]
    fn v_after_a_find_starts_at_the_found_line() {
        let (_dir, mut docs, _) = one_file("one\n\ntwo\n\nthree\n");
        screen(&mut docs, 40, 10);
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "two");
        screen(&mut docs, 40, 10);
        docs.key(key(KeyCode::Enter));
        screen(&mut docs, 40, 10);
        docs.key(key(KeyCode::Char('v')));
        docs.key(key(KeyCode::Char('j')));
        docs.key(key(KeyCode::Char('j')));
        assert_eq!(docs.key(key(KeyCode::Char('y'))), Outcome::Copy("two\n\nthree".into()));
    }

    #[test]
    fn the_selection_clears_when_the_file_changes_or_another_opens() {
        let (dir, mut docs, _) = one_file("one\n");
        docs.key(key(KeyCode::Char('v')));
        std::thread::sleep(Duration::from_millis(20));
        fs::write(dir.path().join("a.md"), "one, changed\n").unwrap();
        screen(&mut docs, 40, 10);
        assert!(docs.selection.is_none());
        // During a line selection Enter copies it, rather than closing the section.
        docs.key(key(KeyCode::Char('v')));
        assert_eq!(docs.key(key(KeyCode::Enter)), Outcome::Copy("one, changed".into()));
        assert_eq!(docs.open, Some(0));
        // Closing the section (Enter, with nothing selected) clears a mouse selection.
        let rows = screen(&mut docs, 40, 10);
        let (x, y) = cell_of(&rows, "changed");
        docs.mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), x, y));
        docs.mouse(mouse_at(MouseEventKind::Drag(MouseButton::Left), x + 3, y));
        docs.mouse(mouse_at(MouseEventKind::Up(MouseButton::Left), x + 3, y));
        assert!(docs.selection.is_some());
        docs.key(key(KeyCode::Enter));
        screen(&mut docs, 40, 10);
        assert_eq!(docs.open, None);
        assert!(docs.selection.is_none());
    }

    /// A folder of Markdown files, `a.md` changed longest ago, each one second after the last.
    fn folder(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let base = SystemTime::now() - Duration::from_secs(1000);
        let paths: Vec<PathBuf> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let p = dir.path().join(n);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(&p, format!("# {n}\n\nThe text of {n}.\n")).unwrap();
                let f = fs::File::options().write(true).open(&p).unwrap();
                f.set_modified(base + Duration::from_secs(i as u64)).unwrap();
                p
            })
            .collect();
        (dir, paths)
    }

    fn labels(docs: &Docs) -> Vec<&str> {
        docs.entries.iter().map(|e| e.label.as_str()).collect()
    }

    /// The issue's example: docs/plans/a.md modified first, then docs/cli/c.md, then docs/plans/b.md.
    #[test]
    fn the_list_is_by_folder_then_last_modified_and_a_modified_file_moves_up() {
        let (dir, paths) = folder(&["README.md", "docs/plans/a.md", "docs/cli/c.md", "docs/plans/b.md", "notes.md"]);
        let mut docs = Docs::with_root(Some(dir.path().to_path_buf()));
        docs.add_files(paths.clone());
        docs.following = false;
        // The top folder's files go last.
        assert_eq!(labels(&docs), ["docs/cli/c.md", "docs/plans/b.md", "docs/plans/a.md", "notes.md", "README.md"]);
        let rows = screen(&mut docs, 40, 8);
        assert_eq!(rows[0], " docs · 5 · f follows");
        assert!(rows[1].starts_with("▸ docs/cli/c.md") && rows[2].starts_with("▸ docs/plans/b.md"), "{rows:?}");
        assert_eq!(docs.sel, 0, "the highlight starts at the top");

        // a.md is modified, by anyone: it goes above b.md. The highlight stays on b.md.
        docs.key(key(KeyCode::Char('j')));
        fs::write(&paths[1], "# Changed").unwrap();
        docs.refresh();
        assert_eq!(labels(&docs), ["docs/cli/c.md", "docs/plans/a.md", "docs/plans/b.md", "notes.md", "README.md"]);
        assert_eq!(docs.entries[docs.sel].path, paths[3]);

        // The same with b.md open: it stays open, and a click where a header was drawn still means that file.
        docs.key(key(KeyCode::Enter));
        screen(&mut docs, 40, 8);
        write_at(&paths[3], "# Changed too", now_secs() as u64 + 10);
        docs.refresh();
        assert_eq!(labels(&docs)[1], "docs/plans/b.md");
        assert_eq!(docs.open, Some(1));
        assert_eq!(docs.header_rows, [(1, 1)]);
    }

    #[test]
    fn an_issue_queue_lists_todo_then_doing_then_done() {
        let names = ["CLAUDE.md", "done/a.md", "doing/b.md", "done/c.md", "todo/d.md", "notes/e.md", "todo/f.md"];
        let (dir, paths) = folder(&names);
        let mut docs = Docs::with_root(Some(dir.path().to_path_buf()));
        docs.add_files(paths.clone());
        docs.following = false;
        let sorted = ["todo/f.md", "todo/d.md", "doing/b.md", "done/c.md", "done/a.md", "notes/e.md", "CLAUDE.md"];
        assert_eq!(labels(&docs), sorted);

        // The poller moves f.md to doing/. Its modification time stays, and is later than b.md's.
        let moved = dir.path().join("doing/f.md");
        fs::rename(&paths[6], &moved).unwrap();
        docs.refresh();
        docs.add_files(vec![moved]);
        assert_eq!(labels(&docs)[..4], ["todo/d.md", "doing/f.md", "doing/b.md", "done/c.md"]);

        // t: the folders are in the same order.
        docs.key(key(KeyCode::Char('t')));
        let rows = screen(&mut docs, 40, 12);
        for (row, start) in rows[1..].iter().zip(["▸ todo/", "▸ doing/", "▸ done/", "▸ notes/", "▸ CLAUDE.md"])
        {
            assert!(row.starts_with(start), "{rows:?}");
        }
    }

    /// Without all three of the queue's folders, the order is alphabetical.
    #[test]
    fn a_folder_with_only_todo_and_done_is_no_issue_queue() {
        let (dir, paths) = folder(&["todo/a.md", "done/b.md", "README.md"]);
        let mut docs = Docs::with_root(Some(dir.path().to_path_buf()));
        docs.add_files(paths);
        assert_eq!(labels(&docs), ["done/b.md", "todo/a.md", "README.md"]);
    }

    #[test]
    fn the_agents_files_go_into_their_folders() {
        let (dir, paths) = folder(&["a.md", "docs/b.md", "c.md", "new.md"]);
        let w = dir.path();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        // The agent wrote new.md; then the folder is listed.
        let mut list = list_line(&paths[3], w, 990.0);
        docs.ingest(&list);
        docs.add_files(paths[..3].to_vec());
        assert_eq!(labels(&docs), ["docs/b.md", "new.md", "c.md", "a.md"]);
        assert_eq!(docs.open, Some(1), "following opened the agent's file, and it's still open");
        let rows = screen(&mut docs, 40, 12);
        assert!(!rows.iter().any(|r| r.contains('●')), "listed files aren't new: {rows:?}");

        // The agent writes a.md, one of the folder's: it goes first among its folder's and opens.
        fs::write(&paths[0], "# A again").unwrap();
        list += &list_line(&paths[0], w, 995.0);
        docs.ingest(&list);
        assert_eq!(labels(&docs), ["docs/b.md", "a.md", "new.md", "c.md"]);
        assert_eq!(docs.open, Some(1));
        // A file found by a later listing goes into its folder too, and the open file stays open.
        let later = w.join("docs/later.md");
        fs::write(&later, "# Later").unwrap();
        docs.add_files(vec![later, paths[1].clone()]);
        assert_eq!(labels(&docs), ["docs/later.md", "docs/b.md", "a.md", "new.md", "c.md"]);
        assert_eq!(docs.open, Some(2));

        // x drops c.md, and listing again doesn't bring it back; Backspace does, in its place, and so does the
        // agent writing it.
        docs.key(key(KeyCode::Esc));
        docs.sel = 4;
        docs.key(key(KeyCode::Char('x')));
        docs.add_files(paths.clone());
        assert!(!labels(&docs).contains(&"c.md"));
        docs.key(key(KeyCode::Backspace));
        assert_eq!(labels(&docs)[4], "c.md");
        docs.sel = 4;
        docs.key(key(KeyCode::Char('x')));
        list += &list_line(&paths[2], w, 999.0);
        docs.ingest(&list);
        assert!(labels(&docs).contains(&"c.md"));
    }

    #[test]
    fn with_many_files_the_list_scrolls_and_an_open_file_fills_the_pane() {
        let names: Vec<String> = (0..30).map(|i| format!("f{i:02}.md")).collect();
        let (dir, paths) = folder(&names.iter().map(String::as_str).collect::<Vec<_>>());
        let mut docs = Docs::with_root(Some(dir.path().to_path_buf()));
        docs.add_files(paths);
        // Nothing open: a list. j moves the highlight, and the list scrolls to keep it on screen.
        let rows = screen(&mut docs, 40, 10);
        assert!(rows[1].starts_with("▸ f29.md") && rows[9].starts_with("▸ f21.md"), "{rows:?}");
        for _ in 0..12 {
            docs.key(key(KeyCode::Char('j')));
        }
        assert_eq!((docs.sel, docs.open), (12, None));
        let rows = screen(&mut docs, 40, 10);
        assert!(rows[9].starts_with("▸ f17.md"), "the highlighted header at the bottom: {rows:?}");

        // Enter opens f17.md: it fills the pane, its header under the title line and its text to the bottom row,
        // with no other header above or below.
        let long: String = (1..=40).map(|k| format!("- item {k}\n")).collect();
        fs::write(dir.path().join("f17.md"), long).unwrap();
        docs.key(key(KeyCode::Enter));
        let rows = screen(&mut docs, 40, 22);
        assert_eq!(rows[0], " docs · 30 · f follows · Esc lists");
        assert!(rows[1].starts_with("▾ f17.md") && rows[2].contains("item 1"), "{rows:?}");
        assert!(rows[21].contains("item 20"), "20 rows of text: {rows:?}");
        assert!(rows[2..].iter().all(|r| !r.starts_with('▸')), "no other header: {rows:?}");
        // e doesn't edit: it isn't a key, and says so.
        assert_eq!(docs.key(key(KeyCode::Char('e'))), Outcome::Redraw);
        assert_eq!(screen(&mut docs, 50, 22)[0], " \"e\" isn't a key here · ⌫ back · Ctrl+t ← leaves");
        // Tab opens the next file, f16.md, filling the pane in turn; Esc goes back to the list, f16.md highlighted.
        docs.key(key(KeyCode::Tab));
        assert!(screen(&mut docs, 40, 22)[1].starts_with("▾ f16.md"));
        docs.key(key(KeyCode::Esc));
        assert_eq!((docs.open, docs.sel), (None, 13));
        assert!(screen(&mut docs, 40, 22).iter().any(|r| r.starts_with("▸ f16.md")));
    }

    fn typed(docs: &mut Docs, text: &str) -> Vec<Outcome> {
        text.chars().map(|c| docs.key(key(KeyCode::Char(c)))).collect()
    }

    #[test]
    fn slash_filters_the_headers_best_match_first_and_enter_opens_one() {
        let (dir, paths) =
            folder(&["README.md", "docs/findings/agent-hooks.md", "docs/plans/agent-pane.md", "notes.md"]);
        let mut docs = Docs::with_root(Some(dir.path().to_path_buf()));
        docs.add_files(paths);
        assert_eq!(
            labels(&docs),
            ["docs/findings/agent-hooks.md", "docs/plans/agent-pane.md", "notes.md", "README.md"]
        );
        docs.key(key(KeyCode::Enter));
        assert_eq!(docs.open, Some(0), "agent-hooks.md is open");
        docs.key(key(KeyCode::Esc));

        // `/` in the list: typing narrows it. Both "agent" files match, the earlier match first.
        docs.key(key(KeyCode::Char('/')));
        assert_eq!(docs.open, None);
        assert_eq!(screen(&mut docs, 40, 8)[0], " /▏ · 4 of 4 · Enter opens · Esc cancels");
        typed(&mut docs, "agent");
        let rows = screen(&mut docs, 50, 8);
        assert_eq!(rows[0], " /agent▏ · 2 of 4 · Enter opens · Esc cancels");
        assert!(rows[1].starts_with("▸ docs/plans/agent-pane.md"), "{rows:?}");
        assert!(rows[2].starts_with("▸ docs/findings/agent-hooks.md"), "{rows:?}");
        assert_eq!(rows[3], "", "{rows:?}");
        assert_eq!(docs.sel, 1, "the best match is highlighted");
        // Every letter types, q included; Enter with no match does nothing; Backspace takes the letter back.
        assert_eq!(typed(&mut docs, "q"), [Outcome::Redraw]);
        assert_eq!(screen(&mut docs, 50, 8)[1], " (no match)");
        docs.key(key(KeyCode::Enter));
        assert!(docs.typing.is_some());
        docs.key(key(KeyCode::Backspace));

        // ↓ and Enter open the second match and keep the filter; Tab moves only among the matches.
        docs.key(key(KeyCode::Down));
        docs.key(key(KeyCode::Enter));
        let rows = screen(&mut docs, 50, 8);
        assert_eq!(rows[0], " /agent · 2 of 4 · Esc lists");
        assert!(rows[1].starts_with("▾ docs/findings/agent-hooks.md"), "{rows:?}");
        docs.key(key(KeyCode::Tab));
        assert_eq!(docs.open, Some(0), "Tab stays on the last match");
        docs.key(key(KeyCode::BackTab));
        assert_eq!(docs.open, Some(1), "Shift+Tab opens the plan");

        // Esc goes back to the two matches, the plan highlighted; Esc again clears the filter.
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 50, 8);
        assert_eq!(rows[0], " /agent · 2 of 4 · Esc clears");
        assert!(rows[1].starts_with("▸ docs/plans/agent-pane.md") && rows[3].is_empty(), "{rows:?}");
        assert_eq!((docs.open, docs.sel), (None, 1));
        docs.key(key(KeyCode::Esc));
        assert_eq!(screen(&mut docs, 50, 8)[0], " docs · 4 · f follows");
        // f clears a filter too, as the agent's next file might not match it.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "readme");
        docs.key(key(KeyCode::Enter));
        assert_eq!(docs.open, Some(3));
        docs.key(key(KeyCode::Char('f')));
        assert!(docs.filter.is_empty() && docs.following);
    }

    #[test]
    fn esc_while_typing_brings_back_the_open_file_and_following() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        for (f, t) in [("a.md", 990), ("b.md", 991), ("c.md", 995)] {
            write_at(&w.join(f), "x", t);
        }
        let mut docs = Docs::new();
        let mut list = list_line(&w.join("a.md"), w, 990.0) + &list_line(&w.join("b.md"), w, 991.0);
        docs.ingest(&list);
        assert_eq!((docs.open, docs.following), (Some(0), true), "b.md, followed");
        // `/` over the open file finds in it, and stops following; Esc follows again.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "a");
        assert_eq!((docs.open, docs.following), (Some(0), false));
        docs.key(key(KeyCode::Esc));
        assert_eq!((docs.open, docs.following, docs.find.is_none()), (Some(0), true, true));
        // From the list, `/` filters it.
        docs.key(key(KeyCode::Esc));
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "a");
        assert_eq!((docs.open, docs.following), (None, false));
        // The agent writes c.md while the filter is typed: it doesn't match, so it waits, hidden.
        list += &list_line(&w.join("c.md"), w, 995.0);
        docs.ingest(&list);
        assert_eq!(docs.open, None);
        let rows = screen(&mut docs, 40, 8);
        assert!(rows[1].starts_with("▸ a.md") && !rows.iter().any(|r| r.contains("c.md")), "{rows:?}");
        // Esc: following again, so c.md, the file written last, opens.
        docs.key(key(KeyCode::Esc));
        assert_eq!(labels(&docs), ["c.md", "b.md", "a.md"]);
        assert_eq!((docs.open, docs.following), (Some(0), true));
        // Without following, Esc brings back what showed: the list. (Esc first shows every header, not only c.md,
        // so that Tab can move to b.md.)
        docs.key(key(KeyCode::Esc));
        docs.key(key(KeyCode::Tab));
        assert_eq!((docs.open, docs.following), (Some(1), false), "b.md");
        docs.key(key(KeyCode::Esc));
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "a");
        docs.key(key(KeyCode::Esc));
        assert_eq!((docs.open, docs.following), (None, false));
    }

    #[test]
    fn following_shows_the_file_written_last_alone() {
        let (dir, paths) = folder(&["README.md", "docs/cli/README.md", "docs/plans/x.md", "notes.md"]);
        let w = dir.path();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths.clone());
        // Nothing written yet: the whole list, nothing open, nothing filtered.
        assert_eq!((docs.shown().len(), docs.open), (4, None));
        assert_eq!(screen(&mut docs, 60, 8)[0], " docs · 4 · following");

        // The agent writes the plan: it opens alone, with every row, and the title reads as a filter for it.
        let t = now_secs();
        let mut list = list_line(&paths[2], w, t);
        docs.ingest(&list);
        let rows = screen(&mut docs, 60, 8);
        assert_eq!(rows[0], " /x.md · 1 of 4 · following · Esc lists");
        assert!(rows[1].starts_with("▾ docs/plans/x.md"), "{rows:?}");
        assert!(rows[2..].iter().all(|r| !r.starts_with('▸')), "no other header: {rows:?}");

        // README.md, exactly: docs/cli/README.md has its letters in order, and still doesn't show.
        list += &list_line(&paths[0], w, t + 1.0);
        docs.ingest(&list);
        let rows = screen(&mut docs, 60, 8);
        assert_eq!(rows[0], " /README.md · 1 of 4 · following · Esc lists");
        assert!(rows[1].starts_with("▾ README.md") && !rows.iter().any(|r| r.contains("docs/cli")), "{rows:?}");

        // Esc goes back to every file, README.md highlighted; following goes on, so the next write is alone again.
        docs.key(key(KeyCode::Esc));
        assert_eq!(screen(&mut docs, 60, 8)[0], " docs · 4 · following");
        assert_eq!((docs.shown().len(), docs.open), (4, None));
        assert_eq!(docs.entries[docs.sel].label, "README.md");
        list += &list_line(&paths[2], w, t + 2.0);
        docs.ingest(&list);
        assert_eq!(docs.shown(), [docs.open.unwrap()]);
        assert_eq!(docs.entries[docs.open.unwrap()].label, "docs/plans/x.md");

        // Tab stops following and keeps the filter: the agent's next write doesn't move it.
        docs.key(key(KeyCode::Tab));
        assert_eq!(screen(&mut docs, 60, 8)[0], " /x.md · 1 of 4 · Esc lists");
        list += &list_line(&paths[0], w, t + 3.0);
        docs.ingest(&list);
        assert_eq!(docs.entries[docs.open.unwrap()].label, "docs/plans/x.md");
        // f follows again: the file written last, alone.
        docs.key(key(KeyCode::Char('f')));
        assert_eq!(screen(&mut docs, 60, 8)[0], " /README.md · 1 of 4 · following · Esc lists");

        // `/` finds in the open file; Esc brings back what showed, following or not.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "notes");
        assert_eq!(screen(&mut docs, 60, 8)[0], " /notes▏ · no match · Enter keeps · Esc cancels");
        docs.key(key(KeyCode::Esc));
        assert_eq!(screen(&mut docs, 60, 8)[0], " /README.md · 1 of 4 · following · Esc lists");
        docs.key(key(KeyCode::Tab));
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "n");
        docs.key(key(KeyCode::Esc));
        assert_eq!(screen(&mut docs, 60, 8)[0], " /README.md · 1 of 4 · Esc lists");

        // x drops the file, and the filter goes with it rather than leaving "(no match)". Backspace brings both back.
        docs.key(key(KeyCode::Char('x')));
        assert_eq!(screen(&mut docs, 60, 8)[0], " dropped README.md · ⌫ brings it back");
        assert_eq!(docs.shown().len(), 3);
        docs.key(key(KeyCode::Backspace));
        assert_eq!(screen(&mut docs, 60, 8)[0], " /README.md · 1 of 4 · Esc lists");
    }

    /// Runs the text searches the filter asks for, as the search thread does.
    fn settle(docs: &mut Docs) {
        let mut texts = search::Texts::default();
        while let Some(q) = docs.search_wanted() {
            let hits = texts.search(&q);
            docs.found(q.filter, hits);
        }
    }

    /// The walk-through in docs/plans/2026-12-12-docs-pane-back-and-search.md: a reply typed into the docs pane
    /// by mistake drops the plan and opens another; Backspace twice brings it back.
    #[test]
    fn backspace_undoes_a_reply_typed_into_the_docs_pane() {
        let (dir, paths) = folder(&["docs/plans/older.md", "docs/plans/other.md", "README.md"]);
        let w = dir.path();
        let plan = w.join("docs/plans/2026-12-12-x.md");
        fs::write(&plan, "# The plan\n\nStep one: add the button.\n").unwrap();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths);
        docs.ingest(&list_line(&plan, w, now_secs()));
        let rows = screen(&mut docs, 60, 10);
        assert_eq!(rows[0], " /2026-12-12-x.md · 1 of 4 · following · Esc lists");

        // A click in its text, to copy a line: following stops, and the keys now come here.
        let (x, y) = cell_of(&rows, "button");
        docs.mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), x, y));
        docs.mouse(mouse_at(MouseEventKind::Up(MouseButton::Left), x, y));
        // "fix docs/plans", then Enter: f follows (the same plan), i isn't a key, x drops the plan.
        docs.key(key(KeyCode::Char('f')));
        docs.key(key(KeyCode::Char('i')));
        assert_eq!(screen(&mut docs, 60, 10)[0], " \"i\" isn't a key here · ⌫ back · Ctrl+t ← leaves");
        docs.key(key(KeyCode::Char('x')));
        assert_eq!(screen(&mut docs, 60, 10)[0], " dropped 2026-12-12-x.md · ⌫ brings it back");
        typed(&mut docs, " docs/plans");
        docs.key(key(KeyCode::Enter));
        assert_eq!(screen(&mut docs, 60, 10)[0], " /plans · 2 of 3 · Esc lists");
        assert_eq!(docs.entries[docs.open.unwrap()].label, "docs/plans/other.md");
        assert!(!docs.entries.iter().any(|e| e.path == plan), "the plan is gone");

        // Backspace: the list as it was before `/`; again: the plan, back in the list, alone, as before x.
        docs.key(key(KeyCode::Backspace));
        assert_eq!((docs.open, docs.filter.as_str()), (None, ""));
        docs.key(key(KeyCode::Backspace));
        let rows = screen(&mut docs, 60, 10);
        assert_eq!(rows[0], " /2026-12-12-x.md · 1 of 4 · Esc lists");
        assert!(rows[1].starts_with("▾ docs/plans/2026-12-12-x.md"), "{rows:?}");
        assert!(rows.iter().any(|r| r.contains("Step one: add the button.")), "{rows:?}");
        assert!(!docs.following, "going back stops following");
        // Before the agent wrote it, nothing was open; before that, nothing to go back to.
        docs.key(key(KeyCode::Backspace));
        assert_eq!(docs.open, None);
        docs.key(key(KeyCode::Backspace));
        assert_eq!(screen(&mut docs, 60, 10)[0], " nothing to go back to");
    }

    #[test]
    fn backspace_goes_back_from_the_agents_next_file() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        for f in ["a.md", "b.md", "c.md"] {
            fs::write(w.join(f), format!("# {f}\n")).unwrap();
        }
        let mut docs = Docs::new();
        let mut list = list_line(&w.join("a.md"), w, 990.0);
        docs.ingest(&list);
        list += &list_line(&w.join("b.md"), w, 991.0);
        docs.ingest(&list);
        assert_eq!(screen(&mut docs, 40, 6)[0], " /b.md · 1 of 2 · following · Esc lists");
        // Backspace: a.md again, alone; following stops, so the agent's next file doesn't move it.
        docs.key(key(KeyCode::Backspace));
        assert_eq!(screen(&mut docs, 40, 6)[0], " /a.md · 1 of 2 · Esc lists");
        list += &list_line(&w.join("c.md"), w, 992.0);
        docs.ingest(&list);
        assert_eq!(screen(&mut docs, 40, 6)[0], " /a.md · 1 of 3 · Esc lists");
    }

    /// `f` follows the agent: a file you write yourself, however new, doesn't outrank the agent's last one.
    #[test]
    fn f_opens_the_agents_newest_file_not_a_newer_one_of_yours() {
        let (dir, paths) = folder(&["docs/old.md", "README.md"]);
        let w = dir.path();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths);
        // No agent has written anything: f opens the file changed last, README.md.
        docs.key(key(KeyCode::Char('f')));
        assert_eq!(screen(&mut docs, 50, 8)[0], " /README.md · 1 of 2 · following · Esc lists");

        // Claude writes x.md, ten minutes ago; then you create notes.md, which a later listing finds.
        let x = w.join("docs/plans/x.md");
        fs::create_dir_all(x.parent().unwrap()).unwrap();
        fs::write(&x, "# X\n").unwrap();
        docs.ingest(&list_line(&x, w, now_secs() - 600.0));
        let notes = w.join("notes.md");
        fs::write(&notes, "# Notes\n").unwrap();
        docs.add_files(vec![notes]);
        assert_eq!(labels(&docs), ["docs/old.md", "docs/plans/x.md", "notes.md", "README.md"]);
        // Tab stops following; f opens the agent's x.md, not your newer notes.md.
        docs.key(key(KeyCode::Esc));
        docs.key(key(KeyCode::Tab));
        docs.key(key(KeyCode::Char('f')));
        assert_eq!(screen(&mut docs, 50, 8)[0], " /x.md · 1 of 4 · following · Esc lists");
    }

    #[test]
    fn slash_finds_files_by_title_and_by_text() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        let steps: String = (1..=30).map(|k| format!("{k}. step {k}\n")).collect();
        let files = [
            ("README.md", "# termos\n\nA terminal workspace.\n".to_owned()),
            ("docs/cli.md", "# Commands\n\nThe pane passes OSC 52 to your terminal's clipboard.\n".to_owned()),
            (
                "docs/plans/preview-select-copy.md",
                format!("# Selecting and copying text in the preview\n\n{steps}\nIt copies to the clipboard.\n"),
            ),
        ];
        let base = SystemTime::now() - Duration::from_secs(1000);
        let paths: Vec<PathBuf> = files
            .iter()
            .enumerate()
            .map(|(k, (f, text))| {
                let p = w.join(f);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(&p, text).unwrap();
                fs::File::options()
                    .write(true)
                    .open(&p)
                    .unwrap()
                    .set_modified(base - Duration::from_secs(k as u64))
                    .unwrap();
                p
            })
            .collect();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths.clone());
        docs.set_titles(search::Titles::default().of(&paths));
        assert_eq!(labels(&docs), ["docs/cli.md", "docs/plans/preview-select-copy.md", "README.md"]);

        // "selecting" isn't in any path, but starts the plan's title, which shows under its header.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "selecting");
        settle(&mut docs);
        let rows = screen(&mut docs, 70, 10);
        assert_eq!(rows[0], " /selecting▏ · 1 of 3 · Enter opens · Esc cancels");
        assert!(rows[1].starts_with("▸ docs/plans/preview-select-copy.md"), "{rows:?}");
        assert_eq!(rows[2], "    Selecting and copying text in the preview");
        // Esc: following is on, so the newest file opens, README.md. Esc again lists the files.
        docs.key(key(KeyCode::Esc));
        assert_eq!(docs.open, Some(2));
        docs.key(key(KeyCode::Esc));

        // "clipboard" is in no path and no title, but in two files' text: each shows with its line.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "clipboard");
        settle(&mut docs);
        let rows = screen(&mut docs, 70, 16);
        assert_eq!(rows[0], " /clipboard▏ · 0 of 3 · 2 in the text · Enter opens · Esc cancels");
        assert!(rows[1].starts_with("▸ docs/cli.md"), "{rows:?}");
        assert_eq!(rows[2], "    The pane passes OSC 52 to your terminal's clipboard.");
        assert!(rows[3].starts_with("▸ docs/plans/preview-select-copy.md"), "{rows:?}");
        assert_eq!(rows[4], "    It copies to the clipboard.");

        // Enter on the plan opens it scrolled to that line, below its 30 steps, the word highlighted, and keeps the
        // filter: the first Esc clears the highlight, showing the filter again.
        docs.key(key(KeyCode::Up));
        docs.key(key(KeyCode::Down));
        docs.key(key(KeyCode::Enter));
        let rows = screen(&mut docs, 70, 16);
        assert_eq!(rows[0], " /clipboard · match 1 of 1 · n next · N previous · Esc clears");
        assert!(rows.iter().any(|r| r.contains("It copies to the clipboard.")), "{rows:?}");
        assert!(!rows.iter().any(|r| r.contains("Selecting and copying")), "scrolled past the title: {rows:?}");
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 70, 16);
        assert_eq!(rows[0], " /clipboard · 2 of 3 · Esc lists");
    }

    /// The cells of `buf` whose background is `bg`, as (column, row).
    fn cells_with(buf: &Buffer, bg: Color) -> Vec<(u16, u16)> {
        let a = buf.area;
        (a.y..a.bottom()).flat_map(|y| (a.x..a.right()).map(move |x| (x, y))).filter(|&p| buf[p].bg == bg).collect()
    }

    #[test]
    fn slash_finds_in_the_open_file_and_n_goes_through_it() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path();
        // The open file has "needle" on lines 10, 40 and 41 of its text; another file has it once; a third is named
        // after it.
        let text: String = (0..60)
            .map(|k| if [10, 40, 41].contains(&k) { format!("needle {k}\n\n") } else { format!("line {k}\n\n") })
            .collect();
        let files = [("open.md", text.as_str()), ("other.md", "a needle\n"), ("needles/list.md", "nothing\n")];
        let paths: Vec<PathBuf> = files
            .iter()
            .map(|(f, t)| {
                let p = w.join(f);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(&p, t).unwrap();
                p
            })
            .collect();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths.clone());
        let open = docs.entries.iter().position(|e| e.path == paths[0]).unwrap();
        docs.toggle(open);
        screen(&mut docs, 50, 20);

        // `/` with a file open finds in it, not among the files, though needles/list.md is named after the word.
        // As it's typed, the file scrolls to the first match and the title counts them.
        docs.key(key(KeyCode::Char('/')));
        assert_eq!(screen(&mut docs, 50, 20)[0], " /▏ · find in this file · Esc cancels");
        typed(&mut docs, "needle");
        let rows = screen(&mut docs, 50, 20);
        assert!(rows[0].starts_with(" /needle▏ · match 1 of 3 · Enter keeps · Esc"), "{rows:?}");
        assert!(rows[1].starts_with("▾ open.md") && rows[4].contains("needle 10"), "{rows:?}");
        // Esc while typing puts the file back where it was, at its top.
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 50, 20);
        assert_eq!(rows[0], " docs · 3 · f follows · Esc lists");
        assert!(rows[2].contains("line 0"), "{rows:?}");
        // Enter with no match says so, and how to find files instead.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "zzz");
        docs.key(key(KeyCode::Enter));
        assert_eq!(screen(&mut docs, 50, 20)[0], " not found: zzz · Esc, then / finds files");

        // `/needle` and Enter: the three matches stay highlighted, the first current.
        docs.key(key(KeyCode::Char('/')));
        typed(&mut docs, "needle");
        docs.key(key(KeyCode::Enter));
        assert_eq!(docs.open, Some(open));
        let area = Rect::new(0, 0, 50, 20);
        let mut buf = Buffer::empty(area);
        docs.draw(area, &mut buf, now_secs());
        let rows: Vec<String> = (0..20)
            .map(|y| (0..50).map(|x| buf[(x, y)].symbol().to_owned()).collect::<String>().trim_end().to_owned())
            .collect();
        assert!(rows[0].starts_with(" /needle · match 1 of 3 · n next · N previous"), "{rows:?}");
        // "needle 10" is the text's 21st line (a blank line after each), on row 22 - 2 = 20: off screen, so the
        // file scrolled to it, two lines above it. Its six letters are orange, from column 2.
        let (row, _) = rows.iter().enumerate().find(|(_, r)| r.contains("needle 10")).unwrap();
        assert_eq!(row, 4);
        let orange: Vec<(u16, u16)> = cells_with(&buf, Color::Indexed(208));
        assert_eq!(orange, (2..8).map(|x| (x, 4)).collect::<Vec<_>>());

        // n: lines 40 and 41 are further down; n scrolls to them. N goes back; n past the last goes round.
        docs.key(key(KeyCode::Char('n')));
        assert!(screen(&mut docs, 50, 20)[0].contains("match 2 of 3"));
        docs.key(key(KeyCode::Char('n')));
        docs.key(key(KeyCode::Char('n')));
        assert!(screen(&mut docs, 50, 20)[0].contains("match 1 of 3"));
        docs.key(key(KeyCode::Char('N')));
        let rows = screen(&mut docs, 50, 20);
        assert!(rows[0].contains("match 3 of 3") && rows.iter().any(|r| r.contains("needle 41")), "{rows:?}");

        // Esc clears the highlights; the next lists the files.
        docs.key(key(KeyCode::Esc));
        let mut buf = Buffer::empty(area);
        docs.draw(area, &mut buf, now_secs());
        assert!(cells_with(&buf, Color::Yellow).is_empty() && cells_with(&buf, Color::Indexed(208)).is_empty());
        assert_eq!(docs.open, Some(open));
        docs.key(key(KeyCode::Esc));
        assert_eq!(docs.open, None);
        // With nothing found, n says how to find.
        docs.toggle(open);
        docs.key(key(KeyCode::Char('n')));
        assert!(screen(&mut docs, 50, 20)[0].starts_with(" / and a word"), "{:?}", screen(&mut docs, 50, 20));
    }

    #[test]
    fn t_lists_the_files_by_folder() {
        let (dir, paths) = folder(&["docs/plans/a.md", "docs/plans/b.md", "docs/cli/c.md", "README.md"]);
        let w = dir.path();
        let mut docs = Docs::with_root(Some(w.to_path_buf()));
        docs.add_files(paths.clone());
        docs.key(key(KeyCode::Char('t')));
        let rows = screen(&mut docs, 40, 12);
        assert_eq!(rows[0], " docs · 4 · by folder · following");
        assert!(rows[1].starts_with("▸ docs/cli/") && rows[1].ends_with('1'), "{rows:?}");
        assert!(rows[2].starts_with("▸ docs/plans/") && rows[2].ends_with('2'), "{rows:?}");
        assert!(rows[3].starts_with("▸ README.md") && rows[4].is_empty(), "{rows:?}");

        // g, j and Enter unfold docs/plans: its files by name, newest first.
        docs.key(key(KeyCode::Char('g')));
        docs.key(key(KeyCode::Char('j')));
        docs.key(key(KeyCode::Enter));
        let rows = screen(&mut docs, 40, 12);
        assert!(rows[2].starts_with("▾ docs/plans/"), "{rows:?}");
        assert!(rows[3].starts_with("  ▸ b.md") && rows[4].starts_with("  ▸ a.md"), "{rows:?}");
        assert!(rows[5].starts_with("▸ README.md"), "{rows:?}");
        // Tab passes over the folder's header and opens b.md, filling the pane, by its whole path.
        docs.key(key(KeyCode::Tab));
        let rows = screen(&mut docs, 40, 12);
        assert!(rows[1].starts_with("▾ docs/plans/b.md"), "{rows:?}");
        assert!(rows.iter().any(|r| r.contains("The text of docs/plans/b.md.")), "{rows:?}");
        // Esc goes back to the list, b.md highlighted in its folder; a click on the folder's header folds it.
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 40, 12);
        assert_eq!(rows[0], " docs · 4 · by folder · f follows");
        assert!(rows[3].starts_with("  ▸ b.md"), "{rows:?}");
        let (x, y) = cell_of(&rows, "docs/plans/");
        docs.mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), x, y));
        assert!(screen(&mut docs, 40, 12)[3].starts_with("▸ README.md"));
        // Folding the folder of a file that's open closes it.
        docs.open = Some(docs.entries.iter().position(|e| e.label == "docs/plans/b.md").unwrap());
        docs.toggle_folder("docs/plans");
        assert_eq!(docs.open, None);

        // The agent's files go on top, by their whole path; following (f, as Tab stopped it) shows its file alone,
        // as a filter.
        docs.ingest(&list_line(&paths[0], w, now_secs()));
        docs.key(key(KeyCode::Char('f')));
        assert!(screen(&mut docs, 40, 12)[0].starts_with(" /a.md · 1 of 4 · following"));
        docs.key(key(KeyCode::Esc));
        let rows = screen(&mut docs, 40, 12);
        assert_eq!(rows[0], " docs · 4 · by folder · following");
        assert!(rows[1].starts_with("▸ docs/plans/a.md"), "{rows:?}");
        // t again: the list as before.
        docs.key(key(KeyCode::Char('t')));
        assert_eq!(screen(&mut docs, 40, 12)[0], " docs · 4 · following");
    }

    #[test]
    fn a_repository_lists_its_files_and_a_plain_folder_is_walked() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().canonicalize().unwrap().join("repo");
        for f in ["README.md", "docs/plan.md", "src/main.rs", "target/out.md", "sub/deep/NOTES.markdown"] {
            let p = repo.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, "x").unwrap();
        }
        fs::write(repo.join(".gitignore"), "target/\n").unwrap();
        let git = Command::new("git").arg("-C").arg(&repo).args(["init", "-q"]).status();
        assert!(git.is_ok_and(|s| s.success()), "git init");
        // From a subfolder, the repository's top; untracked files count, ignored ones don't.
        assert_eq!(root_of(&repo.join("sub/deep")), repo);
        let mut found = markdown_files(&repo);
        found.sort();
        let want: Vec<PathBuf> =
            ["README.md", "docs/plan.md", "sub/deep/NOTES.markdown"].iter().map(|f| repo.join(f)).collect();
        assert_eq!(found, want);

        // Outside a repository: the folder's own, then 3 levels down, skipping hidden folders and target/.
        let plain = dir.path().canonicalize().unwrap().join("plain");
        for f in ["a.md", "x/b.md", "x/y/z/c.md", "x/y/z/w/too-deep.md", ".hidden/d.md", "target/e.md"] {
            let p = plain.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, "x").unwrap();
        }
        assert_eq!(root_of(&plain), plain);
        let found = markdown_files(&plain);
        assert_eq!(found, ["a.md", "x/b.md", "x/y/z/c.md"].map(|f| plain.join(f)));
    }

    #[test]
    fn half_written_lines_wait() {
        let mut docs = Docs::new();
        docs.ingest("{\"path\": \"/nowhere/a.md\", \"t\": 1}");
        assert!(docs.entries.is_empty());
        docs.ingest("{\"path\": \"/nowhere/a.md\", \"t\": 1}\n");
        assert_eq!(docs.entries.len(), 1);
    }

    #[test]
    fn labels_and_ages() {
        assert_eq!(label(Path::new("/w/docs/x.md"), None, Some(Path::new("/w"))), "docs/x.md");
        assert_eq!(label(Path::new("/w/docs/x.md"), Some(Path::new("/w/docs")), Some(Path::new("/w"))), "x.md");
        assert_eq!(
            label(Path::new("/elsewhere/x.md"), Some(Path::new("/r")), Some(Path::new("/w"))),
            "/elsewhere/x.md"
        );
        assert_eq!(age(100.0, 130.0), "now");
        assert_eq!(age(100.0, 400.0), "5m");
        assert_eq!(age(0.0, 7200.0), "2h");
        assert_eq!(age(0.0, 200_000.0), "2d");
        assert_eq!(fit_left("docs/plans/x.md", 8), "…ns/x.md");
        assert_eq!(fit_left("abcdef", 4), "…def");
        assert_eq!(fit_left("abc", 4), "abc");
    }
}
