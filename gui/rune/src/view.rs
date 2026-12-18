//! The native single-column server window. Colors and spacing follow the existing desktop UI.
use crate::backend::{now_ms, Command};
use crate::messages as m;
use crate::state::{Confirmation, State};
use minimoon_media_server_gui_types::{
    i18n::{self, Locale},
    DeviceView, FolderActivity, FolderIssue, FolderView, ServerView, StatusPhase,
    UnavailableReason,
};
use rune::{
    col, el, icon, row, text, text_input, Color, Cursor, Cx, El, Icon, ScrollSpec, TextStyle, Tx,
};
use uuid::Uuid;

#[cfg(any(feature = "tooling", test))]
mod fixtures;
mod folders;
mod header;
mod settings;
#[cfg(test)]
mod tests;

#[cfg(feature = "tooling")]
pub use fixtures::SCENES;
use folders::folders;
use header::{banner, header, pairing_card};
use settings::{devices, settings};

const MOON: Icon = Icon {
    name: "minimoon",
    view: 24.0,
    body: r#"<path fill="currentColor" d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5z"/>"#,
};
const FOLDER: Icon = Icon {
    name: "folder",
    view: 24.0,
    body: r#"<path stroke="currentColor" stroke-width="2" stroke-linejoin="round" d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
};
const DRIVE: Icon = Icon {
    name: "drive",
    view: 24.0,
    body: r#"<path stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M22 12H2M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11zM6 16h.01M10 16h.01"/>"#,
};
const COPY: Icon = Icon {
    name: "copy",
    view: 24.0,
    body: r#"<rect x="9" y="9" width="11" height="11" rx="2" stroke="currentColor" stroke-width="2"/><path stroke="currentColor" stroke-width="2" d="M5 15V6a2 2 0 0 1 2-2h9"/>"#,
};
const PLUS: Icon = Icon {
    name: "plus",
    view: 24.0,
    body: r#"<path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M12 5v14M5 12h14"/>"#,
};
const MORE: Icon = Icon {
    name: "more",
    view: 16.0,
    body: r#"<circle fill="currentColor" cx="3" cy="8" r="1.4"/><circle fill="currentColor" cx="8" cy="8" r="1.4"/><circle fill="currentColor" cx="13" cy="8" r="1.4"/>"#,
};
const CLOSE: Icon = Icon {
    name: "close",
    view: 24.0,
    body: r#"<path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M6 6l12 12M18 6L6 18"/>"#,
};
const COMPUTER: Icon = Icon {
    name: "computer",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="16" height="11" rx="1.5" stroke="currentColor" stroke-width="2"/><path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M2 19h20"/>"#,
};
const TV: Icon = Icon {
    name: "tv",
    view: 24.0,
    body: r#"<rect x="3" y="5" width="18" height="12" rx="2" stroke="currentColor" stroke-width="2"/><path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M8 21h8"/>"#,
};
const PHONE: Icon = Icon {
    name: "phone",
    view: 24.0,
    body: r#"<rect x="7" y="3" width="10" height="18" rx="2.5" stroke="currentColor" stroke-width="2"/><path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M11 18h2"/>"#,
};
const TABLET: Icon = Icon {
    name: "tablet",
    view: 24.0,
    body: r#"<rect x="5" y="3" width="14" height="18" rx="2.5" stroke="currentColor" stroke-width="2"/><path stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M11 18h2"/>"#,
};

