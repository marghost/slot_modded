//! slot_modded: the gen1recomp cart's pages. "Get gen1recomp" installs
//! gen1recomp_slot_modded, with or without its QoL mods, and starts it on
//! its GAMES page; "gen1recomp Tools" updates it, opens GAMES to import or
//! remove games, and turns its QoL mods on or off. X lists the QoL mods.
//! What to get comes from `install.json` (see `ports::install`), read again
//! each time the page opens.
//!
//! The app lays the pages out (`gen1_items`), the frontend makes their
//! faces (`slot_ui::gen1_face`). While a job runs the page shows how far it
//! is, and stays up until the job is done.

use super::*;
use crate::ports::install::{self, CheckFail, Job, Recipe};
use slot_ui::{Gen1Face, GEN1_DIM, GEN1_INK, GEN1_RED};

/// What the app keeps for the gen1recomp cart.
#[derive(Default)]
pub(super) struct Gen1App {
    page: Option<Page>,
    /// Reading `install.json`, as the page opens.
    check: Option<install::Check>,
    /// What that read.
    recipe: Option<Result<Recipe, CheckFail>>,
    /// The install, update or QoL change under way.
    job: Option<install::Install>,
    seen: install::Seen,
    /// Why the last job failed, for the page to say.
    failed: Option<String>,
    /// gen1recomp is to start, with this set, when the cart next goes in.
    armed: Option<Vec<(String, String)>>,
    /// A job ended away from the shelf: the shelf is scanned once back.
    rescan_due: bool,
    /// The page's faces, as the frontend made them.
    text: Vec<(TexId, u32, u32)>,
}

/// The page, open.
struct Page {
    /// gen1recomp Tools: the row picked.
    row: usize,
    /// Get gen1recomp: whether to install the QoL mods too.
    qol: bool,
    /// The QoL mods' list is open over the page.
    list: bool,
}

/// gen1recomp Tools' rows, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Update,
    Games,
    Qol,
}

const ROWS: [Row; 3] = [Row::Update, Row::Games, Row::Qol];

/// Where a face goes: `x` is its left, middle or right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Left,
    Mid,
    Right,
    /// Just after the face before it, `x` further on.
    After,
}

/// One thing on the page.
#[derive(Clone, Debug, PartialEq)]
enum Item {
    /// A face, its middle at `y`.
    Face(Gen1Face, f32, f32, Anchor),
    Rect([f32; 4], [f32; 4]),
    /// An outline round a picked row.
    Frame([f32; 4]),
}

/// The longest status line, in letters.
const LINE_MAX: usize = 48;

/// What a failure says on the page: its first part, short.
fn short(why: &str) -> String {
    let first = why.lines().next().unwrap_or(why);
    match first.chars().count() > LINE_MAX {
        true => format!(
            "{}...",
            first.chars().take(LINE_MAX - 3).collect::<String>()
        ),
        false => first.to_string(),
    }
}

fn text(label: impl Into<String>, px: u8, ink: [u8; 3]) -> Gen1Face {
    Gen1Face::Text {
        label: label.into(),
        px,
        ink,
    }
}

fn hint(button: char, label: &str) -> Gen1Face {
    Gen1Face::Hint {
        button,
        label: label.into(),
    }
}

/// Megabytes, rounded, as the page says them.
fn megabytes(bytes: u64) -> u64 {
    (bytes + 512 * 1024) / (1024 * 1024)
}

impl App {
    /// Whether the cart at `at` is the gen1recomp cart: if so, its page opens
    /// instead, unless gen1recomp is to start now. True when it may go in.
    pub(super) fn gen1_may_insert(&mut self, at: usize) -> bool {
        let Some(cart) = self.shelf().carts.get(at) else {
            return false;
        };
        let rom = cart.rom.clone();
        if install::is_tool(&rom) {
            if self.kid_locked() {
                return false;
            }
            if self.gen1_app.armed.is_some() && self.gen1_app.job.is_none() {
                return true;
            }
            self.open_gen1_page();
            return false;
        }
        // gen1recomp's own carts wait for an install or update to finish.
        if self.gen1_app.job.is_some() && install::is_gen1recomp_port(&rom) {
            self.open_gen1_page();
            return false;
        }
        true
    }

