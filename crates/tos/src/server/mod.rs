//! The session server: owns the panes and tabs, talks to clients over a Unix socket, and draws each
//! client's screen. One server process runs per session.

mod actions;
mod config;
mod copy;
mod docs_pane;
mod editor;
mod events;
pub(crate) mod finder;
mod images;
mod input;
mod keys;
mod launch;
pub mod layout;
mod pane;
mod persist;
mod render;
mod scroll;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError};
use std::thread;
use std::time::{Duration, Instant};

use alacritty_terminal::event::Event as TermEvent;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::TermMode;
use anyhow::{Context, bail};
use base64::Engine;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

use crate::protocol::{
    self, ClientKind, ClientMsg, Command, Direction, FocusTarget, ImageProtocol, InputEvent, PROTOCOL_VERSION, PaneId,
    ServerMsg, SplitDir,
};
use crate::{logger, paths};
use copy::CopyState;
use finder::{Action, Finder, FinderEvent};
use layout::{Layout, Node};
use pane::{SpawnOptions, TermPane};
use render::{Cursor, FOCUS, MODE, TermDecor, draw_frame, draw_separators, draw_term, encode_frame, fill, put_str};

/// Everything the main loop reacts to.
pub enum Ev {
    Conn(UnixStream),
    Client(ClientId, ClientMsg),
    Gone(ClientId),
    Pane(PaneId, TermEvent),
    Finder(PaneId, FinderEvent),
    /// An encoded image is ready (`None`: the job was skipped).
    Image(images::ImageKey, Option<std::sync::Arc<Vec<u8>>>),
    /// A newer release exists (`update::spawn_check`).
    UpdateAvailable(String),
}

pub type ClientId = u32;

/// A tab bar click area: (start x, end x, what a click there does).
type TabZone = (u16, u16, TabHit);

/// What a click on the tab bar does. Plan: docs/plans/2026-11-17-finder-new-and-tab-close.md.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TabHit {
    /// Goes to tab `i`.
    Tab(usize),
    /// Closes tab `i`: its ×.
    Close(usize),
    /// Opens a new tab: the "+".
    New,
}
/// A status-bar segment's click area: (start x, end x, segment id).
type StatusZone = (u16, u16, String);

/// Text an extension put in the status bar (`tos action set-status`).
struct StatusSegment {
    id: String,
    text: String,
    until: Option<Instant>,
}

/// Shortest time between two frames sent to a client.
const FRAME: Duration = Duration::from_millis(8);
const MESSAGE_TIME: Duration = Duration::from_secs(3);
/// How often to redraw anyway, so titles that follow the running program stay current. Starting a program
/// prints nothing, and a redraw that changes nothing sends nothing.
const REFRESH: Duration = Duration::from_millis(500);
/// How often subscribers hear about changes, at most.
const EVENTS_EVERY: Duration = Duration::from_millis(100);
/// How often the session is saved for restoring, if it changed.
const SAVE_EVERY: Duration = Duration::from_secs(2);
/// The automatic name of a tab holding a finder.
const FINDER_TAB: &str = "finder";

struct Client {
    tx: SyncSender<ServerMsg>,
    attached: bool,
    cols: u16,
    rows: u16,
    /// What the client's screen shows now; `None` forces a full redraw.
    prev: Option<Buffer>,
    prev_cursor: Option<Cursor>,
    /// Tab bar click areas.
    tab_zones: Vec<TabZone>,
    /// Status-bar segments' click areas.
    status_zones: Vec<StatusZone>,
    /// How this client's terminal shows images.
    graphics: protocol::Graphics,
    /// Where programs this client starts, such as the app `o` opens a file in, open their windows.
    display: protocol::Display,
    /// The images this client's screen shows now.
    shown: Vec<images::Placed>,
    /// Set for `tos subscribe` clients.
    subscription: Option<events::Subscription>,
    /// A `tos watch` client: shown the session, but its keys and size are ignored.
    read_only: bool,
}

/// One client's screen: what `compose` builds.
struct Frame {
    buf: Buffer,
    cursor: Option<Cursor>,
    zones: Vec<TabZone>,
    status_zones: Vec<StatusZone>,
    /// Real images to show after the text.
    images: Vec<images::Placed>,
    /// Encodings this frame wanted but the cache didn't have; blocks stand in until they're ready.
    jobs: Vec<images::Job>,
}

enum Pane {
    Term(TermPane),
    /// A finder's file list. It owns the finder.
    Finder(Box<Finder>),
    /// A finder's preview: drawn from, and driven through, the finder in pane `finder`.
    Preview {
        finder: PaneId,
    },
}

struct Tab {
    /// Stays the same when tabs move, unlike the index.
    id: u32,
    name: String,
    /// Name the tab after its focused program until the user renames it.
    auto_name: bool,
    root: Node,
    focus: PaneId,
    zoomed: bool,
    /// Typing goes to every terminal pane in the tab.
    sync: bool,
    /// The tab's docs pane, the Markdown files its agents write: its list, kept while the pane is closed.
    docs: docs_pane::TabDocs,
}

/// zellij's input modes. See `keys.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modal {
    Normal,
    Locked,
    Pane,
    Tab,
    Resize,
    Move,
    Scroll,
    Search,
    Session,
    Tmux,
}

enum Mode {
    Modal(Modal),
    /// Typing a search term (scroll mode, then `s`).
    EnterSearch(String),
    /// Renaming the active tab. The name changes as you type; Esc puts the old one back.
    RenameTab {
        old: String,
        old_auto: bool,
    },
    /// Renaming a pane, likewise.
    RenamePane {
        pane: PaneId,
        old: Option<String>,
    },
    /// Selecting with vi keys (scroll mode, then `v`).
    Select(CopyState),
    ConfirmQuit,
    Help,
}

const NORMAL: Mode = Mode::Modal(Modal::Normal);

/// What a drag with the mouse is doing. `Finder`: a press in a finder's preview (selecting text or grid cells),
/// whose drag goes to that finder until the button comes up, even over the file list.
enum Drag {
    Border { path: Vec<bool>, area: Rect, vertical: bool },
    Select { pane: PaneId, rect: Rect, start: Point, started: bool },
    Forward { pane: PaneId, rect: Rect },
    Finder { finder: PaneId },
}

pub struct Server {
    name: String,
    tx: Sender<Ev>,
    clients: HashMap<ClientId, Client>,
    next_client: ClientId,
    panes: HashMap<PaneId, Pane>,
    next_pane: PaneId,
    tabs: Vec<Tab>,
    active: usize,
    /// Size of the client that typed last; the layout follows it.
    size: (u16, u16),
    /// That client's cell size in pixels (8×16 if it's unknown), passed on to the panes.
    cell_px: (u16, u16),
    active_client: Option<ClientId>,
    mode: Mode,
    drag: Option<Drag>,
    dirty: bool,
    quit: bool,
    had_tabs: bool,
    message: Option<(String, Instant)>,
    /// The tip that Neovim isn't installed has been shown (once a session).
    told_no_neovim: bool,
    last_click: Option<(Instant, PaneId, Point, u8)>,
    started: Instant,
    /// Draw a box around each pane (zellij's pane frames); off draws separator lines between panes.
    frames: bool,
    /// Names given with "rename pane".
    pane_names: HashMap<PaneId, String>,
    next_tab_id: u32,
    /// The tab shown before the current one (by id), for "last tab".
    last_tab: Option<u32>,
    search: Option<scroll::Search>,
    /// Scrollback editors: editor pane → (the pane it stands in for, the temporary file).
    scrollback: HashMap<PaneId, (PaneId, PathBuf)>,
    /// Restored commands waiting to be typed at their shell's prompt.
    pending_input: HashMap<PaneId, persist::PendingInput>,
    /// The last saved session, to skip writing when nothing changed.
    last_saved: Option<String>,
    /// Delete the saved session when the server ends (its last pane exited, or `tos delete`).
    forget: bool,
    images: images::Images,
    /// Default colours set with `tos action set-pane-color`: (foreground, background).
    pane_colors: HashMap<PaneId, (Option<Color>, Option<Color>)>,
    /// The session as subscribers last heard of it (`None` while nobody is subscribed).
    event_summary: Option<events::Summary>,
    /// Panes that printed something since events were last sent.
    changed_panes: HashSet<PaneId>,
    /// Exit statuses of panes that closed since events were last sent.
    exit_codes: HashMap<PaneId, i32>,
    /// Status-bar text from extensions, in the order it was first set.
    status: Vec<StatusSegment>,
    /// Key bindings from `config.kdl`.
    bindings: config::Bindings,
    /// Shown when the next client attaches: what was wrong with the config.
    config_note: Option<String>,
}

fn peer_is_us(stream: &UnixStream) -> bool {
    crate::os::peer_cred(stream).is_ok_and(|p| p.uid == rustix::process::getuid())
}

/// Runs the server for session `name` until the session ends.
/// Runs a session's server. `run_commands`: when restoring, run the commands that were running instead of
/// typing them at the prompt (zellij's `attach --force-run-commands`).
pub fn run(name: &str, run_commands: bool) -> anyhow::Result<()> {
    // Panes must not think they run inside another multiplexer. Safe: no other threads exist yet.
    for var in ["ZELLIJ", "ZELLIJ_SESSION_NAME", "ZELLIJ_PANE_ID", "TMUX", "TMUX_PANE", "TOS_SESSION", "TOS_PANE_ID"] {
        unsafe { std::env::remove_var(var) };
    }
    paths::ensure_private_dir(&paths::state_dir())?;
    logger::init(&paths::log_path(name))?;
    paths::ensure_private_dir(&paths::socket_dir())?;
    let sock = paths::socket_path(name);
    if sock.exists() {
        if UnixStream::connect(&sock).is_ok() {
            bail!("session '{name}' is already running");
        }
        let _ = fs::remove_file(&sock);
    }
    let listener = UnixListener::bind(&sock).with_context(|| format!("binding {}", sock.display()))?;
    fs::set_permissions(&sock, fs::Permissions::from_mode(0o600))?;
    log::info!("session {name} started (pid {})", std::process::id());

    let (tx, rx) = mpsc::channel();
    let accept_tx = tx.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if !peer_is_us(&stream) {
                log::warn!("rejected a connection from another user");
                continue;
            }
            if accept_tx.send(Ev::Conn(stream)).is_err() {
                break;
            }
        }
    });

    let update_tx = tx.clone();
    crate::update::spawn_check(move |version| {
        let _ = update_tx.send(Ev::UpdateAvailable(version));
    });

    let mut server = Server::new(name, tx);
    if let Err(e) = server.reload_config() {
        server.config_note = Some(e);
    }
    if let Some(saved) = persist::load(name) {
        server.restore(saved, run_commands);
    }
    server.main_loop(rx);
    // By its current name: `rename-session` moves the socket.
    let _ = fs::remove_file(paths::socket_path(&server.name));
    log::info!("session {} ended", server.name);
    Ok(())
}

