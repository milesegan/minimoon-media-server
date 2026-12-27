//! What stays when the window closes: the moon in the menu bar (macOS) or notification area,
//! and the small panel it opens.
use crate::{
    i18n::current,
    icons,
    ui::{
        button_with, code_card, detail, meter, now_playing, picture, sky, tile, Kind, Look, Moon,
        Pairing, Phase, State, CARD_ROUND, DISPLAY, LABEL, NAME, PAD,
    },
    Command, Playing, TITLE,
};
use rune::{
    col, el, row, text, App, AppHandle, Color, Cx, El, OverlayHandle, OverlayPlacement,
    OverlaySpec, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx,
};
use std::time::{Duration, Instant};

const WIDTH: f32 = 340.;
/// Room around the panel for its shadow.
const MARGIN: f32 = 24.;
/// The sky at the top, and the moon setting at its right.
const SKY: f32 = 104.;
const MOON: f32 = 128.;
const MOON_AT: (f32, f32) = (WIDTH - MOON + 14., 6.);
const GAP: f32 = 12.;
const BUTTONS: f32 = 28.;
/// One thing playing gets a card; more get a row each.
const CARD: f32 = 96.;
const ROW: f32 = 48.;
const CODE: f32 = 154.;
/// Rows beyond this only show in the window.
const ROWS: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mark {
    Full,
    Crescent,
    /// A full moon with a dot: a code is waiting.
    Code,
}

impl Mark {
    fn icon(self) -> TrayIcon {
        let path = match self {
            Self::Full => {
                r#"<path fill-rule="evenodd" d="M9 1.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 0 0 0-15zM6.9 4.3a2.3 2.3 0 1 1 0 4.6a2.3 2.3 0 0 1 0-4.6zM11.6 10.2a1.5 1.5 0 1 1 0 3a1.5 1.5 0 0 1 0-3z"/>"#
            }
            Self::Crescent => r#"<path d="M11.4 1.9a7.5 7.5 0 1 0 5 9.1a6 6 0 0 1-5-9.1z"/>"#,
            Self::Code => {
                r#"<path fill-rule="evenodd" d="M10.4 1.63A4.6 4.6 0 0 0 16.37 7.6A7.5 7.5 0 1 1 10.4 1.63zM6.4 5.2a2 2 0 1 1 0 4a2 2 0 0 1 0-4zM11.2 11a1.3 1.3 0 1 1 0 2.6a1.3 1.3 0 0 1 0-2.6z"/><circle cx="14.4" cy="3.6" r="2.7"/>"#
            }
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18" fill="black">{path}</svg>"#
        );
        let draw = |size| {
            rune::image::svg_rgba(svg.as_bytes(), size).expect("the tray icon is a valid SVG")
        };
        let (w, h, pixels) = draw(18);
        let (w2, h2, double) = draw(36);
        TrayIcon::rgba(w, h, pixels)
            .with_rgba(w2, h2, double)
            .point_size(18., 18.)
            .template(true)
    }
}

/// What the panel shows, copied from the window's state.
#[derive(Clone, Default)]
struct Summary {
    title: String,
    status: String,
    /// Its colour by night and by day.
    colors: [Color; 2],
    phase: Phase,
    sharing: bool,
    /// Whether sharing is paused; `None` while there's nothing to pause.
    paused: Option<bool>,
    waiting: bool,
    playing: Vec<Row>,
    code: Option<Pairing>,
}

#[derive(Clone)]
struct Row {
    device: String,
    playing: Playing,
}

impl Summary {
    fn new(s: &State) -> Self {
        let l = current();
        let v = s.server();
        let device = |p: &Playing| {
            v.and_then(|v| {
                v.devices
                    .iter()
                    .find(|d| p.client.as_deref() == Some(&d.client_id))
            })
            .map_or_else(
                || l.device_at(p.address.map(|a| a.to_string()).unwrap_or_default()),
                |d| d.client_name.clone(),
            )
        };
        Self {
            title: s.title().to_owned(),
            status: if s.failure().is_none() && s.paused() {
                l.paused().into()
            } else {
                // The words don't depend on light or dark.
                s.status(Look::new(false)).0
            },
            colors: [true, false].map(|dark| s.status(Look::new(dark)).1),
            phase: s.phase(),
            sharing: s.is_sharing(),
            paused: v
                .filter(|v| !v.folders.is_empty() && s.failure().is_none())
                .map(|v| v.paused),
            waiting: s.busy(),
            playing: v
                .map(|v| &v.playing[..])
                .unwrap_or_default()
                .iter()
                .map(|p| Row {
                    device: device(p),
                    playing: p.clone(),
                })
                .collect(),
            code: s.code().cloned(),
        }
    }

