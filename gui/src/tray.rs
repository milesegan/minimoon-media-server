//! What stays when the window closes: the moon in the menu bar (macOS) or notification area,
//! and the small panel it opens.
use crate::{
    i18n::current,
    ui::{
        button_for, detail, display, figures, heading, meter, sky, split_code, Kind, Look, Moon,
        Pairing, Phase, State, DETAIL, NAME,
    },
    Command, Playing, TITLE,
};
use rune::{
    col, el, row, text, App, AppHandle, Color, Cx, El, OverlayHandle, OverlayPlacement,
    OverlaySpec, SurfaceFit, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx,
};
use std::time::{Duration, Instant};

const WIDTH: f32 = 320.;
/// Room around the panel for its shadow.
const MARGIN: f32 = 24.;
const BAR: f32 = 62.;
const MOON: f32 = 44.;
const ROW: f32 = 66.;
const FOOT: f32 = 54.;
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

    fn height(&self) -> f32 {
        let middle = if self.code.is_some() {
            132.
        } else {
            self.playing.len().clamp(1, ROWS) as f32 * ROW
        };
        BAR + middle + FOOT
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
    items.push(TrayItem::action("quit", l.quit()));
    items
}

impl Background {
    /// Adds the icon and the panel. Call on the main thread, before the app runs.
    pub fn new(app: &mut App<State>) -> Result<Self, rune::TrayError> {
        let handle = app.handle();
        // Linux says neither where its icon is nor when a panel under it should close.
        let panel = (cfg!(target_os = "macos") || cfg!(windows)).then(|| {
            let size = (WIDTH + 2. * MARGIN, 248. + 2. * MARGIN);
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
    let dark = cx.system_dark();
    let still = cx.is_reduced_motion();
    cx.focus_ring(2., 2., Color::srgb(0x6d9bff));
    panel(p, Look::new(dark), still)
}

fn panel(p: &Panel, look: Look, still: bool) -> El {
    let l = current();
    let s = &p.summary;
    let (title, status) = match &s.code {
        Some(code) => (
            l.wants_to_connect(&code.request.client_name),
            l.enter_code_in(&code.request.app),
        ),
        None => (s.title.clone(), s.status.clone()),
    };
    let mut bar = row()
        .child(sky(s.phase, [0.12, 0.5], look))
        .w_full()
        .h(BAR)
        .px(16.)
        .gap(12.)
        .center_y();
    if s.code.is_none() {
        bar = bar.child(p.moon.view(s.phase, MOON, look, true));
    }
    bar = bar.child(
        col()
            .grow(1.)
            .shrink()
            .min_w(0.)
            .child(heading(title, look).font(display(16., 20.)).truncate())
            .child(detail(status, look.ink.alpha(0.85)).truncate()),
    );
    if let Some(paused) = s.paused.filter(|_| s.code.is_none()) {
        bar = bar.child(
            button_for(
                "panel-pause",
                if paused { l.resume() } else { l.pause() },
                if paused { Kind::Primary } else { Kind::Raised },
                look,
                move |p: &mut Panel, _: &mut Tx| {
                    p.app.update(move |s, _| s.send(Command::Pause(!paused)))
                },
            )
            .disabled(s.waiting),
        );
    }
    let middle = match &s.code {
        Some(code) => code_rows(code, look),
        None if s.playing.is_empty() => {
            col().center().child(detail(l.nothing_playing(), look.ink2))
        }
        None => {
            let mut rows = col().px(16.);
            for row in s.playing.iter().take(ROWS) {
                rows = rows.child(playing(row, look, still));
            }
            rows
        }
    };
    let foot = row()
        .w_full()
        .h(FOOT)
        .px(16.)
        .gap(8.)
        .center_y()
        .fill(look.side)
        .child(
            button_for(
                "panel-open",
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
        .child(button_for(
            "panel-quit",
            l.quit(),
            Kind::Quiet,
            look,
            |p: &mut Panel, _: &mut Tx| p.app.quit(),
        ));
    let card = col()
        .size(WIDTH, s.height())
        .clip_rounded(12.)
        .fill(look.main)
        .child(bar)
        .child(middle.w_full().grow(1.).min_h(0.))
        .child(foot);
    el().px(MARGIN).py(MARGIN).child(
        look.floating(el())
            .key("panel")
            .size(WIDTH, s.height())
            .on_escape(|p: &mut Panel, _: &mut Tx| p.close())
            .child(card),
    )
}

fn code_rows(code: &Pairing, look: Look) -> El {
    let l = current();
    let id = code.request.pairing_id.clone();
    let (left, fraction) = code.left();
    let on = look.on_gold;
    let subtle = on.alpha(0.72);
    let bar_w = WIDTH - 32.;
    let dismiss = row()
        .key("panel-dismiss")
        .role("button")
        .label(l.dismiss_code())
        .focusable(true)
        .h(24.)
        .px(9.)
        .center()
        .radius(6.)
        .fill(on.alpha(0.11))
        .hover(on.alpha(0.19))
        .press(on.alpha(0.28))
        .on_press(move |p: &mut Panel, _: &mut Tx| {
            let id = id.clone();
            p.app.update(move |s, _| s.dismiss_code(&id));
        })
        .child(
            text(l.dismiss_code())
                .font(rune::TextStyle::new(11.5, 650.).lh(15.))
                .color(on),
        );
    col()
        .w_full()
        .px(16.)
        .py(10.)
        .gap(10.)
        .fill(look.gold)
        .child(el().grow(1.))
        .child(
            text(split_code(&code.request.code))
                .role("img")
                .label(l.code_label(&code.request.code))
                .font(figures(
                    rune::TextStyle::new(36., 800.).tracking(3.).lh(40.),
                ))
                .color(on),
        )
        .child(
            el().w_full()
                .h(3.)
                .clip_rounded(1.5)
                .fill(on.alpha(0.18))
                .a11y_hidden()
                .child(
                    el().absolute(0., 0.)
                        .size(bar_w * fraction, 3.)
                        .radius(1.5)
                        .fill(on),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(left)
                        .font(figures(rune::TextStyle::new(12., 650.).lh(16.)))
                        .color(subtle)
                        .grow(1.),
                )
                .child(dismiss),
        )
        .child(el().grow(1.))
}

fn playing(item: &Row, look: Look, still: bool) -> El {
    let l = current();
    let cover = look.small_tile(el().size(44., 44.).radius(7.));
    let cover = match &item.playing.art {
        Some(art) => cover.child(
            el().size(44., 44.)
                .clip_rounded(7.)
                .pixels_fit(art, SurfaceFit::Fill)
                .border(1., look.rim()),
        ),
        None => cover
            .gradient(look.tile[0], look.tile[1])
            .border(1., look.rim())
            .center()
            .child(rune::icon(&crate::icons::MUSIC, 26.).color(look.tile_ink)),
    };
    row()
        .w_full()
        .h(ROW)
        .center_y()
        .gap(13.)
        .child(cover)
        .child(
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
                        .gap(6.)
                        .center_y()
                        .child(
                            text(l.playing_on(&item.device))
                                .font(DETAIL)
                                .color(look.live)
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

    #[test]
    fn the_panel_opens_beside_its_icon_and_stays_on_screen() {
        let screen = (1440., 900.);
        // A menu bar at the top.
        let (x, y) = beside([700., 0., 24., 24.], screen, 248.);
        assert_eq!((x, y), (552., 30.));
        // The right-hand corner, and a taskbar at the bottom.
        assert_eq!(beside([1400., 0., 24., 24.], screen, 248.).0, 1112.);
        assert_eq!(beside([1400., 860., 24., 40.], screen, 248.).1, 604.);
    }

    /// Draws the panel and the three icons into the temporary directory.
    #[test]
    #[ignore = "manual visual check"]
    fn panel_snapshot() {
        fn draw(p: &Panel, _: &mut Cx<Panel>) -> El {
            let look = Look::new(std::env::var_os("MINIMOON_SNAP_DARK").is_some());
            el().fill(Color::srgb(0x7f8aa8)).child(panel(p, look, true))
        }
        let name = std::env::var("MINIMOON_SNAP").unwrap_or_else(|_| "sharing".into());
        let summary = Summary::new(&crate::ui::tests::scene(&name));
        let size = (WIDTH + 2. * MARGIN, summary.height() + 2. * MARGIN);
        let window = App::new(rune::AppSpec::without_init(
            TITLE,
            (9., 9.),
            crate::ui::view,
        ))
        .with_state(crate::ui::tests::scene(&name));
        App::new(rune::AppSpec::without_init(TITLE, size, draw))
            .with_state(Panel {
                summary,
                app: window.handle(),
                handle: None,
                focused: false,
                moon: Moon::new(MOON),
            })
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
