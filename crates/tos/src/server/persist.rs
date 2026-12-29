//! Saving a session to disk and bringing it back after a reboot, crash, `tos kill` or Ctrl+Q (step 4).
//!
//! What comes back: tabs, the split layout, names, each terminal's folder, and the finders' state. Programs
//! can't come back; a command that was running is typed at the new shell's prompt, without Enter. For a Claude
//! that `tos claude` or an issue's tab started, that command resumes its conversation,
//! and runs by itself (docs/plans/2026-12-29-restart-resumes-claude.md). So does the poller of `tos chief`
//! (docs/plans/2026-12-30-restored-poller-starts.md).
//!
//! A finder is two panes, its file list and its preview. Each saves the list's pane id as `link`, so they
//! find each other again. A finder saved before previews were panes of their own gets a new preview pane.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};

use super::docs_pane;
use super::finder::{self, Finder, FinderState};
use super::layout::Node;
use super::pane::{SpawnOptions, TermPane};
use super::{Pane, Server, Tab};
use crate::protocol::{Conversation, PaneId, SplitDir};
use crate::{agents, chief, paths};

/// What restoring needs to link a finder's two panes again: saved link → the file list's new pane, and the
/// preview panes that still point nowhere, with their saved link.
#[derive(Default)]
struct Links {
    finders: HashMap<u32, PaneId>,
    previews: Vec<(PaneId, u32)>,
}

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Saved {
    pub version: u32,
    pub frames: bool,
    pub active: usize,
    pub tabs: Vec<SavedTab>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct SavedTab {
    pub name: String,
    pub auto_name: bool,
    pub zoomed: bool,
    pub sync: bool,
    /// The focused pane, counted in reading order.
    pub focus: usize,
    pub layout: SavedNode,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum SavedNode {
    Pane(SavedPane),
    Split { dir: SplitDir, ratio: f32, a: Box<SavedNode>, b: Box<SavedNode> },
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
pub enum PaneKind {
    Terminal,
    /// A finder's file list.
    Finder,
    /// A finder's preview.
    Preview,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct SavedPane {
    pub kind: PaneKind,
    /// A name given with "rename pane".
    pub name: Option<String>,
    /// The terminal's working folder.
    pub cwd: Option<PathBuf>,
    /// The command running in the terminal, if it wasn't the shell.
    pub command: Option<Vec<String>>,
    pub finder: Option<FinderState>,
    /// For a finder's two panes: the file list's pane id when it was saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<u32>,
    /// The conversation of the agent that was running in the terminal, if it told us.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Conversation>,
}

pub fn load(session: &str) -> Option<Saved> {
    let path = paths::saved_path(session);
    let text = fs::read_to_string(&path).ok()?;
    match serde_json::from_str::<Saved>(&text) {
        Ok(saved) if saved.version == VERSION => Some(saved),
        Ok(saved) => {
            log::warn!("{}: unknown version {}; not restoring", path.display(), saved.version);
            None
        }
        Err(e) => {
            log::warn!("{}: {e}; not restoring", path.display());
            None
        }
    }
}

/// Writes the file under a temporary name and renames it, so a crash never leaves half a file.
pub fn write(session: &str, json: &str) -> io::Result<()> {
    let path = paths::saved_path(session);
    if let Some(dir) = path.parent() {
        paths::ensure_private_dir(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut f = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
    f.write_all(json.as_bytes())?;
    f.sync_all()?;
    fs::rename(&tmp, &path)
}

pub fn delete(session: &str) {
    let _ = fs::remove_file(paths::saved_path(session));
}

/// Whether `cmd` is `tos restart`, with or without `-s NAME` before it. It was running in its pane when it
/// ended the session, so the session was saved with it; restoring it would offer to restart again, and with
/// `--force-run-commands` would restart for ever.
fn is_restart(cmd: &[String]) -> bool {
    let Some((exe, args)) = cmd.split_first() else { return false };
    let args = match args {
        [flag, _, rest @ ..] if flag == "-s" || flag == "--session" => rest,
        args => args,
    };
    std::path::Path::new(exe).file_name().is_some_and(|n| n == "tos") && args.first().is_some_and(|a| a == "restart")
}

/// What to type for a saved command: `tos claude` and `tos chief` for what they turned into, resuming the
/// conversation that was open.
fn typed_command(cmd: &[String], conversation: Option<&Conversation>) -> Vec<String> {
    chief::typed_command(cmd, conversation)
        .or_else(|| agents::typed_command(cmd, conversation))
        .unwrap_or_else(|| cmd.to_vec())
}

/// Whether `typed` only opens `conversation` again. Then a restored session runs it without waiting for Enter: it
/// sends no message and repeats nothing, unlike any other command, or `claude -p`, which answers a prompt.
fn only_resumes(typed: &[String], conversation: Option<&Conversation>) -> bool {
    let Some(id) = conversation.and_then(agents::resumable) else { return false };
    typed.windows(2).any(|w| w[0] == "--resume" && w[1] == id) && !typed.iter().any(|a| a == "-p" || a == "--print")
}

/// Joins a command line for typing at a shell prompt, quoting what the shell would split or expand.
pub fn shell_join(args: &[String]) -> String {
    let safe = |a: &str| !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c));
    args.iter()
        .map(|a| if safe(a) { a.clone() } else { format!("'{}'", a.replace('\'', r"'\''")) })
        .collect::<Vec<_>>()
        .join(" ")
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// A folder to start in: the saved one if it still exists, else the home folder.
fn usable_dir(dir: Option<&Path>) -> Option<PathBuf> {
    dir.filter(|d| d.is_dir()).map(Path::to_path_buf).or_else(home)
}

/// Text waiting to be typed into a restored shell once it has drawn its prompt.
pub struct PendingInput {
    pub text: String,
    pub since: Instant,
    pub output_seen: bool,
}

impl SavedPane {
    /// A terminal of which only the name is known.
    fn terminal(name: Option<String>) -> SavedPane {
        SavedPane {
            kind: PaneKind::Terminal,
            name,
            cwd: None,
            command: None,
            finder: None,
            link: None,
            conversation: None,
        }
    }
}

impl Server {
    pub(super) fn snapshot(&self) -> Saved {
        let tabs = self
            .tabs
            .iter()
            .map(|t| SavedTab {
                name: t.name.clone(),
                auto_name: t.auto_name,
                zoomed: t.zoomed,
                sync: t.sync,
                focus: t.root.panes().iter().position(|p| *p == t.focus).unwrap_or(0),
                layout: self.save_node(&t.root),
            })
            .collect();
        Saved { version: VERSION, frames: self.frames, active: self.active, tabs }
    }

    fn save_node(&self, node: &Node) -> SavedNode {
        match node {
            Node::Leaf(id) => SavedNode::Pane(self.save_pane(*id)),
            Node::Split { dir, ratio, a, b } => SavedNode::Split {
                dir: *dir,
                ratio: *ratio,
                a: Box::new(self.save_node(a)),
                b: Box::new(self.save_node(b)),
            },
        }
    }

    fn save_pane(&self, id: PaneId) -> SavedPane {
        // A scrollback editor stands in for another pane; save that one.
        let id = self.scrollback.get(&id).map_or(id, |(orig, _)| *orig);
        let name = self.pane_names.get(&id).filter(|n| !n.is_empty()).cloned();
        match self.panes.get(&id) {
            Some(Pane::Finder(f)) => SavedPane {
                kind: PaneKind::Finder,
                name,
                cwd: Some(f.dir.clone()),
                command: None,
                finder: Some(f.state()),
                link: Some(id),
                conversation: None,
            },
            Some(Pane::Preview { finder }) => {
                SavedPane { kind: PaneKind::Preview, link: Some(*finder), ..SavedPane::terminal(name) }
            }
            Some(Pane::Term(p)) => SavedPane {
                cwd: p.cwd(),
                command: p.running_command(),
                conversation: self.conversation(id, p),
                ..SavedPane::terminal(name)
            },
            None => SavedPane::terminal(name),
        }
    }

    /// The conversation of the agent in terminal `id`, while the agent still has the terminal.
    fn conversation(&self, id: PaneId, term: &TermPane) -> Option<Conversation> {
        let (group, conversation) = self.conversations.get(&id)?;
        (term.foreground_pgid() == Some(*group)).then(|| conversation.clone())
    }

    /// Notes the conversation that the agent in terminal `id`, process `pid`, says it is in. Only the program
    /// that has the terminal counts, or one it started in its own process group, as `tos chief` does: an agent
    /// that the pane's agent runs as a command has a group of its own.
    pub(super) fn set_conversation(&mut self, id: PaneId, pid: u32, conversation: Conversation) -> anyhow::Result<()> {
        let group = self.term(id).and_then(TermPane::foreground_pgid).context("no program has that terminal")?;
        let raw = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw).context("not a process id")?;
        let its_group = rustix::process::getpgid(Some(raw))?.as_raw_nonzero().get();
        if u32::try_from(its_group) != Ok(group) {
            bail!("process {pid} isn't the program in pane {id}");
        }
        self.conversations.insert(id, (group, conversation));
        Ok(())
    }

    /// Saves the session if it changed since the last save.
    pub(super) fn autosave(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        let Ok(json) = serde_json::to_string_pretty(&self.snapshot()) else { return };
        if self.last_saved.as_deref() == Some(json.as_str()) {
            return;
        }
        match write(&self.name, &json) {
            Ok(()) => self.last_saved = Some(json),
            Err(e) => log::warn!("saving the session: {e}"),
        }
    }

    /// Rebuilds a saved session. Called before any client attaches.
    /// With `run_commands`, the commands that were running are run, not just typed. One that only resumes a
    /// conversation always is, and so is the poller of `tos chief`.
    pub(super) fn restore(&mut self, saved: Saved, run_commands: bool) {
        self.frames = saved.frames;
        let mut links = Links::default();
        for t in saved.tabs {
            let mut leaves = Vec::new();
            let Some(root) = self.restore_node(&t.layout, &mut leaves, &mut links) else { continue };
            let focus = leaves.get(t.focus).copied().unwrap_or(leaves[0]);
            self.next_tab_id += 1;
            self.tabs.push(Tab {
                id: self.next_tab_id,
                name: t.name,
                auto_name: t.auto_name,
                root,
                focus,
                zoomed: t.zoomed,
                sync: t.sync,
                docs: super::docs_pane::TabDocs::default(),
            });
        }
        self.link_finders(links);
        // Finder tabs used to be named "finder" for good; now that's their automatic name.
        for i in 0..self.tabs.len() {
            if !self.tabs[i].auto_name && self.tabs[i].name == super::FINDER_TAB && self.is_finder_tab(&self.tabs[i]) {
                self.tabs[i].auto_name = true;
            }
        }
        if run_commands {
            for input in self.pending_input.values_mut().filter(|input| !input.text.ends_with('\r')) {
                input.text.push('\r');
            }
        }
        self.active = saved.active.min(self.tabs.len().saturating_sub(1));
        // Sessions saved before finder tabs were kept on the left.
        self.keep_finders_left();
        self.had_tabs = !self.tabs.is_empty();
        self.apply_layout();
        log::info!("restored {} tabs", self.tabs.len());
    }

    /// Points each restored preview at its file list. A preview whose list is gone is dropped, and a list
    /// without a preview (as every finder saved before previews had panes of their own) gets one beside it.
    fn link_finders(&mut self, links: Links) {
        for (preview, link) in links.previews {
            match links.finders.get(&link) {
                Some(&files) => {
                    self.panes.insert(preview, Pane::Preview { finder: files });
                }
                None => self.remove_restored(preview),
            }
        }
        let lonely: Vec<PaneId> = links.finders.values().copied().filter(|f| self.preview_of(*f).is_none()).collect();
        for files in lonely {
            let preview = self.alloc_pane();
            self.panes.insert(preview, Pane::Preview { finder: files });
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.root.contains(files)) {
                tab.root.split_with(files, preview, SplitDir::Right, finder::LIST_SHARE);
            }
        }
    }

    /// Takes a restored pane out of its tab (dropping the tab if it was alone there).
    fn remove_restored(&mut self, id: PaneId) {
        self.panes.remove(&id);
        let Some(ti) = self.tabs.iter().position(|t| t.root.contains(id)) else { return };
        let tab = &mut self.tabs[ti];
        if tab.root == Node::Leaf(id) {
            self.tabs.remove(ti);
            return;
        }
        tab.root.remove(id);
        if tab.focus == id {
            tab.focus = tab.root.panes()[0];
        }
    }

    fn restore_node(&mut self, node: &SavedNode, leaves: &mut Vec<PaneId>, links: &mut Links) -> Option<Node> {
        match node {
            SavedNode::Pane(p) => {
                let id = self.restore_pane(p, links)?;
                leaves.push(id);
                Some(Node::Leaf(id))
            }
            SavedNode::Split { dir, ratio, a, b } => {
                let a = self.restore_node(a, leaves, links);
                let b = self.restore_node(b, leaves, links);
                match (a, b) {
                    (Some(a), Some(b)) => {
                        Some(Node::Split { dir: *dir, ratio: *ratio, a: Box::new(a), b: Box::new(b) })
                    }
                    (Some(x), None) | (None, Some(x)) => Some(x),
                    (None, None) => None,
                }
            }
        }
    }

    fn restore_pane(&mut self, p: &SavedPane, links: &mut Links) -> Option<PaneId> {
        let dir = usable_dir(p.cwd.as_deref());
        // A docs pane starts its viewer again at once, on the same list: it's part of tos, not a command the
        // user was running.
        let docs_list = p.command.as_deref().and_then(docs_pane::viewer_list).filter(|_| p.kind == PaneKind::Terminal);
        let id = match p.kind {
            _ if let Some(list) = docs_list => {
                if !list.is_file() {
                    return None;
                }
                let opts =
                    SpawnOptions { cwd: dir, command: docs_pane::viewer_command(&list), ..SpawnOptions::default() };
                match self.spawn_term(opts) {
                    Ok(id) => id,
                    Err(e) => {
                        log::warn!("restoring a docs pane: {e}");
                        return None;
                    }
                }
            }
            PaneKind::Terminal => {
                let id = match self.spawn_term(SpawnOptions { cwd: dir, ..SpawnOptions::default() }) {
                    Ok(id) => id,
                    Err(e) => {
                        log::warn!("restoring a terminal: {e}");
                        return None;
                    }
                };
                if let Some(cmd) = p.command.as_ref().filter(|c| !c.is_empty() && !is_restart(c)) {
                    let typed = typed_command(cmd, p.conversation.as_ref());
                    let mut text = shell_join(&typed);
                    if only_resumes(&typed, p.conversation.as_ref()) || chief::is_poller(&typed) {
                        text.push('\r');
                    }
                    self.pending_input.insert(id, PendingInput { text, since: Instant::now(), output_seen: false });
                }
                id
            }
            PaneKind::Finder => {
                let dir = dir.unwrap_or_else(|| "/".into());
                let id = self.alloc_pane();
                let mut finder = Finder::new(id, dir, self.content_area(), self.frames, self.tx.clone());
                if let Some(state) = p.finder.as_ref() {
                    finder.restore_state(state);
                }
                self.panes.insert(id, Pane::Finder(Box::new(finder)));
                // Finders saved before previews had panes of their own have no link; give them one.
                let link = p.link.unwrap_or(u32::MAX - id);
                links.finders.insert(link, id);
                id
            }
            PaneKind::Preview => {
                // Linked to its file list once every pane is back (the list may come later).
                let link = p.link?;
                let id = self.alloc_pane();
                self.panes.insert(id, Pane::Preview { finder: PaneId::MAX });
                links.previews.push((id, link));
                id
            }
        };
        if let Some(name) = &p.name {
            self.pane_names.insert(id, name.clone());
        }
        Some(id)
    }

    /// Types restored commands into shells that have drawn their prompt. Waiting for the prompt keeps the
    /// text from being echoed twice (once by the terminal driver, once by the shell's line editor).
    pub(super) fn flush_pending_input(&mut self) {
        let ready: Vec<PaneId> = self
            .pending_input
            .iter()
            .filter(|(_, p)| p.output_seen && p.since.elapsed().as_millis() >= 300)
            .map(|(id, _)| *id)
            .collect();
        for id in ready {
            if let Some(p) = self.pending_input.remove(&id)
                && let Some(term) = self.term(id)
            {
                term.write(p.text.into_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tos_restart_is_not_a_command_to_restore() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(is_restart(&args(&["tos", "restart"])));
        assert!(is_restart(&args(&["/home/me/.local/bin/tos", "restart", "-y", "--all"])));
        assert!(is_restart(&args(&["tos", "-s", "work", "restart"])));
        assert!(!is_restart(&args(&["tos", "claude", "restart"])));
        assert!(!is_restart(&args(&["systemctl", "restart", "tos"])));
        assert!(!is_restart(&args(&["tos"])));
        assert!(!is_restart(&[]));
    }

    #[test]
    fn only_a_command_that_just_resumes_runs_by_itself() {
        let dir = tempfile::tempdir().unwrap();
        let transcript = dir.path().join("7c1e.jsonl");
        let talk = Conversation { id: "7c1e".into(), transcript: transcript.clone() };
        let resumes = |line: &str, talk| only_resumes(&line.split(' ').map(str::to_owned).collect::<Vec<_>>(), talk);
        assert!(!resumes("tos claude --resume 7c1e", Some(&talk)), "nothing was said in it");
        fs::write(&transcript, "{}\n").unwrap();
        assert!(resumes("tos claude --resume 7c1e --model opus", Some(&talk)));
        assert!(resumes("tos chief run-issue /q/a.md --resume 7c1e", Some(&talk)));
        assert!(!resumes("tos claude --resume 7c1e -p go", Some(&talk)), "it would answer the prompt again");
        assert!(!resumes("tos claude --resume 91ab go", Some(&talk)));
        assert!(!resumes("tos claude --resume 7c1e", None));
        assert!(!resumes("make deploy", Some(&talk)));
    }

    #[test]
    fn commands_are_quoted_for_the_shell() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(shell_join(&args(&["sleep", "100"])), "sleep 100");
        assert_eq!(shell_join(&args(&["grep", "-r", "two words", "./src"])), "grep -r 'two words' ./src");
        assert_eq!(shell_join(&args(&["echo", "it's", "$HOME", ""])), r"echo 'it'\''s' '$HOME' ''");
    }

    #[test]
    fn the_format_round_trips() {
        let saved = Saved {
            version: VERSION,
            frames: true,
            active: 0,
            tabs: vec![SavedTab {
                name: "work".into(),
                auto_name: false,
                zoomed: false,
                sync: false,
                focus: 1,
                layout: SavedNode::Split {
                    dir: SplitDir::Right,
                    ratio: 0.4,
                    a: Box::new(SavedNode::Pane(SavedPane {
                        kind: PaneKind::Terminal,
                        name: Some("build".into()),
                        cwd: Some("/tmp".into()),
                        command: Some(vec!["make".into()]),
                        finder: None,
                        link: None,
                        conversation: Some(Conversation { id: "7c1e".into(), transcript: "/t/7c1e.jsonl".into() }),
                    })),
                    b: Box::new(SavedNode::Pane(SavedPane {
                        kind: PaneKind::Finder,
                        name: None,
                        cwd: Some("/".into()),
                        command: None,
                        finder: Some(FinderState { dir: "/".into(), ..FinderState::default() }),
                        link: Some(3),
                        conversation: None,
                    })),
                },
            }],
        };
        let json = serde_json::to_string(&saved).unwrap();
        assert_eq!(serde_json::from_str::<Saved>(&json).unwrap(), saved);
    }
}