    fn mark(&self) -> Mark {
        if self.code.is_some() {
            Mark::Code
        } else if self.sharing {
            Mark::Full
        } else {
            Mark::Crescent
        }
    }

    fn color(&self, look: Look) -> Color {
        self.colors[usize::from(!look.dark)]
    }

    /// What's between the sky and the buttons.
    fn middle(&self) -> f32 {
        match (&self.code, self.playing.len()) {
            (Some(_), _) => CODE,
            (None, 0) => 0.,
            (None, 1) => CARD,
            (None, n) => n.min(ROWS) as f32 * ROW,
        }
    }

    fn height(&self) -> f32 {
        let middle = self.middle();
        let gap = if middle > 0. { GAP } else { 0. };
        SKY + PAD + middle + gap + BUTTONS + PAD
    }
}

pub struct Panel {
    summary: Summary,
    app: AppHandle<State>,
    handle: Option<OverlayHandle<Panel>>,
    focused: bool,
    moon: Moon,
}

impl Panel {
    fn close(&self) {
        if let Some(handle) = &self.handle {
            handle.hide();
        }
        self.app.update(|s, _| {
            if let Some(background) = &mut s.background {
                background.closed();
            }
        });
    }
}

/// The menu bar icon and its panel. The window's state owns them, and keeps them up to date.
pub struct Background {
    pub app: AppHandle<State>,
    tray: Tray,
    panel: Option<OverlayHandle<Panel>>,
    summary: Summary,
    shown: Option<(Mark, String, Option<bool>)>,
    open: bool,
    /// It opened by itself to show a code, and closes once the code is used or expires.
    for_code: bool,
    /// Pressing the icon takes the panel's focus, which closes it, before the press arrives.
    closed_at: Option<Instant>,
}

/// The words for checking from a menu, which leads to the window.
pub fn updates_item() -> String {
    format!("{}…", current().check_for_updates())
}

fn menu(paused: Option<bool>) -> Vec<TrayItem> {
    let l = current();
    let mut items = vec![TrayItem::action("open", l.open_window())];
    if let Some(paused) = paused {
        items.push(TrayItem::action(
            "pause",
            if paused {
                l.resume_sharing()
            } else {
                l.pause_sharing()
            },
        ));
    }
    items.push(TrayItem::Separator);
    items.push(TrayItem::action("updates", updates_item()));
    items.push(TrayItem::action("quit", l.quit()));
    items
}

impl Background {
    /// Adds the icon and the panel. Call on the main thread, before the app runs.
    pub fn new(app: &mut App<State>) -> Result<Self, rune::TrayError> {
        let handle = app.handle();
        // Linux says neither where its icon is nor when a panel under it should close.
        let panel = (cfg!(target_os = "macos") || cfg!(windows)).then(|| {
            let size = (WIDTH + 2. * MARGIN, 250. + 2. * MARGIN);
            let spec = OverlaySpec::new("minimoon-panel", size, view)
                .interactive(true)
                .options(rune::OverlayOptions {
                    keys: rune::KeyPolicy::OnDemand,
                    ..Default::default()
                })
                .on_focus(|panel: &mut Panel, focused, _| {
                    // Opening without the keyboard also reports that it has none.
                    if std::mem::replace(&mut panel.focused, focused) && !focused {
                        panel.close()
                    }
                });
            let overlay = app.overlay(
                spec,
                Panel {
                    summary: Summary::default(),
                    app: handle.clone(),
                    handle: None,
                    focused: false,
                    moon: Moon::new(MOON),
                },
            );
            let own = overlay.clone();
            overlay.update(move |panel, _| panel.handle = Some(own));
            overlay
        });
        let spec = TraySpec::new(crate::APP_ID, TITLE, Mark::Crescent.icon())
            .tooltip(TITLE)
            .menu(menu(None))
            .accept_file_drops(true);
        let app_handle = handle.clone();
        let tray = Tray::new(spec, move |event| match event {
            TrayEvent::Activate { token } => handle.update(move |s, _| s.press_tray(token)),
            TrayEvent::Menu(id) => match id.as_str() {
                "open" => handle.update(|s, _| {
                    s.open_window();
                }),
                "pause" => handle.update(|s, _| s.send(Command::Pause(!s.paused()))),
                "updates" => handle.update(|s, _| s.check_from_menu()),
                "quit" => handle.quit(),
                _ => {}
            },
            TrayEvent::FilesDropped(paths) => {
                let folders: Vec<_> = paths.into_iter().filter(|path| path.is_dir()).collect();
                if !folders.is_empty() {
                    handle.update(|s, _| {
                        if s.server().is_some() {
                            s.send(Command::Add(folders))
                        }
                    })
                }
            }
            // Whatever showed the icon is gone, and with it the only way back.
            TrayEvent::HostChanged(false) if cfg!(target_os = "linux") => handle.update(|s, _| {
                if s.window.is_none() {
                    s.open_window();
                }
            }),
            _ => {}
        })?;
        Ok(Self {
            app: app_handle,
            tray,
            panel,
            summary: Summary::default(),
            shown: None,
            open: false,
            for_code: false,
            closed_at: None,
        })
    }