impl Server {
    fn new(name: &str, tx: Sender<Ev>) -> Self {
        let encoder = images::Images::new(tx.clone());
        Server {
            name: name.to_owned(),
            tx,
            clients: HashMap::new(),
            next_client: 1,
            panes: HashMap::new(),
            next_pane: 1,
            tabs: Vec::new(),
            active: 0,
            size: (80, 24),
            cell_px: images::DEFAULT_CELL,
            active_client: None,
            mode: NORMAL,
            drag: None,
            dirty: false,
            quit: false,
            had_tabs: false,
            message: None,
            told_no_neovim: false,
            last_click: None,
            started: Instant::now(),
            frames: true,
            pane_names: HashMap::new(),
            next_tab_id: 0,
            last_tab: None,
            search: None,
            scrollback: HashMap::new(),
            pending_input: HashMap::new(),
            last_saved: None,
            forget: false,
            images: encoder,
            pane_colors: HashMap::new(),
            event_summary: None,
            changed_panes: HashSet::new(),
            exit_codes: HashMap::new(),
            status: Vec::new(),
            bindings: config::Bindings::default(),
            config_note: None,
        }
    }

    fn main_loop(&mut self, rx: Receiver<Ev>) {
        let mut last_render = Instant::now() - FRAME;
        let mut last_refresh = Instant::now();
        let mut last_save = Instant::now();
        let mut last_events = Instant::now();
        loop {
            let mut timeout =
                if self.dirty { FRAME.saturating_sub(last_render.elapsed()) } else { Duration::from_millis(500) };
            // Subscribers hear about changes promptly.
            if self.event_summary.is_some() {
                timeout = timeout.min(EVENTS_EVERY.saturating_sub(last_events.elapsed()).max(Duration::from_millis(1)));
            }
            match rx.recv_timeout(timeout) {
                Ok(ev) => self.handle(ev),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            // Handle what's queued, but keep drawing even under a flood of output.
            for ev in rx.try_iter().take(2000) {
                self.handle(ev);
            }
            let now = Instant::now();
            if self.status.iter().any(|s| s.until.is_some_and(|u| u <= now)) {
                self.status.retain(|s| !s.until.is_some_and(|u| u <= now));
                self.dirty = true;
            }
            if self.message.as_ref().is_some_and(|(_, t)| t.elapsed() > MESSAGE_TIME) {
                self.message = None;
                self.dirty = true;
            }
            // A server nobody used (for example after a failed start) goes away on its own.
            if !self.had_tabs && self.clients.is_empty() && self.started.elapsed() > Duration::from_secs(30) {
                self.quit = true;
            }
            if last_events.elapsed() >= EVENTS_EVERY {
                last_events = Instant::now();
                self.emit_events();
            }
            if self.quit {
                self.emit_events();
                break;
            }
            if last_refresh.elapsed() >= REFRESH {
                last_refresh = Instant::now();
                self.dirty = true;
                self.flush_pending_input();
            }
            if last_save.elapsed() >= SAVE_EVERY {
                last_save = Instant::now();
                self.autosave();
            }
            if self.dirty && last_render.elapsed() >= FRAME {
                self.render_all();
                last_render = Instant::now();
            }
        }
        // Save before the programs go, so their folders can still be read.
        if self.forget {
            persist::delete(&self.name);
        } else {
            self.autosave();
        }
        for client in self.clients.values() {
            let _ = client.tx.try_send(ServerMsg::Exit { reason: "session ended".into() });
        }
        self.clients.clear();
        for pane in self.panes.values() {
            if let Pane::Term(p) = pane {
                p.shutdown();
            }
        }
        // Give writer threads a moment to deliver the exit message.
        thread::sleep(Duration::from_millis(100));
    }

    fn handle(&mut self, ev: Ev) {
        match ev {
            Ev::Conn(stream) => self.add_connection(stream),
            Ev::Client(id, msg) => self.client_msg(id, msg),
            Ev::Gone(id) => self.remove_client(id),
            Ev::Pane(id, e) => self.pane_event(id, e),
            Ev::Finder(id, e) => {
                if let Some(Pane::Finder(f)) = self.panes.get_mut(&id) {
                    f.on_event(e);
                    self.dirty = true;
                }
            }
            Ev::Image(key, bytes) => {
                self.images.done(key, bytes);
                self.dirty = true;
            }
            Ev::UpdateAvailable(version) => {
                let text = crate::update::notice(&version);
                match self.status.iter_mut().find(|s| s.id == "update") {
                    Some(seg) => seg.text = text,
                    None => self.status.push(StatusSegment { id: "update".into(), text, until: None }),
                }
                self.dirty = true;
            }
        }
        // Whatever changed the tabs, finder tabs stay on the left before the next key reads an index.
        self.keep_finders_left();
    }

    // ----- clients -----

    fn add_connection(&mut self, stream: UnixStream) {
        let id = self.next_client;
        self.next_client += 1;
        let Ok(mut reader) = stream.try_clone() else { return };
        let (wtx, wrx) = mpsc::sync_channel::<ServerMsg>(256);
        let mut writer = stream;
        thread::spawn(move || {
            for msg in wrx {
                if protocol::write_frame(&mut writer, &msg).is_err() {
                    break;
                }
            }
            let _ = writer.shutdown(Shutdown::Both);
        });
        let tx = self.tx.clone();
        thread::spawn(move || {
            loop {
                match protocol::read_frame::<_, ClientMsg>(&mut reader) {
                    Ok(msg) => {
                        if tx.send(Ev::Client(id, msg)).is_err() {
                            break;
                        }
                    }
                    Err(_) => {
                        let _ = tx.send(Ev::Gone(id));
                        break;
                    }
                }
            }
        });
        self.clients.insert(
            id,
            Client {
                tx: wtx,
                attached: false,
                cols: 80,
                rows: 24,
                prev: None,
                prev_cursor: None,
                tab_zones: Vec::new(),
                status_zones: Vec::new(),
                read_only: false,
                graphics: protocol::Graphics::default(),
                display: protocol::Display::default(),
                shown: Vec::new(),
                subscription: None,
            },
        );
    }

    fn send(&self, id: ClientId, msg: ServerMsg) {
        if let Some(c) = self.clients.get(&id) {
            let _ = c.tx.try_send(msg);
        }
    }

    fn remove_client(&mut self, id: ClientId) {
        if self.clients.remove(&id).is_none() {
            return;
        }
        if self.active_client == Some(id) {
            self.active_client = self.clients.iter().find(|(_, c)| c.attached && !c.read_only).map(|(id, _)| *id);
            if let Some(c) = self.active_client {
                self.follow_client(c);
            }
        }
        self.drag = None;
    }

    fn detach(&mut self, id: ClientId) {
        self.send(id, ServerMsg::Exit { reason: "detached".into() });
        self.remove_client(id);
    }

    fn client_msg(&mut self, id: ClientId, msg: ClientMsg) {
        match msg {
            ClientMsg::Hello { version, kind } => {
                if version != PROTOCOL_VERSION {
                    let text = format!(
                        "this session uses protocol {PROTOCOL_VERSION} but this tos uses {version}; \
                         end the session with the matching tos (tos kill) and start it again"
                    );
                    self.send(id, ServerMsg::Reply { ok: false, text: text.clone() });
                    self.send(id, ServerMsg::Exit { reason: text });
                    self.remove_client(id);
                    return;
                }
                match kind {
                    ClientKind::Attach { cols, rows, graphics, display } => {
                        if let Some(c) = self.clients.get_mut(&id) {
                            c.attached = true;
                            c.cols = cols;
                            c.rows = rows;
                            c.graphics = graphics;
                            c.display = display;
                        }
                        log::info!("client {id} shows images with {:?}", graphics);
                        self.active_client = Some(id);
                        self.follow_client(id);
                        if self.tabs.is_empty()
                            && let Err(e) = self.new_tab(None, SpawnOptions::default())
                        {
                            self.send(id, ServerMsg::Exit { reason: format!("can't start a shell: {e}") });
                        }
                        log::info!("client {id} attached ({cols}x{rows})");
                        if let Some(note) = self.config_note.take() {
                            self.flash(note);
                        }
                    }
                    ClientKind::Subscribe { panes, scrollback, ansi } => self.subscribe(id, panes, scrollback, ansi),
                    ClientKind::Watch { cols, rows, graphics } => {
                        if let Some(c) = self.clients.get_mut(&id) {
                            c.attached = true;
                            c.read_only = true;
                            c.cols = cols;
                            c.rows = rows;
                            c.graphics = graphics;
                        }
                        log::info!("client {id} watches ({cols}x{rows})");
                    }
                    ClientKind::Command(cmd) => {
                        let (ok, text) = match self.command(cmd, id) {
                            Ok(text) => (true, text),
                            Err(e) => (false, format!("{e:#}")),
                        };
                        self.send(id, ServerMsg::Reply { ok, text });
                        self.remove_client(id);
                    }
                }
                self.dirty = true;
            }
            ClientMsg::Input(ev) => {
                if self.clients.get(&id).is_some_and(|c| c.attached && !c.read_only) {
                    self.make_active(id);
                    self.input(id, ev);
                }
            }
            ClientMsg::Resize { cols, rows } => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.cols = cols;
                    c.rows = rows;
                    c.prev = None;
                }
                if self.active_client == Some(id) {
                    self.set_size(cols, rows);
                }
                self.dirty = true;
            }
            ClientMsg::Detach => self.detach(id),
        }
    }

    fn make_active(&mut self, id: ClientId) {
        if self.clients.get(&id).is_some_and(|c| c.read_only) {
            return;
        }
        if self.active_client != Some(id) {
            self.active_client = Some(id);
            self.follow_client(id);
        }
    }

    fn flash(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), Instant::now()));
        self.dirty = true;
    }

    /// Sends text to the clipboard of `client` (or the active client) with OSC 52.
    fn copy_to_clipboard(&mut self, client: Option<ClientId>, text: &str) {
        if text.is_empty() {
            return;
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(text);
        let seq = format!("\x1b]52;c;{encoded}\x07").into_bytes();
        if let Some(id) = client.or(self.active_client) {
            self.send(id, ServerMsg::Output(seq));
        }
        self.flash(format!("copied {} characters", text.chars().count()));
    }

    // ----- panes and tabs -----

    fn content_area(&self) -> Rect {
        Rect::new(0, 1, self.size.0, self.size.1.saturating_sub(2))
    }

    /// Makes the layout and the panes' pixel sizes follow a client.
    fn follow_client(&mut self, id: ClientId) {
        let Some(c) = self.clients.get(&id) else { return };
        let (cols, rows) = (c.cols, c.rows);
        let cell = c.graphics.cell_px.filter(|&(w, h)| w > 0 && h > 0).unwrap_or(images::DEFAULT_CELL);
        if cell != self.cell_px {
            self.cell_px = cell;
            self.apply_layout();
        }
        self.set_size(cols, rows);
    }

    fn set_size(&mut self, cols: u16, rows: u16) {
        if self.size != (cols, rows) {
            self.size = (cols, rows);
            self.apply_layout();
        }
        self.dirty = true;
    }

    fn alloc_pane(&mut self) -> PaneId {
        let id = self.next_pane;
        self.next_pane += 1;
        id
    }

    /// A tab that shows only its focused pane: zoomed (fullscreen), or a finder's tab too narrow for its file
    /// list and preview side by side.
    fn shows_one(&self, tab: &Tab) -> bool {
        tab.zoomed
            || (self.content_area().width < finder::NARROW
                && tab.root.panes().iter().any(|id| matches!(self.panes.get(id), Some(Pane::Preview { .. }))))
    }

    /// The finder whose file list has focus in the active tab.
    fn focused_finder_list(&self) -> Option<&Finder> {
        match self.panes.get(&self.focused_pane()?)? {
            Pane::Finder(f) => Some(f),
            _ => None,
        }
    }

    /// The finder behind a finder pane, and whether the pane is its preview (rather than its file list).
    fn finder_of(&self, id: PaneId) -> Option<(PaneId, bool)> {
        match self.panes.get(&id)? {
            Pane::Finder(_) => Some((id, false)),
            Pane::Preview { finder } => Some((*finder, true)),
            Pane::Term(_) => None,
        }
    }

    /// The preview pane of the finder in pane `finder`.
    fn preview_of(&self, finder: PaneId) -> Option<PaneId> {
        self.panes.iter().find_map(|(id, p)| matches!(p, Pane::Preview { finder: f } if *f == finder).then_some(*id))
    }

    fn finder_mut(&mut self, id: PaneId) -> Option<&mut Finder> {
        match self.panes.get_mut(&id)? {
            Pane::Finder(f) => Some(f),
            _ => None,
        }
    }

    /// The tab layout as shown: a zoomed tab, or a narrow finder tab, shows only its focused pane.
    fn tab_layout(&self, tab: &Tab) -> Layout {
        let area = self.content_area();
        if self.shows_one(tab) {
            Layout { panes: vec![(tab.focus, area)], separators: Vec::new() }
        } else {
            tab.root.layout(area, self.frames)
        }
    }

    /// Where a terminal pane's program draws inside the pane's `rect`: inside its frame, if any.
    fn body(&self, rect: Rect) -> Rect {
        if self.frames { layout::inner(rect) } else { rect }
    }

    /// Gives every pane in every tab the size its layout says.
    fn apply_layout(&mut self) {
        let area = self.content_area();
        let jobs: Vec<(PaneId, Rect)> = self
            .tabs
            .iter()
            .flat_map(|t| {
                let mut panes = t.root.layout(area, self.frames).panes;
                if self.shows_one(t) {
                    for (id, r) in &mut panes {
                        if *id == t.focus {
                            *r = area;
                        }
                    }
                }
                panes
            })
            .collect();
        for (id, rect) in jobs {
            self.resize_pane(id, rect);
        }
        self.dirty = true;
    }

    fn resize_pane(&mut self, id: PaneId, rect: Rect) {
        let (frames, body, cell) = (self.frames, self.body(rect), self.cell_px);
        let editor = match self.panes.get_mut(&id) {
            Some(Pane::Term(p)) => {
                p.resize(body.width, body.height, cell);
                None
            }
            Some(Pane::Finder(f)) => {
                f.frames = frames;
                f.resize_list(rect);
                None
            }
            Some(Pane::Preview { finder }) => {
                let fid = *finder;
                // The editor shows in the preview pane, so it follows this pane's size.
                self.finder_mut(fid).and_then(|f| {
                    f.frames = frames;
                    f.resize_preview(rect, cell);
                    f.editor.map(|e| (e, f.body_rect()))
                })
            }
            None => None,
        };
        if let Some((eid, body)) = editor
            && let Some(Pane::Term(p)) = self.panes.get_mut(&eid)
        {
            p.resize(body.width, body.height, cell);
        }
    }

    fn focused_pane(&self) -> Option<PaneId> {
        self.tabs.get(self.active).map(|t| t.focus)
    }

    /// The terminal that receives typing: the focused terminal pane, or the editor of a focused finder.
    fn typing_target(&self) -> Option<PaneId> {
        let id = self.focused_pane()?;
        match self.panes.get(&id)? {
            Pane::Term(_) => Some(id),
            Pane::Finder(f) => f.editor,
            Pane::Preview { finder } => match self.panes.get(finder)? {
                Pane::Finder(f) => f.editor,
                _ => None,
            },
        }
    }

    fn term(&self, id: PaneId) -> Option<&TermPane> {
        match self.panes.get(&id) {
            Some(Pane::Term(p)) => Some(p),
            _ => None,
        }
    }

    fn focused_cwd(&self) -> Option<PathBuf> {
        self.pane_cwd(self.focused_pane()?)
    }

    /// A pane's folder: a terminal's working folder, or the folder a finder shows.
    fn pane_cwd(&self, id: PaneId) -> Option<PathBuf> {
        match self.panes.get(&id)? {
            Pane::Term(p) => p.cwd(),
            Pane::Finder(f) => Some(f.dir.clone()),
            Pane::Preview { finder } => match self.panes.get(finder)? {
                Pane::Finder(f) => Some(f.dir.clone()),
                _ => None,
            },
        }
    }

    fn spawn_term(&mut self, opts: SpawnOptions) -> std::io::Result<PaneId> {
        let id = self.alloc_pane();
        let area = self.content_area();
        let pane = TermPane::spawn(id, area.width, area.height, self.cell_px, opts, &self.name, self.tx.clone())?;
        self.panes.insert(id, Pane::Term(pane));
        Ok(id)
    }

    /// A new tab holding pane `id`. Without a name, the tab is named automatically (see `tab_label`).
    fn make_tab(&mut self, name: Option<String>, id: PaneId) -> Tab {
        self.next_tab_id += 1;
        Tab {
            id: self.next_tab_id,
            auto_name: name.is_none(),
            name: name.unwrap_or_else(|| self.default_tab_name(id)),
            root: Node::Leaf(id),
            focus: id,
            zoomed: false,
            sync: false,
            docs: docs_pane::TabDocs::default(),
        }
    }

    /// The stored name of an automatically named tab focused on pane `id`. Only `go-to-tab-name` reads it;
    /// the tab bar shows `tab_label`.
    fn default_tab_name(&self, id: PaneId) -> String {
        if self.finder_of(id).is_some() { FINDER_TAB } else { "shell" }.to_owned()
    }

    /// The finder in a tab, as its file list's pane: the focused one, else the first. `None` if there's none.
    fn tab_finder(&self, tab: &Tab) -> Option<PaneId> {
        let finder = self.finder_of(tab.focus).or_else(|| tab.root.panes().into_iter().find_map(|p| self.finder_of(p)));
        finder.map(|(files, _)| files)
    }

    /// A finder tab holds a finder's file list or preview. Finder tabs stay on the left, without numbers.
    fn is_finder_tab(&self, tab: &Tab) -> bool {
        self.tab_finder(tab).is_some()
    }

    /// Moves finder tabs before all others, keeping the order within each group and the same tab active.
    fn keep_finders_left(&mut self) {
        let finder: Vec<bool> = self.tabs.iter().map(|t| self.is_finder_tab(t)).collect();
        if finder.windows(2).all(|w| w[0] || !w[1]) {
            return;
        }
        let active = self.tabs.get(self.active).map(|t| t.id);
        let mut tabs: Vec<(bool, Tab)> = finder.into_iter().zip(std::mem::take(&mut self.tabs)).collect();
        // Stable: tabs within each group keep their order.
        tabs.sort_by_key(|(f, _)| !f);
        self.tabs = tabs.into_iter().map(|(_, t)| t).collect();
        self.active = self.tabs.iter().position(|t| Some(t.id) == active).unwrap_or(0);
        self.dirty = true;
    }

    /// The indices of the tabs in the same group as tab `i`: the finder tabs, or the numbered ones.
    fn tab_group(&self, i: usize) -> std::ops::Range<usize> {
        let finders = self.tabs.iter().take_while(|t| self.is_finder_tab(t)).count();
        if i < finders { 0..finders } else { finders..self.tabs.len() }
    }

    /// The index of the tab numbered `n` on the tab bar (from 1). Finder tabs have no number.
    fn numbered_tab(&self, n: usize) -> Option<usize> {
        let numbered = self.tabs.iter().enumerate().filter(|(_, t)| !self.is_finder_tab(t));
        numbered.map(|(i, _)| i).nth(n.checked_sub(1)?)
    }

    /// How many tabs have a number on the tab bar.
    fn numbered_tabs(&self) -> usize {
        self.tabs.iter().filter(|t| !self.is_finder_tab(t)).count()
    }

    fn go_to_numbered_tab(&mut self, n: usize) {
        if let Some(i) = self.numbered_tab(n) {
            self.go_to_tab(i);
        }
    }

    fn go_to_first_finder(&mut self) {
        if let Some(i) = self.tabs.iter().position(|t| self.is_finder_tab(t)) {
            self.go_to_tab(i);
        }
    }

    fn remember_tab(&mut self) {
        if let Some(t) = self.tabs.get(self.active) {
            self.last_tab = Some(t.id);
        }
    }

    fn push_tab(&mut self, name: Option<String>, id: PaneId) {
        let tab = self.make_tab(name, id);
        self.tabs.push(tab);
        let old = self.focused_pane();
        self.remember_tab();
        self.active = self.tabs.len() - 1;
        self.had_tabs = true;
        self.focus_changed(old, Some(id));
        self.apply_layout();
    }

    fn new_tab(&mut self, name: Option<String>, opts: SpawnOptions) -> std::io::Result<PaneId> {
        let id = self.spawn_term(opts)?;
        self.push_tab(name, id);
        Ok(id)
    }

    /// A tab with a finder: its file list (focused) and its preview, side by side. Returns the list's pane.
    fn new_finder_tab(&mut self, dir: PathBuf) -> PaneId {
        let (files, preview) = self.add_finder(dir);
        self.push_tab(None, files);
        self.tabs[self.active].root.split_with(files, preview, SplitDir::Right, finder::LIST_SHARE);
        self.apply_layout();
        files
    }

    /// Makes a finder's two panes, not yet in any tab: the file list, which owns the finder, and its preview.
    fn add_finder(&mut self, dir: PathBuf) -> (PaneId, PaneId) {
        let files = self.alloc_pane();
        let finder = Finder::new(files, dir, self.content_area(), self.frames, self.tx.clone());
        self.panes.insert(files, Pane::Finder(Box::new(finder)));
        let preview = self.alloc_pane();
        self.panes.insert(preview, Pane::Preview { finder: files });
        (files, preview)
    }

    fn split(&mut self, dir: SplitDir, opts: SpawnOptions) -> std::io::Result<PaneId> {
        let Some(target) = self.focused_pane() else { return self.new_tab(None, opts) };
        self.split_at(target, dir, opts)
    }

    /// Splits pane `target` in the active tab; the new pane gets focus.
    fn split_at(&mut self, target: PaneId, dir: SplitDir, opts: SpawnOptions) -> std::io::Result<PaneId> {
        let rect = self.tabs[self.active].root.layout(self.content_area(), self.frames).rect_of(target);
        if !rect.is_some_and(|r| layout::can_split(r, dir, self.frames)) {
            return Err(std::io::Error::other("not enough room to split this pane"));
        }
        let id = self.spawn_term(opts)?;
        let tab = &mut self.tabs[self.active];
        tab.root.split(target, id, dir);
        let old = std::mem::replace(&mut tab.focus, id);
        tab.zoomed = false;
        self.focus_changed(Some(old), Some(id));
        self.apply_layout();
        Ok(id)
    }

    fn cwd_opts(&self) -> SpawnOptions {
        SpawnOptions { cwd: self.focused_cwd(), ..SpawnOptions::default() }
    }

    /// Splits the focused pane (keys), showing any error on the status bar.
    fn split_here(&mut self, dir: SplitDir) {
        if let Err(e) = self.split(dir, self.cwd_opts()) {
            self.flash(format!("{e}"));
        }
    }

    /// Where a new pane fits in tab `ti`: its biggest pane, split along its longer side.
    fn room_in_tab(&self, ti: usize) -> Option<(PaneId, SplitDir)> {
        let tab = self.tabs.get(ti)?;
        let mut best: Option<(u32, PaneId, Rect)> = None;
        for (id, r) in tab.root.layout(self.content_area(), self.frames).panes {
            let area = u32::from(r.width) * u32::from(r.height);
            let better = match best {
                None => true,
                // Ties go to the focused pane.
                Some((a, _, _)) => area > a || (area == a && id == tab.focus),
            };
            if better {
                best = Some((area, id, r));
            }
        }
        let (_, id, r) = best?;
        // Cells are about twice as tall as they are wide.
        let wide = u32::from(r.width) > 2 * u32::from(r.height);
        let order = if wide { [SplitDir::Right, SplitDir::Down] } else { [SplitDir::Down, SplitDir::Right] };
        order.into_iter().find(|d| layout::can_split(r, *d, self.frames)).map(|d| (id, d))
    }

    /// zellij's "new pane": splits wherever there's the most room.
    fn new_pane(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        if self.tabs[self.active].zoomed {
            self.tabs[self.active].zoomed = false;
            self.apply_layout();
        }
        let Some((target, dir)) = self.room_in_tab(self.active) else {
            self.flash("not enough room for a new pane");
            return;
        };
        if let Err(e) = self.split_at(target, dir, self.cwd_opts()) {
            self.flash(format!("failed: {e}"));
        }
    }

    fn new_tab_here(&mut self) {
        if let Err(e) = self.new_tab(None, self.cwd_opts()) {
            self.flash(format!("failed: {e}"));
        }
    }

    fn open_finder_tab(&mut self) {
        let dir = self.focused_cwd().or_else(|| std::env::current_dir().ok()).unwrap_or_else(|| "/".into());
        self.new_finder_tab(dir);
    }

    fn close_focused(&mut self) {
        if let Some(id) = self.focused_pane() {
            self.close_pane(id);
        }
    }

    fn editor_owner(&self, id: PaneId) -> Option<PaneId> {
        self.panes.iter().find_map(|(fid, p)| match p {
            Pane::Finder(f) if f.editor == Some(id) => Some(*fid),
            _ => None,
        })
    }

    fn drop_pane(&mut self, id: PaneId) {
        self.pending_input.remove(&id);
        match self.panes.remove(&id) {
            Some(Pane::Term(p)) => p.shutdown(),
            Some(Pane::Finder(f)) => {
                if let Some(Pane::Term(e)) = f.editor.and_then(|e| self.panes.remove(&e)) {
                    e.shutdown();
                }
            }
            Some(Pane::Preview { .. }) | None => {}
        }
        self.pane_names.remove(&id);
        self.pane_colors.remove(&id);
        let selecting = matches!(&self.mode, Mode::Select(c) if c.pane == id);
        let searching = self.search.as_ref().is_some_and(|s| s.pane == id);
        if selecting || searching {
            self.search = None;
            self.mode = NORMAL;
        }
    }

    /// Closes a pane. A finder's file list and preview are one finder, so closing either closes both.
    fn close_pane(&mut self, id: PaneId) {
        let partner = match self.panes.get(&id) {
            Some(Pane::Finder(_)) => self.preview_of(id),
            Some(Pane::Preview { finder }) => Some(*finder),
            _ => None,
        };
        self.close_one(id);
        if let Some(other) = partner {
            self.close_one(other);
        }
    }

    fn close_one(&mut self, id: PaneId) {
        if !self.panes.contains_key(&id) {
            return;
        }
        self.dirty = true;
        self.docs_closing(id);
        if let Some(owner) = self.editor_owner(id) {
            self.drop_pane(id);
            let back = self.finder_mut(owner).is_some_and(|f| {
                f.editor_closed();
                f.edit_from_list()
            });
            if back {
                self.focus_unzoomed(owner);
            }
            self.apply_layout();
            return;
        }
        // A scrollback editor gives its place back to the pane it stood in for.
        if let Some((orig, path)) = self.scrollback.remove(&id) {
            let _ = fs::remove_file(&path);
            if self.panes.contains_key(&orig)
                && let Some(tab) = self.tabs.iter_mut().find(|t| t.root.contains(id))
            {
                tab.root.replace(id, orig);
                if tab.focus == id {
                    tab.focus = orig;
                }
                self.drop_pane(id);
                let focus = self.focused_pane();
                self.focus_changed(None, focus);
                self.apply_layout();
                return;
            }
        }
        let tab_index = self.tabs.iter().position(|t| t.root.contains(id));
        self.drop_pane(id);
        let Some(ti) = tab_index else { return };
        if self.tabs[ti].root == Node::Leaf(id) {
            self.tabs.remove(ti);
            if self.tabs.is_empty() {
                // Nothing is left to restore.
                self.quit = true;
                self.forget = true;
                return;
            }
            if ti < self.active || self.active >= self.tabs.len() {
                self.active = self.active.saturating_sub(1);
            }
            let focus = self.focused_pane();
            self.focus_changed(None, focus);
        } else {
            let tab = &mut self.tabs[ti];
            tab.root.remove(id);
            tab.zoomed = false;
            if tab.focus == id {
                tab.focus = tab.root.panes()[0];
                let focus = tab.focus;
                self.focus_changed(None, Some(focus));
            }
        }
        self.apply_layout();
    }

    /// Tells programs that asked (focus reporting) that they lost or gained focus.
    fn focus_changed(&mut self, old: Option<PaneId>, new: Option<PaneId>) {
        if old == new {
            return;
        }
        // A finder's menu closes when its file list loses focus.
        if let Some(Pane::Finder(f)) = old.and_then(|id| self.panes.get_mut(&id)) {
            f.close_popup();
        }
        for (id, gained) in [(old, false), (new, true)] {
            let target = id.and_then(|id| match self.panes.get(&id)? {
                Pane::Term(_) => Some(id),
                Pane::Finder(f) => f.editor,
                Pane::Preview { finder } => match self.panes.get(finder)? {
                    Pane::Finder(f) => f.editor,
                    _ => None,
                },
            });
            if let Some(p) = target.and_then(|t| self.term(t)) {
                let mode = *p.term.lock().mode();
                if let Some(bytes) = input::encode_focus(gained, mode) {
                    p.write(bytes);
                }
            }
        }
    }

    fn focus_pane(&mut self, id: PaneId) {
        let Some(ti) = self.tabs.iter().position(|t| t.root.contains(id)) else { return };
        let old = self.focused_pane();
        let moved = self.tabs[ti].focus != id;
        self.active = ti;
        self.tabs[ti].focus = id;
        self.focus_changed(old, Some(id));
        // A narrow finder tab shows the focused pane, so the panes' sizes change.
        if moved && self.shows_one(&self.tabs[ti]) {
            self.apply_layout();
        }
        self.dirty = true;
    }

    /// Focuses a pane, leaving fullscreen if another pane of its tab was fullscreen.
    fn focus_unzoomed(&mut self, id: PaneId) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.root.contains(id))
            && tab.zoomed
            && tab.focus != id
        {
            tab.zoomed = false;
            self.apply_layout();
        }
        self.focus_pane(id);
    }

    fn focus(&mut self, target: FocusTarget) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let current = tab.focus;
        let next = match target {
            FocusTarget::Pane(id) => Some(id),
            FocusTarget::Dir(d) => {
                layout::neighbor(&tab.root.layout(self.content_area(), self.frames).panes, current, d)
            }
            FocusTarget::Next | FocusTarget::Prev => {
                let panes = tab.root.panes();
                let i = panes.iter().position(|p| *p == current).unwrap_or(0);
                let n = panes.len();
                let j = if target == FocusTarget::Next { (i + 1) % n } else { (i + n - 1) % n };
                Some(panes[j])
            }
        };
        if let Some(id) = next {
            if self.tabs[self.active].zoomed && id != current {
                self.tabs[self.active].zoomed = false;
                self.apply_layout();
            }
            self.focus_pane(id);
        }
    }

    /// Moves focus left or right, or to the neighbouring tab at the edge (zellij's MoveFocusOrTab).
    fn focus_or_tab(&mut self, dir: Direction) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let panes = tab.root.layout(self.content_area(), self.frames).panes;
        if layout::neighbor(&panes, tab.focus, dir).is_some() {
            self.focus(FocusTarget::Dir(dir));
        } else if dir == Direction::Left && self.active > 0 {
            self.go_to_tab(self.active - 1);
        } else if dir == Direction::Right {
            self.go_to_tab(self.active + 1);
        }
    }

    /// Next or previous tab, wrapping around.
    fn cycle_tab(&mut self, next: bool) {
        let n = self.tabs.len().max(1);
        self.go_to_tab(if next { (self.active + 1) % n } else { (self.active + n - 1) % n });
    }

    fn toggle_last_tab(&mut self) {
        if let Some(i) = self.last_tab.and_then(|id| self.tabs.iter().position(|t| t.id == id)) {
            self.go_to_tab(i);
        }
    }

    /// Moves the active tab one place left or right within its group (finder tabs, or the numbered ones),
    /// wrapping around that group's ends.
    fn move_tab(&mut self, right: bool) {
        let group = self.tab_group(self.active);
        if group.len() < 2 {
            return;
        }
        let (first, last, i) = (group.start, group.end - 1, self.active);
        if right && i < last {
            self.tabs.swap(i, i + 1);
            self.active = i + 1;
        } else if right {
            let t = self.tabs.remove(i);
            self.tabs.insert(first, t);
            self.active = first;
        } else if i > first {
            self.tabs.swap(i, i - 1);
            self.active = i - 1;
        } else {
            let t = self.tabs.remove(i);
            self.tabs.insert(last, t);
            self.active = last;
        }
        self.dirty = true;
    }

    fn go_to_tab(&mut self, index: usize) {
        if index < self.tabs.len() && index != self.active {
            let old = self.focused_pane();
            self.remember_tab();
            self.active = index;
            let new = self.focused_pane();
            self.focus_changed(old, new);
            self.dirty = true;
        }
    }

    fn toggle_zoom(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.zoomed = !tab.zoomed && tab.root.panes().len() > 1;
            self.apply_layout();
        }
    }

    fn move_border(&mut self, dir: Direction, cells: u16) {
        let (area, frames) = (self.content_area(), self.frames);
        if let Some(tab) = self.tabs.get_mut(self.active)
            && !tab.zoomed
            && tab.root.move_border(tab.focus, dir, cells, area, frames)
        {
            self.apply_layout();
        }
    }

    /// zellij's resize: grows or shrinks the focused pane on one side, or on every side with `None`. A
    /// step is 5% of the screen.
    fn resize_focused(&mut self, side: Option<Direction>, grow: bool) {
        let (area, frames) = (self.content_area(), self.frames);
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.zoomed {
            return;
        }
        let sides = match side {
            Some(d) => vec![d],
            None => vec![Direction::Left, Direction::Right, Direction::Up, Direction::Down],
        };
        let mut changed = false;
        for d in sides {
            let cells = match d {
                Direction::Left | Direction::Right => (area.width / 20).max(1),
                Direction::Up | Direction::Down => (area.height / 20).max(1),
            };
            changed |= tab.root.resize_side(tab.focus, d, grow, cells, area, frames);
        }
        if changed {
            self.apply_layout();
        }
    }

    /// Swaps the focused pane with its neighbour in a direction, or the next or previous pane.
    fn move_pane(&mut self, target: FocusTarget) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let current = tab.focus;
        let other = match target {
            FocusTarget::Dir(d) => {
                layout::neighbor(&tab.root.layout(self.content_area(), self.frames).panes, current, d)
            }
            FocusTarget::Next | FocusTarget::Prev => {
                let panes = tab.root.panes();
                let i = panes.iter().position(|p| *p == current).unwrap_or(0);
                let n = panes.len();
                let j = if target == FocusTarget::Next { (i + 1) % n } else { (i + n - 1) % n };
                Some(panes[j])
            }
            FocusTarget::Pane(id) => Some(id),
        };
        if let Some(other) = other.filter(|o| *o != current) {
            let tab = &mut self.tabs[self.active];
            tab.root.swap(current, other);
            tab.zoomed = false;
            self.apply_layout();
        }
    }

    /// Takes the focused pane out of its tab. Returns it, or `None` if it's the tab's only pane.
    fn take_focused(&mut self) -> Option<PaneId> {
        let tab = self.tabs.get_mut(self.active)?;
        if tab.root.panes().len() < 2 {
            return None;
        }
        let id = tab.focus;
        tab.root.remove(id);
        tab.zoomed = false;
        tab.focus = tab.root.panes()[0];
        Some(id)
    }

    /// Moves the focused pane to a new tab of its own.
    fn break_pane(&mut self) {
        if let Some(id) = self.take_focused() {
            self.push_tab(None, id);
        }
    }

    /// Moves the focused pane to the tab on the right or left, or to a new tab there if there's none.
    fn break_pane_to(&mut self, right: bool) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let id = tab.focus;
        let alone = tab.root.panes().len() == 1;
        let target = if right { self.active + 1 } else { self.active.wrapping_sub(1) };
        let exists = target < self.tabs.len();
        if alone && !exists {
            return;
        }
        let old = self.focused_pane();
        self.remember_tab();
        if alone {
            self.tabs.remove(self.active);
        } else {
            self.take_focused();
        }
        let target = if alone && right { target - 1 } else { target };
        let room = if exists { self.room_in_tab(target) } else { None };
        if let Some((big, dir)) = room {
            let t = &mut self.tabs[target];
            t.root.split(big, id, dir);
            t.focus = id;
            t.zoomed = false;
            self.active = target;
        } else {
            // No tab on that side, or no room in it: a new tab on that side.
            let tab = self.make_tab(None, id);
            let at = match (right, exists) {
                (true, true) => target,
                (true, false) => self.tabs.len(),
                (false, true) => target + 1,
                (false, false) => 0,
            };
            self.tabs.insert(at, tab);
            self.active = at;
        }
        self.focus_changed(old, Some(id));
        self.apply_layout();
    }

    /// Closes the active tab and everything in it.
    fn close_tab(&mut self) {
        self.close_tab_at(self.active);
    }

    /// Closes tab `i` and everything in it.
    fn close_tab_at(&mut self, i: usize) {
        let Some(tab) = self.tabs.get(i) else { return };
        let ids = tab.root.panes();
        // Panes hidden behind a scrollback editor go too.
        for id in &ids {
            if let Some((orig, path)) = self.scrollback.remove(id) {
                let _ = fs::remove_file(path);
                self.drop_pane(orig);
            }
        }
        for id in ids {
            self.close_pane(id);
        }
    }

    fn toggle_sync(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.sync = !tab.sync;
            let state = if tab.sync { "typing goes to every pane in this tab" } else { "sync off" };
            self.flash(state);
        }
    }

    fn toggle_frames(&mut self) {
        self.frames = !self.frames;
        self.apply_layout();
    }

    /// Does what a finder asked for after a key or click.
    fn finder_action(&mut self, finder_id: PaneId, action: Action) {
        match action {
            Action::None => {}
            Action::OpenEditor(path) => {
                self.open_editor(finder_id, path);
                if let Some(preview) = self.preview_of(finder_id) {
                    self.focus_unzoomed(preview);
                }
            }
            Action::Flash(text) => self.flash(text),
            Action::FocusPreview => {
                if let Some(preview) = self.preview_of(finder_id) {
                    self.focus_unzoomed(preview);
                }
            }
            Action::FocusFiles => self.focus_unzoomed(finder_id),
            Action::Copy(text) => {
                self.copy_to_clipboard(None, &text);
                self.flash(format!("copied '{text}'"));
            }
            Action::CopyText { text, what } => {
                self.copy_to_clipboard(None, &text);
                self.flash(format!("copied {what}"));
            }
            Action::OpenApp(path) => {
                // The client whose key this was: a key makes its client the active one.
                let display = self.active_client.and_then(|c| self.clients.get(&c)).map(|c| c.display.clone());
                self.flash(launch::open_in_app(&path, &display.unwrap_or_default()));
            }
        }
    }

    fn open_editor(&mut self, finder_id: PaneId, path: PathBuf) {
        let (opts, kind) = editor::command(&path);
        let id = self.alloc_pane();
        match TermPane::spawn(id, 80, 24, self.cell_px, opts, &self.name, self.tx.clone()) {
            Ok(p) => {
                self.panes.insert(id, Pane::Term(p));
                if let Some(Pane::Finder(f)) = self.panes.get_mut(&finder_id) {
                    f.editor_opened(id, path, kind.clone());
                }
                self.mark_editor(id, kind);
                self.apply_layout();
            }
            Err(e) => self.flash(format!("can't start the editor: {e}")),
        }
    }

    /// Notes that pane `id` is an editor tos started, so Ctrl+s goes to it. The first time in a session that
    /// Neovim was missing, says how to get it.
    pub(super) fn mark_editor(&mut self, id: PaneId, kind: editor::Editor) {
        if let editor::Editor::Fallback(name) = &kind
            && !self.told_no_neovim
        {
            self.told_no_neovim = true;
            self.flash(editor::missing_neovim(name));
        }
        if let Some(Pane::Term(p)) = self.panes.get_mut(&id) {
            p.editor = Some(kind);
        }
    }

    /// Ctrl+s goes to the focused pane instead of starting scroll mode: it's an editor tos started, or a finder
    /// with its editor or grid open.
    pub(super) fn focused_is_editor(&self) -> bool {
        let Some(id) = self.focused_pane() else { return false };
        if let Some((fid, _)) = self.finder_of(id) {
            return matches!(self.panes.get(&fid), Some(Pane::Finder(f)) if f.is_editing());
        }
        matches!(self.panes.get(&id), Some(Pane::Term(p)) if p.editor.is_some())
    }

    fn pane_event(&mut self, id: PaneId, event: TermEvent) {
        match event {
            TermEvent::Wakeup | TermEvent::MouseCursorDirty | TermEvent::CursorBlinkingChange => {
                self.dirty = true;
                if self.event_summary.is_some() {
                    self.changed_panes.insert(id);
                    // A finder's editor shows in the finder's preview pane.
                    if let Some(preview) = self.editor_owner(id).and_then(|owner| self.preview_of(owner)) {
                        self.changed_panes.insert(preview);
                    }
                }
                if let Some(p) = self.pending_input.get_mut(&id) {
                    p.output_seen = true;
                }
            }
            TermEvent::PtyWrite(text) => {
                if let Some(p) = self.term(id) {
                    p.write(text.into_bytes());
                }
            }
            TermEvent::Title(title) => {
                if let Some(Pane::Term(p)) = self.panes.get_mut(&id) {
                    p.title = Some(title);
                    self.dirty = true;
                }
            }
            TermEvent::ResetTitle => {
                if let Some(Pane::Term(p)) = self.panes.get_mut(&id) {
                    p.title = None;
                    self.dirty = true;
                }
            }
            TermEvent::ClipboardStore(_, text) => self.copy_to_clipboard(None, &text),
            // Programs may not read the clipboard; colour queries go unanswered (programs fall back).
            TermEvent::ClipboardLoad(..) | TermEvent::ColorRequest(..) => {}
            TermEvent::TextAreaSizeRequest(format) => {
                if let Some(p) = self.term(id) {
                    let size = alacritty_terminal::event::WindowSize {
                        num_cols: p.cols,
                        num_lines: p.rows,
                        cell_width: p.cell.0,
                        cell_height: p.cell.1,
                    };
                    p.write(format(size).into_bytes());
                }
            }
            TermEvent::Bell => {
                if let Some(c) = self.active_client {
                    self.send(c, ServerMsg::Output(b"\x07".to_vec()));
                }
            }
            TermEvent::ChildExit(status) => {
                if self.event_summary.is_some() {
                    use std::os::unix::process::ExitStatusExt;
                    // Killed by a signal: 128 + the signal, as shells report it.
                    let code = status.code().or_else(|| status.signal().map(|s| 128 + s)).unwrap_or(-1);
                    self.exit_codes.insert(id, code);
                }
                self.close_pane(id);
            }
            TermEvent::Exit => self.close_pane(id),
        }
    }

    // ----- input -----

    fn input(&mut self, client: ClientId, ev: InputEvent) {
        self.dirty = true;
        match ev {
            InputEvent::Key(key) => self.key(client, key),
            InputEvent::Mouse(m) => self.mouse(client, m),
            InputEvent::Paste(text) => {
                for p in self.typing_targets().iter().filter_map(|id| self.term(*id)) {
                    let mode = *p.term.lock().mode();
                    p.write(input::encode_paste(&text, mode));
                }
            }
            InputEvent::FocusGained | InputEvent::FocusLost => {
                let gained = matches!(ev, InputEvent::FocusGained);
                if let Some(p) = self.typing_target().and_then(|id| self.term(id)) {
                    let mode = *p.term.lock().mode();
                    if let Some(bytes) = input::encode_focus(gained, mode) {
                        p.write(bytes);
                    }
                }
            }
        }
    }

    /// Where typing goes: the typing target, or every terminal pane in a synced tab.
    fn typing_targets(&self) -> Vec<PaneId> {
        let synced = self.tabs.get(self.active).filter(|t| t.sync && self.term(t.focus).is_some());
        match synced {
            Some(tab) => tab.root.panes().into_iter().filter(|id| self.term(*id).is_some()).collect(),
            None => self.typing_target().into_iter().collect(),
        }
    }

    /// Sends a key to whatever has focus: a terminal, a finder, or a finder's editor.
    fn send_key(&mut self, key: &KeyEvent) {
        let Some(id) = self.focused_pane() else { return };
        if self.tabs.get(self.active).is_some_and(|t| t.sync) && self.term(id).is_some() {
            for target in self.typing_targets() {
                self.type_into(target, key);
            }
            return;
        }
        let Some((fid, preview)) = self.finder_of(id) else {
            self.type_into(id, key);
            return;
        };
        let action = match self.finder_mut(fid) {
            Some(f) => match f.editor {
                // While a file is open in the editor, typing goes to it from either of the finder's panes.
                Some(editor) => {
                    self.type_into(editor, key);
                    return;
                }
                None => f.handle_key(key, preview),
            },
            None => return,
        };
        self.finder_action(fid, action);
    }

    fn type_into(&self, id: PaneId, key: &KeyEvent) {
        let Some(p) = self.term(id) else { return };
        let mode = {
            let mut term = p.term.lock();
            if term.grid().display_offset() > 0 {
                term.scroll_display(Scroll::Bottom);
            }
            term.selection = None;
            *term.mode()
        };
        if let Some(bytes) = input::encode_key(key, mode) {
            p.write(bytes);
        }
    }

    fn mouse(&mut self, client: ClientId, ev: MouseEvent) {
        let (x, y) = (ev.column, ev.row);
        if self.mouse_drag(client, &ev) {
            return;
        }
        let bottom = self.clients.get(&client).map(|c| c.rows.saturating_sub(1));
        if Some(y) == bottom {
            // A click on an extension's status segment goes to subscribers.
            if let MouseEventKind::Down(button) = ev.kind
                && let Some(zone) =
                    self.clients.get(&client).and_then(|c| c.status_zones.iter().find(|z| x >= z.0 && x < z.1))
            {
                let button = format!("{button:?}").to_lowercase();
                let id = zone.2.clone();
                self.send_event(serde_json::json!({"event": "status_clicked", "id": id, "button": button}));
                if id == docs_pane::STATUS_ID && button == "left" {
                    self.docs_status_clicked();
                }
            }
            return;
        }
        if y == 0 {
            if let MouseEventKind::Down(MouseButton::Left) = ev.kind {
                let zone =
                    self.clients.get(&client).and_then(|c| c.tab_zones.iter().find(|z| x >= z.0 && x < z.1).copied());
                match zone {
                    Some((_, _, TabHit::Tab(i))) => self.go_to_tab(i),
                    // As Ctrl+t x, without asking.
                    Some((_, _, TabHit::Close(i))) => self.close_tab_at(i),
                    Some((_, _, TabHit::New)) => self.new_tab_here(),
                    None => {}
                }
            }
            return;
        }
        let Some(tab) = self.tabs.get(self.active) else { return };
        let layout = self.tab_layout(tab);
        let focus = tab.focus;
        if let MouseEventKind::Down(MouseButton::Left) = ev.kind
            && let Some(sep) = layout.separator_at(x, y)
        {
            self.drag = Some(Drag::Border { path: sep.path.clone(), area: sep.split_area, vertical: sep.vertical });
            return;
        }
        let Some((id, rect)) = layout.pane_at(x, y) else { return };
        if matches!(ev.kind, MouseEventKind::Down(_)) && id != focus {
            self.focus_pane(id);
        }
        if let Some((fid, preview)) = self.finder_of(id) {
            let Some(f) = self.finder_mut(fid) else { return };
            if let Some(editor) = f.editor {
                // The editor shows in the preview pane; the file list waits while it's open.
                let body = f.body_rect();
                if preview && layout::contains(body, x, y) {
                    self.term_mouse(client, editor, body, &ev);
                }
                return;
            }
            let action = f.handle_mouse(&ev, preview);
            if preview && f.mouse_held() {
                self.drag = Some(Drag::Finder { finder: fid });
            }
            self.finder_action(fid, action);
            return;
        }
        match self.panes.get_mut(&id) {
            Some(Pane::Finder(_) | Pane::Preview { .. }) => {}
            Some(Pane::Term(_)) => {
                // A click on the frame only focuses.
                let body = self.body(rect);
                if layout::contains(body, x, y) {
                    self.term_mouse(client, id, body, &ev);
                }
            }
            None => {}
        }
    }

    /// Continues a drag that started earlier. Returns true if the event was used.
    fn mouse_drag(&mut self, client: ClientId, ev: &MouseEvent) -> bool {
        let Some(drag) = self.drag.take() else { return false };
        let done = matches!(ev.kind, MouseEventKind::Up(_));
        let moving = matches!(ev.kind, MouseEventKind::Drag(_));
        if !done && !moving {
            self.drag = Some(drag);
            return false;
        }
        match drag {
            Drag::Border { path, area, vertical } => {
                if moving {
                    let pos = if vertical { ev.column } else { ev.row };
                    let ratio = layout::drag_ratio(pos, area, vertical, self.frames);
                    if let Some(tab) = self.tabs.get_mut(self.active) {
                        tab.root.set_ratio(&path, ratio);
                    }
                    self.apply_layout();
                    self.drag = Some(Drag::Border { path, area, vertical });
                }
            }
            Drag::Select { pane, rect, start, mut started } => {
                let mut copied = None;
                if let Some(p) = self.term(pane) {
                    let mut term = p.term.lock();
                    let point = viewport_point(&term, rect, ev.column, ev.row);
                    if moving {
                        if !started {
                            term.selection = Some(Selection::new(SelectionType::Simple, start, Side::Left));
                            started = true;
                        }
                        let side = if point >= start { Side::Right } else { Side::Left };
                        if let Some(sel) = term.selection.as_mut() {
                            sel.update(point, side);
                        }
                    } else if started {
                        copied = term.selection_to_string();
                    }
                }
                if moving {
                    self.drag = Some(Drag::Select { pane, rect, start, started });
                } else if let Some(text) = copied {
                    self.copy_to_clipboard(Some(client), &text);
                }
            }
            Drag::Forward { pane, rect } => {
                if let Some(p) = self.term(pane) {
                    let mode = *p.term.lock().mode();
                    let col = ev.column.clamp(rect.x, rect.x + rect.width.saturating_sub(1)) - rect.x;
                    let row = ev.row.clamp(rect.y, rect.y + rect.height.saturating_sub(1)) - rect.y;
                    if let Some(bytes) = input::encode_mouse(ev, col, row, mode) {
                        p.write(bytes);
                    }
                }
                if moving {
                    self.drag = Some(Drag::Forward { pane, rect });
                }
            }
            Drag::Finder { finder } => {
                let Some(f) = self.finder_mut(finder) else { return true };
                let action = f.handle_mouse(ev, true);
                if moving && f.mouse_held() {
                    self.drag = Some(Drag::Finder { finder });
                }
                self.finder_action(finder, action);
            }
        }
        self.dirty = true;
        true
    }

    fn term_mouse(&mut self, client: ClientId, id: PaneId, rect: Rect, ev: &MouseEvent) {
        let Some(term_ref) = self.term(id).map(|p| p.term.clone()) else { return };
        let (col, row) = (ev.column - rect.x, ev.row - rect.y);
        let mut out = Vec::new();
        let mut copied = None;
        {
            let mut term = term_ref.lock();
            let mode = *term.mode();
            // Shift bypasses the program's mouse handling, so you can always select text.
            let app_mouse = input::wants_mouse(mode) && !ev.modifiers.contains(KeyModifiers::SHIFT);
            match ev.kind {
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                    let up = ev.kind == MouseEventKind::ScrollUp;
                    if app_mouse {
                        out.extend(input::encode_mouse(ev, col, row, mode).unwrap_or_default());
                    } else if mode.contains(TermMode::ALT_SCREEN) {
                        if mode.contains(TermMode::ALTERNATE_SCROLL) {
                            let arrow = KeyEvent::new(if up { KeyCode::Up } else { KeyCode::Down }, KeyModifiers::NONE);
                            out.extend(input::encode_key(&arrow, mode).unwrap_or_default().repeat(3));
                        }
                    } else {
                        term.scroll_display(Scroll::Delta(if up { 3 } else { -3 }));
                    }
                }
                MouseEventKind::Down(MouseButton::Left) if !app_mouse => {
                    let point = viewport_point(&term, rect, ev.column, ev.row);
                    let count = match self.last_click {
                        Some((t, pid, pt, n))
                            if pid == id && pt == point && t.elapsed() < Duration::from_millis(400) =>
                        {
                            n % 3 + 1
                        }
                        _ => 1,
                    };
                    self.last_click = Some((Instant::now(), id, point, count));
                    term.selection = None;
                    match count {
                        1 => self.drag = Some(Drag::Select { pane: id, rect, start: point, started: false }),
                        n => {
                            let ty = if n == 2 { SelectionType::Semantic } else { SelectionType::Lines };
                            term.selection = Some(Selection::new(ty, point, Side::Left));
                            copied = term.selection_to_string();
                        }
                    }
                }
                _ if app_mouse => {
                    out.extend(input::encode_mouse(ev, col, row, mode).unwrap_or_default());
                    if matches!(ev.kind, MouseEventKind::Down(_)) {
                        self.drag = Some(Drag::Forward { pane: id, rect });
                    }
                }
                _ => {}
            }
        }
        if let Some(p) = self.term(id) {
            p.write(out);
        }
        if let Some(text) = copied {
            self.copy_to_clipboard(Some(client), &text);
        }
    }

    // ----- CLI commands -----

    fn command(&mut self, cmd: Command, from: ClientId) -> anyhow::Result<String> {
        Ok(match cmd {
            Command::Info => {
                let attached = self.clients.values().filter(|c| c.attached).count();
                format!("{} tabs, {} attached", self.tabs.len(), attached)
            }
            Command::Kill { forget } => {
                self.quit = true;
                self.forget = forget;
                String::new()
            }
            Command::EnsureTab => {
                if self.tabs.is_empty() {
                    self.new_tab(None, SpawnOptions::default())?;
                }
                String::new()
            }
            Command::Finder { dir } => {
                let dir = match dir {
                    Some(d) => d,
                    None => self.focused_cwd().context("no folder given")?,
                };
                if !dir.is_dir() {
                    bail!("{} is not a folder", dir.display());
                }
                self.new_finder_tab(dir).to_string()
            }
            Command::Action(a) => self.cli_action(a, from)?,
        })
    }

    // ----- drawing -----

    /// A tab's name on the tab bar. A renamed tab shows its name. Otherwise a finder tab is "finder", or
    /// "finder: <folder>" when there are several, and other tabs show their focused pane's folder.
    fn tab_label(&self, tab: &Tab) -> String {
        if !tab.auto_name {
            return tab.name.clone();
        }
        if let Some(files) = self.tab_finder(tab) {
            let several = self.tabs.iter().filter(|t| self.is_finder_tab(t)).nth(1).is_some();
            return match self.pane_cwd(files) {
                Some(dir) if several => format!("{FINDER_TAB}: {}", folder_label(&dir)),
                _ => FINDER_TAB.to_owned(),
            };
        }
        self.pane_cwd(tab.focus).map(|dir| folder_label(&dir)).unwrap_or_else(|| tab.name.clone())
    }

    fn render_all(&mut self) {
        self.dirty = false;
        let ids: Vec<ClientId> = self.clients.iter().filter(|(_, c)| c.attached).map(|(id, _)| *id).collect();
        for id in ids {
            let (cols, rows, graphics, read_only, shown) = match self.clients.get(&id) {
                Some(c) => (c.cols, c.rows, c.graphics, c.read_only, c.shown.clone()),
                None => continue,
            };
            let frame = self.compose(cols, rows, graphics, read_only, &shown);
            for job in frame.jobs {
                self.images.request(job);
            }
            let Some(client) = self.clients.get_mut(&id) else { continue };
            client.tab_zones = frame.zones;
            client.status_zones = frame.status_zones;
            let buf = frame.buf;
            let clear = client.prev.is_none();
            let mut prev = client.prev.take().unwrap_or_else(|| Buffer::empty(buf.area));
            let prev_cursor = if clear { None } else { client.prev_cursor };
            // A full redraw starts from a blank screen: every image is drawn again.
            let shown = if clear { Vec::new() } else { std::mem::take(&mut client.shown) };
            let touched: Vec<(u16, u16)> = prev.diff(&buf).iter().map(|(x, y, _)| (*x, *y)).collect();
            let changes =
                images::changes(&shown, &frame.images, |r| touched.iter().any(|(x, y)| layout::contains(r, *x, *y)));
            let mut overlay = Vec::new();
            if clear && graphics.protocol == ImageProtocol::Kitty {
                overlay.extend_from_slice(b"\x1b_Ga=d,d=A,q=2\x1b\\");
            }
            for p in &changes.remove {
                if p.key.protocol == ImageProtocol::Kitty {
                    overlay.extend(images::kitty_delete(p.key.kitty_id()));
                } else {
                    // Sixel and iTerm2 pictures are erased by drawing the cells under them again.
                    invalidate(&mut prev, p.rect);
                }
            }
            for p in &changes.add {
                overlay.extend(format!("\x1b[{};{}H", p.rect.y + 1, p.rect.x + 1).into_bytes());
                overlay.extend_from_slice(&p.bytes);
            }
            let bytes = encode_frame(&prev, &buf, prev_cursor, frame.cursor, clear, &overlay);
            if bytes.is_empty() {
                client.prev = Some(buf);
                client.shown = frame.images;
                continue;
            }
            match client.tx.try_send(ServerMsg::Output(bytes)) {
                Ok(()) => {
                    client.prev = Some(buf);
                    client.prev_cursor = frame.cursor;
                    client.shown = frame.images;
                }
                // The client is behind: skip this frame and redraw everything when it catches up.
                Err(TrySendError::Full(_)) => self.dirty = true,
                Err(TrySendError::Disconnected(_)) => {}
            }
        }
    }

    /// The full screen for a client of `cols` × `rows` whose terminal shows images as `graphics` says. `shown`
    /// is what the client's terminal has on screen now.
    fn compose(
        &self,
        cols: u16,
        rows: u16,
        graphics: protocol::Graphics,
        read_only: bool,
        shown: &[images::Placed],
    ) -> Frame {
        let mut buf = Buffer::empty(Rect::new(0, 0, cols, rows));
        let zones = self.draw_tab_bar(&mut buf);
        let content = self.content_area();
        // A client bigger than the layout sees dots outside it.
        if cols > content.width || rows.saturating_sub(2) > content.height {
            fill(&mut buf, Rect::new(0, 1, cols, rows.saturating_sub(2)), "·", Style::default().fg(Color::DarkGray));
            fill(&mut buf, content, " ", Style::default());
        }
        let mut cursor = None;
        let cursor_allowed = match &self.mode {
            Mode::Modal(m) => !matches!(m, Modal::Scroll | Modal::Search),
            Mode::Select(_) => true,
            _ => false,
        };
        // As zellij does, the focused frame has one colour normally and another while a mode is active: the
        // brand's cyan and yellow.
        let accent = match self.mode {
            Mode::Modal(Modal::Normal | Modal::Locked) => FOCUS,
            _ => MODE,
        };
        // Real images need a protocol, no overlay on top, and for sixel the cell size in pixels.
        let protocol = graphics.protocol;
        let popup = self.focused_finder_list();
        let real = protocol != ImageProtocol::Blocks
            && !matches!(self.mode, Mode::Help)
            && !popup.is_some_and(Finder::popup_covers_preview)
            && (protocol != ImageProtocol::Sixel || graphics.cell_px.is_some());
        let mut slots = Vec::new();
        if let Some(tab) = self.tabs.get(self.active) {
            let layout = self.tab_layout(tab);
            for (id, rect) in &layout.panes {
                let focused = *id == tab.focus;
                let look = PaneLook { focused, show_cursor: focused && cursor_allowed, accent };
                if let Some(c) = self.draw_pane(&mut buf, *id, *rect, look, real.then_some(&mut slots)) {
                    cursor = Some(c);
                }
            }
            if !self.frames {
                draw_separators(&mut buf, &layout.separators, layout.rect_of(tab.focus));
            }
        }
        let mut placed = Vec::new();
        let mut jobs = Vec::new();
        for slot in slots {
            let cell = graphics.cell_px.unwrap_or(images::DEFAULT_CELL);
            let (rect, px) = images::fit(slot.img.width(), slot.img.height(), slot.area, cell, protocol);
            let key = images::ImageKey { id: slot.id, protocol, cells: (rect.width, rect.height), px };
            let on_screen = rect.right() <= cols && rect.bottom() <= rows.saturating_sub(1);
            match self.images.get(&key).filter(|_| on_screen) {
                Some(bytes) => placed.push(images::Placed { key, rect, bytes }),
                None => {
                    if on_screen {
                        jobs.push(images::Job { key, img: slot.img.clone() });
                    }
                    // A scrolled PDF page keeps the picture that's there until the new one is encoded.
                    let kept = images::still_shown(shown, slot.area, protocol).filter(|_| slot.keep && on_screen);
                    match kept {
                        Some(old) => placed.push(old),
                        None => {
                            let (w, h) = (slot.area.width.max(1), slot.area.height.max(1));
                            finder::draw_blocks(&mut buf, &finder::view::image_cells(&slot.img, w, h), slot.area);
                        }
                    }
                }
            }
        }
        // A finder's menu, or its "delete for good?" question, goes over the panes.
        if let Some(f) = popup {
            f.render_popup(&mut buf);
        }
        let mut status_zones = Vec::new();
        if rows >= 2 {
            status_zones = self.draw_status(&mut buf, rows - 1, read_only);
        }
        if matches!(self.mode, Mode::Help) {
            self.draw_help(&mut buf);
            cursor = None;
        }
        // Never place the cursor on the tab or status bar.
        let cursor = cursor.filter(|c| c.y >= 1 && c.y + 1 < rows && c.x < cols);
        Frame { buf, cursor, zones, status_zones, images: placed, jobs }
    }

    /// A pane's frame title: its name if it was renamed, otherwise its title or program.
    fn pane_title(&self, id: PaneId) -> String {
        if let Mode::RenamePane { pane, .. } = &self.mode
            && *pane == id
        {
            return format!("{}▏", self.pane_names.get(&id).map_or("", String::as_str));
        }
        if let Some(name) = self.pane_names.get(&id).filter(|n| !n.is_empty()) {
            return name.clone();
        }
        match self.panes.get(&id) {
            Some(Pane::Term(p)) => p.display_title(),
            Some(Pane::Finder(f)) => finder::home_relative(&f.dir),
            Some(Pane::Preview { .. }) => "preview".into(),
            None => String::new(),
        }
    }

    fn draw_pane(
        &self,
        buf: &mut Buffer,
        id: PaneId,
        rect: Rect,
        look: PaneLook,
        slots: Option<&mut Vec<finder::ImageSlot>>,
    ) -> Option<Cursor> {
        let PaneLook { focused, show_cursor, accent } = look;
        match self.panes.get(&id)? {
            Pane::Term(p) => {
                let body = self.body(rect);
                let (scroll, others) = {
                    let term = p.term.lock();
                    let offset = term.grid().display_offset();
                    let scroll = (offset > 0).then(|| format!("SCROLL: {offset}/{}", term.grid().history_size()));
                    let others = match &self.search {
                        Some(s) if s.pane == id => s.visible(&term),
                        _ => Vec::new(),
                    };
                    (scroll, others)
                };
                if self.frames {
                    let style = if focused {
                        Style::default().fg(accent).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    draw_frame(buf, rect, &self.pane_title(id), scroll.as_deref().unwrap_or(""), style);
                }
                let search_match = match &self.mode {
                    Mode::Select(c) if c.pane == id => c.last_match.as_ref(),
                    _ => self.search.as_ref().filter(|s| s.pane == id).and_then(|s| s.current.as_ref()),
                };
                let decor = TermDecor {
                    show_cursor,
                    search_match,
                    other_matches: &others,
                    scroll_overlay: !self.frames,
                    colors: self.pane_colors.get(&id).copied().unwrap_or_default(),
                };
                draw_term(buf, body, p, &decor)
            }
            Pane::Finder(f) => {
                f.render_list(buf, rect, focused, accent);
                None
            }
            Pane::Preview { finder } => {
                let Some(Pane::Finder(f)) = self.panes.get(finder) else { return None };
                let editor = f.editor.and_then(|e| self.term(e));
                f.render_preview(buf, rect, focused, accent, editor, slots).filter(|_| show_cursor)
            }
        }
    }

    fn draw_tab_bar(&self, buf: &mut Buffer) -> Vec<TabZone> {
        let width = buf.area.width;
        let mut zones = Vec::new();
        let mut x = 0u16;
        let normal = Style::default().fg(Color::White).bg(Color::DarkGray);
        let active = Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD);
        let session = format!(" {} ", self.name);
        let right = width.saturating_sub(session.len() as u16);
        let renaming = matches!(self.mode, Mode::RenameTab { .. });
        let mut number = 0;
        for (i, tab) in self.tabs.iter().enumerate() {
            let zoom = if tab.zoomed { " (FULLSCREEN)" } else { "" };
            let sync = if tab.sync { " (SYNC)" } else { "" };
            let name = if renaming && i == self.active { format!("{}▏", tab.name) } else { self.tab_label(tab) };
            // Finder tabs, always first, have no number; the others count from 1.
            let label = if self.is_finder_tab(tab) {
                format!(" {name}{zoom}{sync} ")
            } else {
                number += 1;
                format!(" {number} {name}{zoom}{sync} ")
            };
            let style = if i == self.active { active } else { normal };
            let w = put_str(buf, x, 0, &label, style, right.saturating_sub(x));
            zones.push((x, x + w, TabHit::Tab(i)));
            x += w;
            // Its ×, which closes it, if there's room after the whole label. A label cut off at the right fills
            // the room, so it gets none.
            if x + 2 <= right {
                let w = put_str(buf, x, 0, "× ", style, 2);
                zones.push((x, x + w, TabHit::Close(i)));
                x += w;
            }
            x += 1;
            if x >= right {
                break;
            }
        }
        if x + 3 <= right {
            let w = put_str(buf, x, 0, " + ", Style::default().fg(Color::DarkGray), 3);
            zones.push((x, x + w, TabHit::New));
        }
        put_str(buf, right, 0, &session, Style::default().fg(Color::Black).bg(Color::Blue), width - right);
        zones
    }
}