    /// What to hand the device to for the cart `rom`: gen1recomp, with what
    /// it was armed with, for the gen1recomp cart; `None` for any other.
    pub(super) fn gen1_hand_off(&mut self, rom: &Path) -> Option<crate::outside::Outside> {
        if !install::is_tool(rom) {
            return None;
        }
        let env = self.gen1_app.armed.take().unwrap_or_default();
        let root = self.root.as_ref()?;
        let script = crate::ports::ports_dir(root).join(install::SCRIPT);
        Some(crate::outside::Outside::Port(script, env))
    }

    /// The cart gen1recomp's boot screen is made from: gen1recomp's own
    /// script, for the gen1recomp cart.
    pub(super) fn gen1_boot_cart(&self, mut cart: Cart) -> Cart {
        if let (true, Some(root)) = (install::is_tool(&cart.rom), &self.root) {
            cart.rom = crate::ports::ports_dir(root).join(install::SCRIPT);
        }
        cart
    }

    fn open_gen1_page(&mut self) {
        let qol = self.gen1_app.page.as_ref().is_some_and(|p| p.qol);
        self.gen1_app.page = Some(Page {
            row: 0,
            qol,
            list: false,
        });
        if self.gen1_app.job.is_some() {
            return;
        }
        self.gen1_app.failed = None;
        self.check_gen1_recipe();
    }

    /// Reads `install.json` again, over Wi-Fi unless it is a file.
    fn check_gen1_recipe(&mut self) {
        if self.gen1_app.check.is_some() {
            return;
        }
        if !self.gen1_local() && !self.wifi_up() {
            self.gen1_app.recipe = Some(Err(CheckFail::Offline));
            return;
        }
        self.gen1_app.recipe = None;
        self.gen1_app.check = Some(install::Check::start());
    }

    /// Keeps up with `install.json` being read and the job under way.
    pub(super) fn poll_gen1(&mut self) {
        if let Some(done) = self.gen1_app.check.as_mut().and_then(|c| c.finished()) {
            self.gen1_app.check = None;
            if let Err(e) = &done {
                eprintln!("slot: gen1recomp: install.json: {e:?}");
            }
            self.gen1_app.recipe = Some(done);
        }
        if self.gen1_app.rescan_due && self.on_shelf() {
            self.gen1_app.rescan_due = false;
            self.restock_ports();
        }
        let now = self.now();
        let Some(job) = &mut self.gen1_app.job else {
            return;
        };
        self.gen1_app.seen = job.seen();
        let Some(done) = job.finished() else {
            if self.gen1_app.page.is_none() && !self.hud.toast_visible(now) {
                self.hud.toast(Toast::Gen1Installing, now);
            }
            return;
        };
        let kind = job.job;
        self.gen1_app.job = None;
        let open = self.gen1_app.page.is_some();
        match done {
            Ok(()) => {
                self.hud.toast(Toast::Gen1Ready, now);
                if !self.on_shelf() {
                    self.gen1_app.rescan_due = true;
                    return;
                }
                // The cart may have a new name now: find it again.
                let stem = self.selected_stem().map(str::to_string);
                self.restock_ports();
                if stem.as_deref() == Some(install::GET) {
                    self.select_here(install::TOOLS);
                }
                if open && matches!(kind, Job::Install { .. }) {
                    self.start_gen1(true);
                }
            }
            Err(e) => {
                self.gen1_app.failed = Some(short(&e));
                if !open {
                    self.hud.toast(Toast::Gen1Failed, now);
                }
            }
        }
    }

    /// Picks the cart `stem` on this shelf, when it is on it.
    fn select_here(&mut self, stem: &str) {
        let found = self
            .shelf()
            .carts
            .iter()
            .position(|c| c.platform == Platform::Ports && c.stem == stem);
        if let Some(i) = found {
            self.shelf_mut().select(i);
        }
    }

    /// Starts gen1recomp from the gen1recomp cart, on its GAMES page when
    /// `games`: the page closes and the cart goes in.
    fn start_gen1(&mut self, games: bool) {
        let mut env = match &self.gen1_app.recipe {
            Some(Ok(recipe)) => recipe.env.clone(),
            _ => Vec::new(),
        };
        if games && !env.iter().any(|(k, _)| k == "POKEPORT_OPEN_IMPORT") {
            env.push(("POKEPORT_OPEN_IMPORT".into(), "1".into()));
        }
        self.gen1_app.armed = Some(env);
        self.gen1_app.page = None;
        if self.on_shelf() {
            self.insert(true);
        }
        // Without the runtime the cart goes in once it is on the card. Not
        // gone in otherwise, the next A on it opens the page again.
        if !self.seated_outside() && !self.ports_fetching() {
            self.gen1_app.armed = None;
        }
    }