    /// The window closed: the icon stands for the app from here, if something shows it.
    pub fn takes_over(&self) -> bool {
        let shown = self.tray.host_shown() == Some(true);
        if shown {
            self.app.set_dock_icon(false);
        }
        shown
    }

    /// The icon was pressed. False when there's no panel to show.
    pub fn press(&mut self) -> bool {
        if self.panel.is_none() {
            return false;
        }
        if self.open {
            self.hide();
        } else if self
            .closed_at
            .is_none_or(|at| at.elapsed() > Duration::from_millis(300))
        {
            self.show(true);
        }
        true
    }

    /// Opens the panel for a new device's code, leaving the keyboard where it is. False when it
    /// couldn't.
    pub fn show_code(&mut self) -> bool {
        if !self.open {
            self.show(false);
        }
        self.open
    }

    /// The window opened, and shows everything the panel does.
    pub fn window_shows(&mut self) {
        self.app.set_dock_icon(true);
        if self.open {
            self.hide();
        }
    }

    fn show(&mut self, take_keys: bool) {
        let Some(panel) = &self.panel else { return };
        if !self.place() {
            return;
        }
        panel.show();
        if take_keys {
            panel.request_keys();
        }
        self.open = true;
        self.for_code = !take_keys;
    }

    fn hide(&mut self) {
        if let Some(panel) = &self.panel {
            panel.hide();
        }
        self.closed();
    }

    fn closed(&mut self) {
        self.open = false;
        self.closed_at = Some(Instant::now());
        self.tray.set_highlighted(false);
    }

    /// Puts the panel by the icon, on the icon's display.
    fn place(&self) -> bool {
        let Some(panel) = &self.panel else {
            return false;
        };
        let Some([x, y, w, h]) = self.tray.rect() else {
            return false;
        };
        let centre = (x + w / 2, y + h / 2);
        let displays = rune::displays();
        let Some(display) = displays.iter().find(|d| {
            let (left, top) = d.position;
            (left..left + d.size.0 as i32).contains(&centre.0)
                && (top..top + d.size.1 as i32).contains(&centre.1)
        }) else {
            return false;
        };
        let icon = [x - display.position.0, y - display.position.1, w, h]
            .map(|n| n as f32 / display.scale as f32);
        let screen = (
            display.size.0 as f32 / display.scale as f32,
            display.size.1 as f32 / display.scale as f32,
        );
        let height = self.summary.height();
        let (left, top) = beside(icon, screen, height);
        panel.resize((WIDTH + 2. * MARGIN, height + 2. * MARGIN));
        if let Some(id) = display.id.clone() {
            panel.set_display(rune::DisplayTarget::Id(id));
        }
        panel.set_placement(Some(OverlayPlacement::Rect {
            x: left - MARGIN,
            y: top - MARGIN,
            width: WIDTH + 2. * MARGIN,
            height: height + 2. * MARGIN,
        }));
        self.tray.set_highlighted(true);
        true
    }

    pub fn sync(&mut self, s: &State) {
        let summary = Summary::new(s);
        let tip = format!("{}\n{}", summary.title, summary.status);
        let shown = (summary.mark(), tip.clone(), summary.paused);
        if self.shown.as_ref() != Some(&shown) {
            if self.shown.as_ref().map(|old| old.0) != Some(shown.0) {
                if let Err(e) = self.tray.set_icon(shown.0.icon()) {
                    tracing::warn!("can't change the tray icon: {e}");
                }
            }
            self.tray.set_tooltip(tip);
            self.tray.set_menu(menu(summary.paused));
            self.shown = Some(shown);
        }
        let resized = summary.height() != self.summary.height();
        self.summary = summary.clone();
        if let Some(panel) = &self.panel {
            panel.update(move |panel, _| panel.summary = summary);
        }
        if self.open && self.for_code && self.summary.code.is_none() {
            self.hide();
        } else if self.open && resized {
            self.place();
        }
    }
}

