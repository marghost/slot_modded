//! slot_modded: PortMaster ports in the app, adapted from keeponjammin/slot-pico
//! (`app/fork.rs`, `app/ports_fetch.rs`) without its PICO-8 and floppies.
//!
//! Ports sit on a shelf of their own as GBA-shaped carts wearing their
//! PortMaster cover. The first port played gets the runtime ports need over
//! Wi-Fi, on a page of its own: B hides the page and the download goes on,
//! and A on a port opens it again.

use super::*;

/// What the app keeps for ports.
#[derive(Default)]
pub(super) struct PortsApp {
    /// Getting the runtime ports need, the first time one is played.
    fetch: Option<crate::ports::Fetch>,
    /// How far it is: the download, then the unpacking, each 0 to 1.
    progress: (f32, f32),
    /// Labels for ports that have none, cut as slot boots and once PortMaster quits.
    labels: Option<crate::ports::Labelling>,
    /// The port the download page is open for: it goes in once the runtime is.
    page: Option<String>,
    /// The page's lines, as the frontend drew them.
    text: Vec<(TexId, u32, u32)>,
}

/// The carts on the card slot puts on its shelves as it boots: the
/// PortMaster cart only beside two other carts, never in Kid Mode, and only
/// with the PortMaster Cart setting on.
pub(super) fn playable_on(root: &Path, carts: Vec<Cart>) -> Vec<Cart> {
    let state = read_slot_state(root);
    crate::ports::playable(carts, state.kid_mode != KidMode::Off, state.ports_shelf)
}

impl App {
    /// The carts on the card slot puts on its shelves, as `playable_on` as it boots.
    pub(super) fn ports_playable(&self, carts: Vec<Cart>) -> Vec<Cart> {
        crate::ports::playable(
            carts,
            self.state.kid_mode != KidMode::Off,
            self.state.ports_shelf,
        )
    }

    /// Scans the card again, for the PortMaster cart to come or go as the
    /// PortMaster Cart setting says.
    pub(super) fn restock_ports(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let carts = scan(&root).unwrap_or_default();
        self.adopt_rescan(carts);
    }

    /// Cuts labels for ports that came without one, on a thread of its own.
    pub(super) fn start_port_labels(&mut self) {
        if let Some(root) = &self.root {
            self.ports_app.labels = Some(crate::ports::Labelling::start(root));
        }
    }

    /// Keeps up with the runtime coming in and the ports' labels being cut.
    pub(super) fn poll_ports(&mut self) {
        self.poll_ports_fetch();
        self.poll_gen1();
        self.poll_port_labels();
        self.poll_boot_screen();
    }

    /// Whether the port at `at` on this shelf may go in now. Without the
    /// runtime, it starts coming in instead; the PortMaster cart stays shut in
    /// Kid Mode turned on since the shelf was last scanned.
    pub(super) fn port_may_insert(&mut self, at: usize) -> bool {
        let Some(cart) = self.shelf().carts.get(at) else {
            return false;
        };
        let (rom, stem) = (cart.rom.clone(), cart.stem.clone());
        if crate::ports::is_tool_cart(&rom) && self.kid_locked() {
            return false;
        }
        let ready = self
            .root
            .as_ref()
            .is_some_and(|r| crate::ports::ready_for(r, &rom));
        if self.ports_app.fetch.is_some() || !ready {
            self.get_ports_runtime(stem);
            return false;
        }
        true
    }