/// How to draw a pane: whether it has focus, shows the program's cursor, and its frame colour.
#[derive(Clone, Copy)]
struct PaneLook {
    focused: bool,
    show_cursor: bool,
    accent: Color,
}

/// What a tab without a name shows: the last part of its folder, "~" for home and "/" for the root.
fn folder_label(dir: &std::path::Path) -> String {
    if crate::paths::home_dirs().iter().any(|home| home == dir) {
        return "~".into();
    }
    match dir.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => dir.display().to_string(),
    }
}

/// Makes the cells in `rect` look changed, so the next frame draws them again (erasing a picture there).
fn invalidate(buf: &mut Buffer, rect: Rect) {
    let rect = rect.intersection(buf.area);
    for y in rect.top()..rect.bottom() {
        for x in rect.left()..rect.right() {
            if let Some(c) = buf.cell_mut((x, y)) {
                c.set_symbol("\u{1}");
            }
        }
    }
}

/// The grid point under screen position (x, y) inside a pane drawn at `rect`.
fn viewport_point<T>(term: &alacritty_terminal::Term<T>, rect: Rect, x: u16, y: u16) -> Point {
    let col = usize::from(x.clamp(rect.x, rect.x + rect.width.saturating_sub(1)) - rect.x);
    let row = i32::from(y.clamp(rect.y, rect.y + rect.height.saturating_sub(1)) - rect.y);
    let offset = term.grid().display_offset() as i32;
    let col = col.min(term.columns().saturating_sub(1));
    Point::new(Line(row - offset), Column(col))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn unnamed_tabs_show_their_folder() {
        assert_eq!(folder_label(Path::new("/home/u/terminal-browser/crates")), "crates");
        assert_eq!(folder_label(Path::new("/")), "/");
        if let Some(home) = std::env::var_os("HOME") {
            assert_eq!(folder_label(Path::new(&home)), "~");
            assert_eq!(folder_label(&Path::new(&home).join("notes")), "notes");
            // The kernel reports a shell's folder by its real path, which can differ from $HOME.
            assert_eq!(folder_label(&Path::new(&home).canonicalize().unwrap()), "~");
        }
    }

    /// A server with two named tabs, `a` and `b`, standing in for shells (their panes don't exist), and a folder
    /// holding `alpha` and `beta` for finders.
    fn two_tabs() -> (Server, tempfile::TempDir) {
        let (tx, _rx) = mpsc::channel();
        let mut s = Server::new("t", tx);
        for name in ["a", "b"] {
            let id = s.alloc_pane();
            let tab = s.make_tab(Some(name.into()), id);
            s.tabs.push(tab);
        }
        s.active = 1;
        let dir = tempfile::tempdir().unwrap();
        for d in ["alpha", "beta"] {
            fs::create_dir(dir.path().join(d)).unwrap();
        }
        (s, dir)
    }

    fn labels(s: &Server) -> Vec<String> {
        s.tabs.iter().map(|t| s.tab_label(t)).collect()
    }

    fn tab_bar(s: &Server) -> String {
        let mut buf = Buffer::empty(Rect::new(0, 0, 80, 1));
        s.draw_tab_bar(&mut buf);
        (0..80).map(|x| buf[(x, 0)].symbol()).collect::<String>().trim_end().to_owned()
    }

    #[test]
    fn finder_tabs_go_left_after_other_finders() {
        let (mut s, dir) = two_tabs();
        s.new_finder_tab(dir.path().join("alpha"));
        s.keep_finders_left();
        assert_eq!(labels(&s), ["finder", "a", "b"]);
        assert_eq!(s.active, 0, "the new finder is active");
        // A second finder goes after the first; now each shows its folder.
        s.new_finder_tab(dir.path().join("beta"));
        s.keep_finders_left();
        assert_eq!(labels(&s), ["finder: alpha", "finder: beta", "a", "b"]);
        assert_eq!(s.active, 1);
        assert!(tab_bar(&s).starts_with(" finder: alpha ×   finder: beta ×   1 a ×   2 b ×   + "), "{}", tab_bar(&s));
        // Numbers skip the finders.
        assert_eq!(s.numbered_tab(1), Some(2));
        assert_eq!(s.numbered_tab(2), Some(3));
        assert_eq!(s.numbered_tab(3), None);
        assert_eq!(s.numbered_tab(0), None);
        // With one finder left it's plain "finder" again.
        s.close_tab_at(0);
        s.keep_finders_left();
        assert_eq!(labels(&s), ["finder", "a", "b"]);
    }

    #[test]
    fn each_tab_has_a_close_button() {
        let (s, _dir) = two_tabs();
        let mut buf = Buffer::empty(Rect::new(0, 0, 80, 1));
        let zones = s.draw_tab_bar(&mut buf);
        assert!(tab_bar(&s).starts_with(" 1 a ×   2 b ×   + "), "{}", tab_bar(&s));
        // " 1 a " is columns 0–4 and its "× " 5–6; a gap; " 2 b " 8–12 and "× " 13–14; a gap; " + " 16–18.
        assert_eq!(
            zones,
            [
                (0, 5, TabHit::Tab(0)),
                (5, 7, TabHit::Close(0)),
                (8, 13, TabHit::Tab(1)),
                (13, 15, TabHit::Close(1)),
                (16, 19, TabHit::New),
            ]
        );
        // A tab cut off at the right edge gets no ×. The session's name takes the last 3 columns.
        let mut buf = Buffer::empty(Rect::new(0, 0, 14, 1));
        let zones = s.draw_tab_bar(&mut buf);
        assert_eq!(zones, [(0, 5, TabHit::Tab(0)), (5, 7, TabHit::Close(0)), (8, 11, TabHit::Tab(1))]);
    }

    #[test]
    fn tabs_move_within_their_group() {
        let (mut s, dir) = two_tabs();
        s.new_finder_tab(dir.path().join("alpha"));
        s.new_finder_tab(dir.path().join("beta"));
        s.keep_finders_left();
        // `a` can't pass the finders: moving it left wraps to the end of the numbered tabs, and back.
        s.active = 2;
        s.move_tab(false);
        assert_eq!(labels(&s), ["finder: alpha", "finder: beta", "b", "a"]);
        assert_eq!(s.active, 3);
        s.move_tab(true);
        assert_eq!(labels(&s), ["finder: alpha", "finder: beta", "a", "b"]);
        assert_eq!(s.active, 2);
        // A finder moves only among finders.
        s.active = 1;
        s.move_tab(true);
        assert_eq!(labels(&s), ["finder: beta", "finder: alpha", "a", "b"]);
        assert_eq!(s.active, 0);
    }

    #[test]
    fn a_tab_that_gets_a_finder_goes_left() {
        let (mut s, dir) = two_tabs();
        s.new_finder_tab(dir.path().join("alpha"));
        s.keep_finders_left();
        // The finder's file list moves into `b`, which becomes a finder tab; its name stays.
        let files = s.tabs[0].focus;
        s.tabs[0].root.remove(files);
        s.tabs[0].focus = s.tabs[0].root.panes()[0];
        let b = s.tabs[2].focus;
        s.tabs[2].root.split(b, files, SplitDir::Right);
        s.active = 2;
        s.keep_finders_left();
        assert_eq!(labels(&s), ["finder: alpha", "b", "a"]);
        assert_eq!(s.active, 1, "b is still active");
        assert_eq!(s.numbered_tab(1), Some(2));
    }
}