/// Where the panel's top-left corner goes: centred on the icon, on the side with room.
fn beside([x, y, w, h]: [f32; 4], screen: (f32, f32), height: f32) -> (f32, f32) {
    let left = (x + w / 2. - WIDTH / 2.).clamp(8., (screen.0 - WIDTH - 8.).max(8.));
    let top = if y + h / 2. < screen.1 / 2. {
        y + h + 6.
    } else {
        y - height - 8.
    };
    (left, top.clamp(8., (screen.1 - height - 8.).max(8.)))
}

fn view(p: &Panel, cx: &mut Cx<Panel>) -> El {
    let look = Look::new(cx.system_dark());
    let still = cx.is_reduced_motion();
    cx.focus_ring(2., 2., look.accent);
    panel(p, look, still)
}

fn panel(p: &Panel, look: Look, still: bool) -> El {
    let l = current();
    let s = &p.summary;
    let mut body = col()
        .w_full()
        .grow(1.)
        .px(PAD)
        .py(PAD)
        .gap(GAP)
        .fill(look.main);
    if let Some(code) = &s.code {
        body = body.child(
            code_card(code, &[], 1, "panel-dismiss", look, |p: &mut Panel, id| {
                let id = id.to_owned();
                p.app.update(move |s, _| s.dismiss_code(&id));
            })
            .h(CODE),
        );
    } else if let [only] = &s.playing[..] {
        let art = only.playing.art.as_ref();
        body = body.child(now_playing(&only.playing.title, &only.device, art, look, None).h(CARD));
    } else if !s.playing.is_empty() {
        let rows = s.playing.iter().take(ROWS);
        body = body.child(
            col()
                .w_full()
                .px(PAD)
                .children(rows.map(|row| playing(row, look, still))),
        );
    }

    let mut buttons = row().w_full().h(BUTTONS).gap(8.);
    if let Some(paused) = s.paused {
        let (glyph, label, kind) = if paused {
            (&icons::PLAY, l.resume(), Kind::Primary)
        } else {
            (&icons::PAUSE, l.pause(), Kind::Raised)
        };
        buttons = buttons.child(
            button_with(
                "panel-pause",
                Some(glyph),
                label,
                kind,
                look,
                move |p: &mut Panel, _: &mut Tx| {
                    p.app.update(move |s, _| s.send(Command::Pause(!paused)))
                },
            )
            .disabled(s.waiting),
        );
    }
    buttons = buttons
        .child(
            button_with(
                "panel-open",
                None,
                l.open_window(),
                Kind::Raised,
                look,
                |p: &mut Panel, _: &mut Tx| {
                    p.app.update(|s, _| {
                        s.open_window();
                    })
                },
            )
            .grow(1.),
        )
        .child(button_with(
            "panel-quit",
            None,
            l.quit(),
            Kind::Raised,
            look,
            |p: &mut Panel, _: &mut Tx| p.app.quit(),
        ));

    let card = col()
        .size(WIDTH, s.height())
        .clip_rounded(CARD_ROUND)
        .fill(look.main)
        .child(header(p, look))
        .child(body.child(buttons));
    el().px(MARGIN).py(MARGIN).child(
        look.floating(el())
            .key("panel")
            .size(WIDTH, s.height())
            .on_escape(|p: &mut Panel, _: &mut Tx| p.close())
            .child(card),
    )
}

/// The server's name under its own piece of sky.
fn header(p: &Panel, look: Look) -> El {
    let s = &p.summary;
    let (left, top) = MOON_AT;
    let centre = [(left + MOON / 2.) / WIDTH, (top + MOON / 2.) / SKY];
    row()
        .w_full()
        .h(SKY)
        .pl(2. * PAD)
        .center_y()
        .child(sky(s.phase, centre, 220., look))
        .child(p.moon.view(s.phase, MOON, look, true).absolute(left, top))
        .child(
            col()
                .w(200.)
                .gap(4.)
                .child(
                    text(s.title.clone())
                        .role("heading")
                        .font(DISPLAY)
                        .color(look.ink)
                        .max_lines(2),
                )
                .child(
                    text(s.status.clone())
                        .font(LABEL)
                        .color(s.color(look))
                        .max_lines(2),
                ),
        )
}