    /// A port was played without the runtime on the card: get it from the
    /// release, over Wi-Fi, with its page open meanwhile.
    fn get_ports_runtime(&mut self, stem: String) {
        let now = self.now();
        if self.ports_app.fetch.is_some() {
            self.ports_app.page = Some(stem);
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        if !self.wifi_up() {
            eprintln!("slot: ports: no runtime and no Wi-Fi to get it with");
            self.hud.toast(Toast::PortsNeedWifi, now);
            return;
        }
        eprintln!("slot: ports: getting the runtime");
        self.ports_app.fetch = Some(crate::ports::Fetch::start(root));
        self.ports_app.progress = (0.0, 0.0);
        self.ports_app.page = Some(stem);
    }

    /// Says how getting the runtime went once it has, and puts in the port
    /// it was got for if its page is still open.
    fn poll_ports_fetch(&mut self) {
        let now = self.now();
        let Some(fetch) = &mut self.ports_app.fetch else {
            return;
        };
        self.ports_app.progress = fetch.progress();
        let Some(done) = fetch.finished() else {
            if self.ports_app.page.is_none() && !self.hud.toast_visible(now) {
                self.hud.toast(Toast::PortsFetching, now);
            }
            return;
        };
        self.ports_app.fetch = None;
        let page = self.ports_app.page.take();
        // What came in may still not be enough for this slot: say so, rather
        // than get it again and again.
        let enough = self.root.as_ref().is_some_and(|r| {
            crate::ports::installed(r)
                && crate::ports::runtime_generation(r) >= crate::ports::RUNTIME_GENERATION
        });
        let done = match done {
            Ok(_) if !enough => Err("the runtime is older than this slot needs".into()),
            done => done,
        };
        match done {
            Ok(files) => {
                eprintln!("slot: ports: the runtime is in, {files} files");
                self.hud.toast(Toast::PortsReady, now);
                let selected = page.is_some() && self.selected_stem() == page.as_deref();
                if selected && self.on_shelf() {
                    self.insert(true);
                }
            }
            Err(e) => {
                eprintln!("slot: ports: could not get the runtime: {e}");
                self.hud.toast(Toast::PortsFetchFailed, now);
            }
        }
    }

    /// Puts the labels cut for ports on their carts once they are.
    fn poll_port_labels(&mut self) {
        let Some(written) = self.ports_app.labels.as_mut().and_then(|l| l.finished()) else {
            return;
        };
        self.ports_app.labels = None;
        for (stem, label) in written {
            for (_, shelf) in self.shelves.iter_mut() {
                for i in 0..shelf.carts.len() {
                    if shelf.carts[i].platform == Platform::Ports && shelf.carts[i].stem == stem {
                        shelf.carts[i].label = Some(label.clone());
                        self.orphaned.extend(shelf.take_face(i));
                    }
                }
            }
        }
    }

    /// Whether the runtime is coming in.
    pub(super) fn ports_fetching(&self) -> bool {
        self.ports_app.fetch.is_some()
    }

    /// Whether the page getting the runtime is open.
    pub(super) fn ports_page_open(&self) -> bool {
        self.ports_app.page.is_some()
    }

    /// The page's lines for the frontend to draw: its title, then how far.
    pub fn ports_page_lines(&self) -> Vec<String> {
        if self.ports_app.page.is_none() {
            return Vec::new();
        }
        let (got, unpacked) = self.ports_app.progress;
        let how_far = match unpacked > 0.0 {
            false => format!("Downloading {:.0}%", got * 100.0),
            true => format!("Installing {:.0}%", unpacked * 100.0),
        };
        vec!["Getting Ports Ready".into(), how_far, "B Hide".into()]
    }

    pub fn set_ports_text(&mut self, text: Vec<(TexId, u32, u32)>) {
        self.ports_app.text = text;
    }

    /// B hides the page; the runtime keeps coming in.
    pub(super) fn ports_page_input(&mut self, action: Action) {
        if action == Action::GbaDown(Btn::B) {
            self.ports_app.page = None;
            self.hud.toast(Toast::PortsFetching, self.now());
        }
    }

    /// The page, drawn as Fetch Art's progress: the title, a bar, how far.
    pub(super) fn draw_ports_page(&self, out: &mut Vec<Draw>) {
        const BAR_W: f32 = 420.0;
        const BAR_H: f32 = 14.0;
        const LINE_H: f32 = 40.0;
        const GAP: f32 = 18.0;
        let canvas = self.canvas();
        slot_ui::draw_menu_ground(canvas, self.menu_ground(), out);
        let mid = canvas.w / 2.0;
        let room = canvas.h - MOUTH_H;
        let top = ((room - (2.0 * LINE_H + BAR_H + 2.0 * GAP)) / 2.0).floor();
        let (x, y) = ((mid - BAR_W / 2.0).floor(), top + LINE_H + GAP);
        let line = |i: usize, y: f32, out: &mut Vec<Draw>| {
            if let Some(&(tex, w, h)) = self.ports_app.text.get(i) {
                out.push(Draw::Tex {
                    x: (mid - w as f32 / 2.0).floor(),
                    y,
                    w: w as f32,
                    h: h as f32,
                    tex,
                    alpha: 1.0,
                });
            }
        };
        line(0, top, out);
        out.push(Draw::Rect {
            x,
            y,
            w: BAR_W,
            h: BAR_H,
            colour: [1.0, 1.0, 1.0, 0.2],
        });
        // The download is the first half of the bar, the unpacking the second.
        let (got, unpacked) = self.ports_app.progress;
        let filled = (0.5 * got + 0.5 * unpacked).clamp(0.0, 1.0);
        if filled > 0.0 {
            out.push(Draw::Rect {
                x,
                y,
                w: BAR_W * filled,
                h: BAR_H,
                colour: [1.0, 1.0, 1.0, 1.0],
            });
        }
        line(1, y + BAR_H + GAP, out);
        line(2, slot_ui::slot_name_y(canvas), out);
    }
}