#[derive(Clone, Copy)]
struct Theme {
    bg: Color,
    card: Color,
    text: Color,
    muted: Color,
    border: Color,
    divider: Color,
    field: Color,
    accent: Color,
    fill: Color,
    tint: Color,
    amber: Color,
    amber_bg: Color,
    amber_border: Color,
    error: Color,
    error_bg: Color,
    error_border: Color,
    band: Color,
    band_muted: Color,
    code: Color,
    track: Color,
    hover: Color,
}
fn c(hex: u32) -> Color {
    Color::srgb(hex)
}
impl Theme {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: c(0x17171c),
                card: c(0x222228),
                text: c(0xf2f2f7),
                muted: c(0xa3a3ad),
                border: c(0x34343c),
                divider: c(0x2e2e36),
                field: c(0x1b1b20),
                accent: c(0xb5baff),
                fill: c(0x6c73e0),
                tint: c(0x2f3160),
                amber: c(0xf0b13c),
                amber_bg: c(0x2e2617),
                amber_border: c(0x54431f),
                error: c(0xff9b92),
                error_bg: c(0x3a1f21),
                error_border: c(0x5e2b2c),
                band: c(0x272b6e),
                band_muted: c(0xc3c6ea),
                code: c(0xe4e6ff),
                track: c(0x34343c),
                hover: c(0x36363e),
            }
        } else {
            Self {
                bg: c(0xf4f4f7),
                card: c(0xffffff),
                text: c(0x1c1c22),
                muted: c(0x62626b),
                border: c(0xe4e4ea),
                divider: c(0xececf1),
                field: c(0xffffff),
                accent: c(0x3a3f9e),
                fill: c(0x3a3f9e),
                tint: c(0xecedf8),
                amber: c(0x8a5a00),
                amber_bg: c(0xfdf4e3),
                amber_border: c(0xf0dcb0),
                error: c(0xa1211a),
                error_bg: c(0xfdebe9),
                error_border: c(0xf5c9c4),
                band: c(0x1f2259),
                band_muted: c(0xb9bce0),
                code: c(0x1f2259),
                track: c(0xe6e6ec),
                hover: c(0xebebf0),
            }
        }
    }
}
fn label(value: impl Into<String>, size: f32, weight: f32, color: Color) -> El {
    text(value.into())
        .font(TextStyle::new(size, weight))
        .color(color)
}
fn body(value: impl Into<String>, t: Theme) -> El {
    label(value, 13.0, 400.0, t.text)
}
fn hint(value: impl Into<String>, t: Theme) -> El {
    label(value, 12.0, 400.0, t.muted)
}
fn title(value: impl Into<String>, t: Theme) -> El {
    label(value, 15.0, 650.0, t.text)
}
fn divider(t: Theme) -> El {
    el().w_full().h(1.0).fill(t.divider)
}
fn card(t: Theme) -> El {
    col()
        .w_full()
        .radius(12.0)
        .fill(t.card)
        .border(1.0, t.border)
}
fn spacer() -> El {
    el().grow(1.0).min_w(0.0)
}