    fn start_gen1_job(&mut self, job: Job) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(Ok(recipe)) = &self.gen1_app.recipe else {
            return;
        };
        let recipe = recipe.clone();
        eprintln!("slot: gen1recomp: {job:?} to {}", recipe.pack);
        self.gen1_app.failed = None;
        self.gen1_app.seen = install::Seen::default();
        self.gen1_app.job = Some(install::Install::start(root, recipe, job));
    }

    fn gen1_installed(&self) -> bool {
        self.root.as_ref().is_some_and(|r| install::installed(r))
    }

    fn gen1_on_card(&self) -> install::Record {
        self.root
            .as_ref()
            .map(|r| install::on_card(r))
            .unwrap_or_default()
    }

    /// Whether `install.json` is read from a file, not over Wi-Fi.
    fn gen1_local(&self) -> bool {
        std::env::var(install::RECIPE_VAR)
            .is_ok_and(|v| !v.starts_with("https://") && !v.starts_with("http://"))
    }

    /// Whether the console is online: every install downloads from GitHub.
    /// A PC, which has no Wi-Fi of slot's own, counts as online.
    fn gen1_online(&self) -> bool {
        self.wifi_up() || !cfg!(feature = "device")
    }

    /// Whether the page is open.
    pub(super) fn gen1_page_open(&self) -> bool {
        self.gen1_app.page.is_some()
    }

    pub(super) fn gen1_page_input(&mut self, action: Action) {
        let Action::GbaDown(btn) = action else {
            return;
        };
        // The page stays up until the job is done: no button hides it.
        if self.gen1_app.job.is_some() {
            return;
        }
        let installed = self.gen1_installed();
        let Some(page) = &mut self.gen1_app.page else {
            return;
        };
        if page.list {
            match btn {
                Btn::B | Btn::X => page.list = false,
                Btn::Y => self.gen1_toggle_qol(),
                _ => {}
            }
            return;
        }
        match btn {
            Btn::B => self.gen1_app.page = None,
            Btn::X => page.list = true,
            Btn::Y => self.gen1_toggle_qol(),
            Btn::A if !installed => self.gen1_install(),
            Btn::Up if installed => page.row = page.row.saturating_sub(1),
            Btn::Down if installed => page.row = (page.row + 1).min(ROWS.len() - 1),
            Btn::A => match ROWS[page.row.min(ROWS.len() - 1)] {
                Row::Update => self.gen1_update(),
                Row::Games => self.start_gen1(true),
                Row::Qol => self.gen1_toggle_qol(),
            },
            _ => {}
        }
    }

    /// `install.json` could not be read: read it again. True if so.
    fn gen1_retry(&mut self) -> bool {
        let failed = matches!(self.gen1_app.recipe, Some(Err(_)));
        if failed {
            self.gen1_app.failed = None;
            self.check_gen1_recipe();
        }
        failed
    }

    fn gen1_install(&mut self) {
        if !self.gen1_online() {
            return;
        }
        if self.gen1_retry() {
            return;
        }
        let qol = self.gen1_app.page.as_ref().is_some_and(|p| p.qol);
        self.start_gen1_job(Job::Install { qol });
    }

    fn gen1_update(&mut self) {
        if self.gen1_retry() {
            return;
        }
        let had = self.gen1_on_card();
        let newer = match &self.gen1_app.recipe {
            Some(Ok(recipe)) => install::update_for(recipe, &had),
            _ => false,
        };
        if newer {
            self.start_gen1_job(Job::Update);
        }
    }

    /// Y, or A on QoL Mods: the choice before an install, the mods
    /// themselves after (off needs no download, only the folders
    /// `install.json` names).
    fn gen1_toggle_qol(&mut self) {
        if !self.gen1_installed() {
            if let Some(page) = &mut self.gen1_app.page {
                page.qol = !page.qol;
            }
            return;
        }
        if self.gen1_retry() {
            return;
        }
        let on = self.gen1_on_card().qol;
        self.start_gen1_job(Job::Qol(!on));
    }

    /// The faces of the page, in the order `gen1_items` places them, for
    /// the frontend to make.
    pub fn gen1_page_faces(&self) -> Vec<Gen1Face> {
        self.gen1_items()
            .into_iter()
            .filter_map(|i| match i {
                Item::Face(face, ..) => Some(face),
                _ => None,
            })
            .collect()
    }

    pub fn set_gen1_text(&mut self, text: Vec<(TexId, u32, u32)>) {
        self.gen1_app.text = text;
    }

    /// What the page shows, and where.
    fn gen1_items(&self) -> Vec<Item> {
        let Some(page) = &self.gen1_app.page else {
            return Vec::new();
        };
        let c = self.canvas();
        let mut out = Vec::new();
        if let Some(job) = &self.gen1_app.job {
            self.gen1_job_items(job.job, c, &mut out);
        } else if page.list {
            self.gen1_list_items(page, c, &mut out);
        } else if self.gen1_installed() {
            self.gen1_tools_items(page, c, &mut out);
        } else {
            self.gen1_get_items(page, c, &mut out);
        }
        out
    }

    /// Where the button hints sit: the lowest row, and the one over it.
    fn gen1_hint_rows(c: Canvas) -> (f32, f32) {
        let low = c.h - MOUTH_H / 2.0;
        (low, low - 48.0)
    }

    fn gen1_get_items(&self, page: &Page, c: Canvas, out: &mut Vec<Item>) {
        let mid = c.w / 2.0;
        let (low, high) = Self::gen1_hint_rows(c);
        out.push(Item::Face(
            text(install::GET, 30, GEN1_INK),
            mid,
            70.0,
            Anchor::Mid,
        ));
        out.push(Item::Face(
            text("The Pokemon Gen 1 Recompilation", 20, GEN1_DIM),
            mid,
            112.0,
            Anchor::Mid,
        ));
        out.push(Item::Face(
            text("by BOIS CLUB GAMES, tuned for the RG35XXSP", 20, GEN1_DIM),
            mid,
            138.0,
            Anchor::Mid,
        ));
        out.push(Item::Face(
            Gen1Face::Button {
                label: "Install".into(),
                w: 300,
                h: 84,
                on: self.gen1_online() && matches!(self.gen1_app.recipe, Some(Ok(_))),
            },
            mid,
            235.0,
            Anchor::Mid,
        ));
        let online = self.gen1_online();
        let (status, ink) = match (&self.gen1_app.failed, &self.gen1_app.recipe) {
            (Some(why), _) => (format!("Did not work: {why}"), GEN1_RED),
            (None, _) if !online => ("Wi-Fi needed".into(), GEN1_RED),
            (None, None) => ("Checking GitHub...".into(), GEN1_DIM),
            (None, Some(Err(CheckFail::Offline))) => ("Wi-Fi needed".into(), GEN1_RED),
            (None, Some(Err(CheckFail::Newer))) => ("Needs a newer slot_modded".into(), GEN1_RED),
            (None, Some(Err(CheckFail::Failed(_)))) => {
                ("Can't reach GitHub, A tries again".into(), GEN1_RED)
            }
            (None, Some(Ok(recipe))) => match install::install_size(recipe, page.qol) {
                Some(bytes) => (
                    format!("About {} MB from GitHub, Wi-Fi on", megabytes(bytes)),
                    GEN1_DIM,
                ),
                None => ("From GitHub, Wi-Fi on".into(), GEN1_DIM),
            },
        };
        out.push(Item::Face(
            text(short(&status), 18, ink),
            mid,
            300.0,
            Anchor::Mid,
        ));
        out.push(Item::Face(hint('B', "Back"), 24.0, low, Anchor::Left));
        self.gen1_qol_switch(page.qol, c, high, out);
        out.push(Item::Face(
            hint('X', "What are they?"),
            c.w - 24.0,
            low,
            Anchor::Right,
        ));
    }

    /// Y QoL Mods and its switch, at the right on `y`.
    fn gen1_qol_switch(&self, on: bool, c: Canvas, y: f32, out: &mut Vec<Item>) {
        out.push(Item::Face(
            Gen1Face::Switch(on),
            c.w - 24.0,
            y,
            Anchor::Right,
        ));
        out.push(Item::Face(
            hint('Y', "QoL Mods"),
            c.w - 80.0,
            y,
            Anchor::Right,
        ));
    }

    fn gen1_list_items(&self, page: &Page, c: Canvas, out: &mut Vec<Item>) {
        let mid = c.w / 2.0;
        let left = mid - 260.0;
        let (low, _) = Self::gen1_hint_rows(c);
        out.push(Item::Face(
            text("QoL Mods", 30, GEN1_INK),
            mid,
            50.0,
            Anchor::Mid,
        ));
        out.push(Item::Face(
            text("Optional mods by the gen1recomp community", 18, GEN1_DIM),
            mid,
            84.0,
            Anchor::Mid,
        ));
        match &self.gen1_app.recipe {
            Some(Ok(recipe)) => {
                let mut y = 124.0;
                for step in install::qol_mods(recipe) {
                    let name = install::short_name(&step.name);
                    out.push(Item::Face(text(name, 22, GEN1_INK), left, y, Anchor::Left));
                    if let Some(author) = install::author(&step.name) {
                        out.push(Item::Face(
                            text(format!("by {author}"), 16, GEN1_DIM),
                            8.0,
                            y + 1.0,
                            Anchor::After,
                        ));
                    }
                    if let Some(about) = &step.about {
                        out.push(Item::Face(
                            text(short(about), 16, GEN1_DIM),
                            left,
                            y + 24.0,
                            Anchor::Left,
                        ));
                    }
                    y += 56.0;
                }
            }
            None => out.push(Item::Face(
                text("Checking GitHub...", 18, GEN1_DIM),
                mid,
                200.0,
                Anchor::Mid,
            )),
            Some(Err(_)) => out.push(Item::Face(
                text("Wi-Fi needed to list them", 18, GEN1_RED),
                mid,
                200.0,
                Anchor::Mid,
            )),
        }
        let on = match self.gen1_installed() {
            true => self.gen1_on_card().qol,
            false => page.qol,
        };
        out.push(Item::Face(hint('B', "Close"), 24.0, low, Anchor::Left));
        self.gen1_qol_switch(on, c, low, out);
    }

    fn gen1_tools_items(&self, page: &Page, c: Canvas, out: &mut Vec<Item>) {
        let mid = c.w / 2.0;
        let (low, high) = Self::gen1_hint_rows(c);
        let had = self.gen1_on_card();
        out.push(Item::Face(
            text(install::TOOLS, 30, GEN1_INK),
            mid,
            56.0,
            Anchor::Mid,
        ));
        let on_card = match had.pack.is_empty() {
            true => "Installed by hand".to_string(),
            false => format!("On the card: {}", had.pack),
        };
        out.push(Item::Face(
            text(on_card, 18, GEN1_DIM),
            mid,
            90.0,
            Anchor::Mid,
        ));
        if let Some(why) = &self.gen1_app.failed {
            out.push(Item::Face(
                text(short(&format!("Did not work: {why}")), 16, GEN1_RED),
                mid,
                114.0,
                Anchor::Mid,
            ));
        }
        let online = self.gen1_online();
        let (left, right) = (mid - 208.0, mid + 208.0);
        let mut y = 150.0;
        for (i, row) in ROWS.iter().enumerate() {
            if i == page.row.min(ROWS.len() - 1) {
                out.push(Item::Frame([mid - 230.0, y - 26.0, 460.0, 52.0]));
            }
            let label = match row {
                Row::Update => "Update",
                Row::Games => "Import Games",
                Row::Qol => "QoL Mods",
            };
            out.push(Item::Face(text(label, 26, GEN1_INK), left, y, Anchor::Left));
            let value = match row {
                Row::Update => Some(match &self.gen1_app.recipe {
                    _ if !online => ("Wi-Fi needed".to_string(), GEN1_RED),
                    None => ("Checking...".into(), GEN1_DIM),
                    Some(Err(CheckFail::Offline)) => ("Wi-Fi needed".into(), GEN1_RED),
                    Some(Err(CheckFail::Newer)) => ("Needs a newer slot_modded".into(), GEN1_RED),
                    Some(Err(CheckFail::Failed(_))) => ("Can't check".into(), GEN1_RED),
                    Some(Ok(r)) if install::update_for(r, &had) => {
                        (format!("Update to {}", r.pack), GEN1_INK)
                    }
                    Some(Ok(_)) => ("Up to Date".into(), GEN1_DIM),
                }),
                Row::Games | Row::Qol => None,
            };
            match value {
                Some((value, ink)) => {
                    out.push(Item::Face(text(value, 16, ink), right, y, Anchor::Right))
                }
                None if *row == Row::Qol => out.push(Item::Face(
                    Gen1Face::Switch(had.qol),
                    right,
                    y,
                    Anchor::Right,
                )),
                None => {}
            }
            y += 66.0;
        }
        if let Some(Ok(recipe)) = &self.gen1_app.recipe {
            let y = y - 30.0;
            for (k, step) in install::qol_mods(recipe).iter().enumerate() {
                out.push(Item::Face(
                    text(
                        format!("- {}", install::short_name(&step.name)),
                        16,
                        GEN1_DIM,
                    ),
                    mid - 190.0 + (k % 2) as f32 * 210.0,
                    y + (k / 2) as f32 * 24.0,
                    Anchor::Left,
                ));
            }
        }
        out.push(Item::Face(hint('B', "Back"), 24.0, low, Anchor::Left));
        out.push(Item::Face(
            hint('A', "Choose"),
            c.w - 24.0,
            low,
            Anchor::Right,
        ));
        out.push(Item::Face(
            hint('X', "QoL details"),
            c.w - 24.0,
            high,
            Anchor::Right,
        ));
    }

    fn gen1_job_items(&self, job: Job, c: Canvas, out: &mut Vec<Item>) {
        const BAR_W: f32 = 420.0;
        let mid = c.w / 2.0;
        let title = match job {
            Job::Install { .. } => "Installing gen1recomp",
            Job::Update => "Updating gen1recomp",
            Job::Qol(true) => "Adding QoL Mods",
            Job::Qol(false) => "Removing QoL Mods",
        };
        out.push(Item::Face(
            text(title, 30, GEN1_INK),
            mid,
            165.0,
            Anchor::Mid,
        ));
        let seen = &self.gen1_app.seen;
        let (step, how_far) = match seen.stage {
            install::Stage::Starting => (String::new(), "Starting".to_string()),
            install::Stage::Downloading => (
                format!("{}/{} {}", seen.step, seen.steps, seen.name),
                format!("Downloading {:.0}%", seen.done * 100.0),
            ),
            install::Stage::Installing => (
                String::new(),
                format!("Installing {:.0}%", seen.done * 100.0),
            ),
        };
        if !step.is_empty() {
            out.push(Item::Face(
                text(short(&step), 18, GEN1_DIM),
                mid,
                200.0,
                Anchor::Mid,
            ));
        }
        let x = (mid - BAR_W / 2.0).floor();
        out.push(Item::Rect([x, 226.0, BAR_W, 14.0], [1.0, 1.0, 1.0, 0.2]));
        let done = seen.done.clamp(0.0, 1.0);
        if done > 0.0 {
            out.push(Item::Rect(
                [x, 226.0, BAR_W * done, 14.0],
                [1.0, 1.0, 1.0, 1.0],
            ));
        }
        out.push(Item::Face(
            text(how_far, 20, GEN1_INK),
            mid,
            266.0,
            Anchor::Mid,
        ));
    }

    /// The page over the menu ground, as `gen1_items` lays it out.
    pub(super) fn draw_gen1_page(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        slot_ui::draw_menu_ground(canvas, self.menu_ground(), out);
        let mut faces = self.gen1_app.text.iter();
        let mut end = 0.0;
        for item in self.gen1_items() {
            match item {
                Item::Face(face, x, y, anchor) => {
                    let Some(&(tex, w, h)) = faces.next() else {
                        continue;
                    };
                    // A hint's face ends in a margin: line up what is seen.
                    let seen = match face {
                        Gen1Face::Hint { .. } => w.saturating_sub(HINT_EDGE) as f32,
                        _ => w as f32,
                    };
                    let left = match anchor {
                        Anchor::Left => x,
                        Anchor::Mid => x - seen / 2.0,
                        Anchor::Right => x - seen,
                        Anchor::After => end + x,
                    };
                    end = left + seen;
                    out.push(Draw::Tex {
                        x: left.round(),
                        y: (y - h as f32 / 2.0).round(),
                        w: w as f32,
                        h: h as f32,
                        tex,
                        alpha: 1.0,
                    });
                }
                Item::Rect([x, y, w, h], colour) => out.push(Draw::Rect { x, y, w, h, colour }),
                Item::Frame([x, y, w, h]) => {
                    const T: f32 = 2.0;
                    let colour = [1.0, 1.0, 1.0, 0.9];
                    for (x, y, w, h) in [
                        (x, y, w, T),
                        (x, y + h - T, w, T),
                        (x, y, T, h),
                        (x + w - T, y, T, h),
                    ] {
                        out.push(Draw::Rect { x, y, w, h, colour });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_is_said_in_one_short_line() {
        let long = "x".repeat(200);
        assert_eq!(short(&long).chars().count(), LINE_MAX);
        assert_eq!(short("one\ntwo"), "one");
    }

    #[test]
    fn megabytes_are_rounded() {
        assert_eq!(megabytes(48_879_439), 47);
        assert_eq!(megabytes(512 * 1024), 1);
    }
}