fn playing(item: &Row, look: Look, still: bool) -> El {
    let art = match &item.playing.art {
        Some(art) => picture(art, 32., look),
        None => tile(&icons::MUSIC, 32., look),
    };
    row().w_full().h(ROW).center_y().gap(12.).child(art).child(
        col()
            .grow(1.)
            .shrink()
            .min_w(0.)
            .child(
                text(item.playing.title.clone())
                    .font(NAME)
                    .color(look.ink)
                    .truncate(),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.)
                    .center_y()
                    .child(
                        detail(current().playing_on(&item.device), look.live)
                            .shrink()
                            .truncate(),
                    )
                    .child(meter(look.live, still)),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::FONTS;

    #[test]
    fn the_panel_opens_beside_its_icon_and_stays_on_screen() {
        let screen = (1440., 900.);
        // A menu bar at the top.
        let (x, y) = beside([700., 0., 24., 24.], screen, 248.);
        assert_eq!((x, y), (542., 30.));
        // The right-hand corner, and a taskbar at the bottom.
        assert_eq!(beside([1400., 0., 24., 24.], screen, 248.).0, 1092.);
        assert_eq!(beside([1400., 860., 24., 40.], screen, 248.).1, 604.);
    }

    #[test]
    fn the_panels_height_fits_what_it_shows() {
        use crate::i18n::{tests::LOCALE, Locale};
        for locale in [Locale::En, Locale::De, Locale::Es, Locale::Fr, Locale::Ja] {
            LOCALE.set(Some(locale));
            for name in ["sharing", "first", "pairing", "paused", "failed", "busy"] {
                let mut p = sample(name);
                if name == "busy" {
                    p.summary.playing = vec![p.summary.playing[0].clone(); 6];
                }
                let height = p.summary.height();
                let mut rt = rune::Runtime::new(
                    p,
                    view,
                    (WIDTH + 2. * MARGIN, height + 2. * MARGIN),
                    rune::Env {
                        system_dark: true,
                        scale: 1.,
                    },
                );
                rt.update(|_, tx| tx.set_font_families(FONTS.0, FONTS.1));
                for _ in 0..60 {
                    rt.frame(1. / 60.);
                }
                let [x, y, w, h] = rt.presented("panel-quit").unwrap().0;
                let place = [x + w, y + h];
                let corner = [MARGIN + WIDTH - PAD, MARGIN + height - PAD];
                assert_eq!(place, corner, "{name} in {locale:?}");
            }
        }
    }

    fn sample(name: &str) -> Panel {
        crate::ui::set_up_text();
        let scene = if name == "busy" { "sharing" } else { name };
        let state = || crate::ui::tests::scene(scene);
        let window = App::new(rune::AppSpec::without_init(
            TITLE,
            (9., 9.),
            crate::ui::view,
        ))
        .with_state(state());
        Panel {
            summary: Summary::new(&state()),
            app: window.handle(),
            handle: None,
            focused: false,
            moon: Moon::new(MOON),
        }
    }

    /// Draws the panel and the three icons into the temporary directory.
    #[test]
    #[ignore = "manual visual check"]
    fn panel_snapshot() {
        fn draw(p: &Panel, _: &mut Cx<Panel>) -> El {
            let look = Look::new(std::env::var_os("MINIMOON_SNAP_DARK").is_some());
            el().fill(Color::srgb(0x7f8aa8))
                .child(super::panel(p, look, true))
        }
        let name = std::env::var("MINIMOON_SNAP").unwrap_or_else(|_| "sharing".into());
        let panel = sample(&name);
        let height = panel.summary.height();
        let size = (WIDTH + 2. * MARGIN, height + 2. * MARGIN);
        let spec = rune::AppSpec {
            families: FONTS,
            ..rune::AppSpec::without_init(TITLE, size, draw)
        };
        App::new(spec)
            .with_state(panel)
            .args([
                "--snap".into(),
                std::env::temp_dir()
                    .join(format!("minimoon-panel-{name}.png"))
                    .display()
                    .to_string(),
                "--scale".into(),
                "2".into(),
            ])
            .try_run()
            .unwrap();
    }

    #[test]
    fn every_icon_draws() {
        for mark in [Mark::Full, Mark::Crescent, Mark::Code] {
            mark.icon();
        }
    }
}