fn button(
    key: impl Into<String>,
    value: impl Into<String>,
    enabled: bool,
    primary: bool,
    t: Theme,
) -> El {
    let value = value.into();
    el().key(key.into())
        .role("button")
        .label(value.clone())
        .focusable(enabled)
        .disabled(!enabled)
        .opacity(if enabled { 1.0 } else { 0.48 })
        .cursor(if enabled {
            Cursor::Pointer
        } else {
            Cursor::Default
        })
        .h(31.0)
        .px(12.0)
        .radius(7.0)
        .center()
        .fill(if primary { t.fill } else { t.card })
        .border(1.0, if primary { t.fill } else { t.border })
        .hover(if primary { t.accent } else { t.hover })
        .focus_ring(2.0, 1.0, t.accent)
        .child(label(
            value,
            13.0,
            550.0,
            if primary { Color::WHITE } else { t.text },
        ))
}
fn link(key: impl Into<String>, value: impl Into<String>, enabled: bool, t: Theme) -> El {
    let value = value.into();
    row()
        .key(key.into())
        .role("button")
        .label(value.clone())
        .focusable(enabled)
        .disabled(!enabled)
        .opacity(if enabled { 1.0 } else { 0.5 })
        .cursor(if enabled {
            Cursor::Pointer
        } else {
            Cursor::Default
        })
        .items_center()
        .gap(5.0)
        .px(6.0)
        .py(4.0)
        .radius(5.0)
        .hover(t.hover)
        .focus_ring(2.0, 1.0, t.accent)
        .child(label(value, 12.0, 550.0, t.accent))
}
fn icon_button(
    key: impl Into<String>,
    name: &str,
    glyph: &'static Icon,
    enabled: bool,
    t: Theme,
) -> El {
    el().key(key.into())
        .role("button")
        .label(name)
        .help(name)
        .focusable(enabled)
        .disabled(!enabled)
        .opacity(if enabled { 1.0 } else { 0.5 })
        .size(30.0, 30.0)
        .center()
        .radius(6.0)
        .hover(t.hover)
        .cursor(Cursor::Pointer)
        .focus_ring(2.0, 1.0, t.accent)
        .child(icon(glyph, 17.0).color(t.muted))
}
fn chip(glyph: &'static Icon, large: bool, neutral: bool, t: Theme) -> El {
    let size = if large { 44.0 } else { 32.0 };
    el().size(size, size)
        .center()
        .radius(if large { 11.0 } else { 8.0 })
        .fill(if neutral { t.track } else { t.tint })
        .child(
            icon(glyph, if large { 22.0 } else { 17.0 }).color(if neutral {
                t.muted
            } else {
                t.accent
            }),
        )
}
fn section(name: &str, content: El, action: Option<El>, t: Theme) -> El {
    let mut header = row()
        .w_full()
        .h(25.0)
        .px(4.0)
        .items_center()
        .child(title(name, t).role("heading").level(2))
        .child(spacer());
    if let Some(action) = action {
        header = header.child(action);
    }
    col().w_full().gap(6.0).child(header).child(content)
}
fn progress(fraction: f32, t: Theme) -> El {
    let fraction = fraction.clamp(0.0, 1.0);
    row()
        .w_full()
        .h(4.0)
        .radius(2.0)
        .fill(t.track)
        .clip_rounded(2.0)
        .child(el().grow(fraction).h_full().fill(t.fill).radius(2.0))
        .child(el().grow(1.0 - fraction))
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = Theme::new(cx.system_dark());
    let chrome = cx.chrome_insets();
    // Rune's default macOS titlebar overlays the content without reporting a band height.
    // Reserve its traffic-light area even when the page scrolls.
    let traffic_lights_height: f32 = if cx.titlebar_inset() > 0.0 { 28.0 } else { 0.0 };
    let top_inset = chrome.height.max(chrome.top).max(traffic_lights_height);
    let mut page = col()
        .key("page")
        .w_full()
        .px(24.0)
        .py(18.0)
        .gap(17.0)
        .child(header(s, t));
    if let Some(error) = &s.status.error {
        page = page.child(banner(m::banners_start_failed(), error, true, t));
    }
    if s.server().is_some_and(|server| server.paused) {
        page = page.child(banner(
            m::banners_paused_title(),
            m::banners_paused_detail(),
            false,
            t,
        ));
    }
    if s.update.checking && s.update.manual {
        page = page.child(
            card(t)
                .padding(14.0)
                .child(body(m::updates_checking(), t).role("status")),
        );
    }
    if let Some(version) = &s.update.available {
        page = page.child(card(t).padding(14.0).child(row().items_center().gap(8.0)
            .child(title(m::update_available(version), t).grow(1.0))
            .child(button("open-release", m::view_release(), true, true, t).on_press(|s: &mut State, tx: &mut Tx| {
                match tx.open_url("https://github.com/milesegan/minimoon-media-server/releases/latest") {
                    Ok(()) => s.update.available = None,
                    Err(error) => s.toast(error.to_string(), true),
                }
            }))
            .child(button("dismiss-release", i18n::current().later(), true, false, t).on_press(|s: &mut State| s.update.available = None))));
    }
    for pairing in &s.pairings {
        page = page.child(pairing_card(pairing, s.now, t));
    }
    if let Some(server) = s.server() {
        page = page
            .child(folders(s, server, t))
            .child(devices(s, server, t))
            .child(settings(s, server, t));
    }
    page =
        page.child(footer(s, t))
            .on_layout_tx(move |s: &mut State, [_, _, width, height], tx| {
                // The native host clamps the requested size and position to the monitor's work area.
                // Headless scenes retain the selected capture size.
                let height = height + top_inset;
                let size = (width.ceil() as u32, height.ceil() as u32);
                if s.native_window && !tx.window_maximized() && s.fitted_size != Some(size) {
                    s.fitted_size = Some(size);
                    tx.resize_window_instant((width, height.ceil()));
                    tx.live_only();
                }
            });
    let mut root = col()
        .key("window")
        .w_full()
        .h_full()
        .fill(t.bg)
        .pt(top_inset)
        .child(
            col()
                .key("viewport")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(page),
        );
    if let Some(toast) = &s.toast {
        root = root.child(
            el().key("toast")
                .pin(Some(24.0), None, Some(24.0), Some(18.0))
                .center()
                .child(
                    el().max_w_full()
                        .px(14.0)
                        .py(9.0)
                        .radius(9.0)
                        .fill(if toast.error {
                            c(0xb3261e)
                        } else {
                            c(0x1c1c22)
                        })
                        .child(
                            label(&toast.message, 13.0, 500.0, Color::WHITE)
                                .wrap()
                                .role("status"),
                        ),
                ),
        );
    }
    if let Some(confirmation) = &s.confirmation {
        root = root.child(confirm(confirmation, t));
    }
    root
}

fn footer(s: &State, t: Theme) -> El {
    let mut footer = row().key("footer").w_full().items_center().gap(3.0);
    if s.server().is_some() {
        footer = footer
            .child(
                link("rescan-all", m::footer_rescan_all(), s.ready(), t)
                    .help(m::footer_rescan_all_title())
                    .on_press(|s: &mut State| s.send(Command::Rescan(None))),
            )
            .child(hint("·", t))
            .child(
                link("reindex", m::footer_reindex_everything(), s.ready(), t)
                    .help(m::footer_reindex_everything_title())
                    .on_press(|s: &mut State| s.send(Command::Reindex)),
            );
    }
    footer = footer.child(spacer());
    if !s.status.data_dir.is_empty() {
        footer = footer.child(
            link(
                "data-folder",
                m::footer_show_data_folder(),
                s.pending == 0,
                t,
            )
            .help(m::footer_show_data_folder_title(&s.status.data_dir))
            .on_press(|s: &mut State| s.send(Command::OpenDataFolder)),
        );
    }
    footer.child(hint("·", t)).child(
        link(
            "updates",
            m::footer_check_for_updates(),
            !s.update.manual,
            t,
        )
        .on_press(|s: &mut State| s.check_updates(true)),
    )
}
fn confirm(confirmation: &Confirmation, t: Theme) -> El {
    let locale = i18n::current();
    let (heading, description, action) = match confirmation {
        Confirmation::RemoveFolder(_, name) => (
            locale.stop_sharing_title(),
            locale.stop_sharing_message(name),
            locale.stop_sharing_ok(),
        ),
        Confirmation::Revoke(_, name) => (
            locale.revoke_device_title(),
            locale.revoke_device_message(name),
            locale.revoke_ok(),
        ),
    };
    el().key("confirmation-backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .fill(Color::srgba(0x00000077))
        .child(
            col()
                .key("confirmation")
                .role("dialog")
                .label(heading)
                .w(440.0)
                .padding(20.0)
                .gap(13.0)
                .radius(12.0)
                .fill(t.card)
                .border(1.0, t.border)
                .modal_tx(true, |s: &mut State, _| s.confirmation = None)
                .on_escape(|s: &mut State, _| s.confirmation = None)
                .child(title(heading, t))
                .child(body(description, t).wrap())
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .justify_end()
                        .child(
                            button("cancel-confirmation", locale.cancel(), true, false, t)
                                .on_press(|s: &mut State| s.confirmation = None),
                        )
                        .child(
                            button("confirm-action", action, true, true, t)
                                .on_press(|s: &mut State| s.confirm()),
                        ),
                ),
        )
}

fn number(n: usize) -> String {
    let sep = match i18n::current() {
        Locale::De | Locale::Es => '.',
        Locale::Fr => '\u{202f}',
        _ => ',',
    };
    let number = n.to_string();
    let mut result = String::new();
    for (index, ch) in number.chars().enumerate() {
        if index > 0 && (number.len() - index).is_multiple_of(3) {
            result.push(sep);
        }
        result.push(ch);
    }
    result
}
