use super::*;

pub(super) fn header(s: &State, t: Theme) -> El {
    let server = s.server();
    let (state, dot) = match (&s.status.phase, server) {
        (StatusPhase::Failed, _) => (m::state_failed(), c(0xff8a80)),
        (_, Some(v)) if v.paused => (m::state_paused(), c(0xf0b13c)),
        (_, Some(_)) => (m::state_sharing(), c(0x5fd083)),
        _ => (m::state_starting(), t.band_muted),
    };
    let mut top = row()
        .w_full()
        .items_center()
        .gap(14.0)
        .child(icon(&MOON, 38.0).color(c(0xf1e3a3)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    label(
                        server.map(|v| v.name.as_str()).unwrap_or(m::app_name()),
                        19.0,
                        650.0,
                        Color::WHITE,
                    )
                    .truncate()
                    .role("heading")
                    .level(1),
                )
                .child(
                    row()
                        .items_center()
                        .gap(7.0)
                        .child(el().size(8.0, 8.0).radius(4.0).fill(dot))
                        .child(label(state, 13.0, 400.0, t.band_muted)),
                ),
        );
    let mut band = col()
        .key("header-band")
        .w_full()
        .radius(14.0)
        .fill(t.band)
        .padding(18.0)
        .gap(13.0);
    if let Some(server) = server {
        let paused = server.paused;
        let value = if paused {
            m::resume_sharing()
        } else {
            m::pause_sharing()
        };
        top = top.child(
            el().key("pause")
                .role("button")
                .label(value)
                .focusable(s.ready())
                .disabled(!s.ready())
                .opacity(if s.ready() { 1.0 } else { 0.5 })
                .cursor(Cursor::Pointer)
                .h(34.0)
                .px(14.0)
                .radius(8.0)
                .center()
                .fill(if paused { c(0xf1e3a3) } else { c(0x3d4077) })
                .hover(if paused { c(0xf8ecc3) } else { c(0x51558d) })
                .border(1.0, if paused { c(0xf1e3a3) } else { c(0x626694) })
                .focus_ring(2.0, 1.0, t.band_muted)
                .child(label(
                    value,
                    13.0,
                    550.0,
                    if paused { c(0x1f2259) } else { Color::WHITE },
                ))
                .on_press(move |s: &mut State| s.send(Command::Pause(!paused))),
        );
        let mut address = label(
            if paused {
                m::figures_off_while_paused()
            } else {
                m::figures_not_available()
            },
            13.0,
            500.0,
            t.band_muted,
        );
        if let Some(url) = &server.address {
            let copy = url.clone();
            address = row()
                .key("address")
                .role("button")
                .label(m::figures_copy_address_title())
                .help(m::figures_copy_address_title())
                .focusable(true)
                .cursor(Cursor::Pointer)
                .items_center()
                .gap(5.0)
                .radius(4.0)
                .hover(c(0x36396e))
                .child(
                    label(
                        url.trim_start_matches("http://")
                            .trim_start_matches("https://"),
                        13.0,
                        550.0,
                        Color::WHITE,
                    )
                    .truncate(),
                )
                .child(icon(&COPY, 13.0).color(t.band_muted))
                .on_press(move |_: &mut State, tx: &mut Tx| {
                    let url = copy.clone();
                    tx.copy_then(url.clone(), move |s: &mut State, result, _| match result {
                        Ok(()) => s.toast(m::figures_copied(&url), false),
                        Err(error) => s.toast(m::figures_copy_failed(&error.to_string()), true),
                    });
                });
        }
        let downloads = if paused { 0 } else { server.downloads };
        let files: usize = server
            .folders
            .iter()
            .filter(|f| f.shared)
            .map(|f| f.files)
            .sum();
        let shared = server.folders.iter().any(|f| f.shared);
        let playing = if downloads == 0 {
            m::figures_nothing().to_string()
        } else {
            m::figures_streams(downloads, &number(downloads))
        };
        let library = if !shared {
            m::figures_nothing_shared().to_string()
        } else {
            m::figures_files(files, &number(files))
        };
        let figures = row()
            .w_full()
            .gap(16.0)
            .child(figure(m::figures_address(), address, 1.3, t))
            .child(figure(
                m::figures_playing_now(),
                label(
                    playing,
                    13.0,
                    550.0,
                    if downloads == 0 {
                        t.band_muted
                    } else {
                        Color::WHITE
                    },
                ),
                1.0,
                t,
            ))
            .child(figure(
                m::figures_library(),
                label(
                    library,
                    13.0,
                    550.0,
                    if shared { Color::WHITE } else { t.band_muted },
                ),
                1.0,
                t,
            ));
        band = band
            .child(top)
            .child(el().w_full().h(1.0).fill(c(0x464a80)))
            .child(figures);
    } else {
        band = band.child(top);
    }
    band
}
fn figure(name: &str, value: El, grow: f32, t: Theme) -> El {
    col()
        .grow(grow)
        .min_w(0.0)
        .gap(3.0)
        .child(label(name, 12.0, 400.0, t.band_muted))
        .child(value)
}
pub(super) fn banner(heading: &str, detail: &str, error: bool, t: Theme) -> El {
    col()
        .w_full()
        .radius(12.0)
        .padding(14.0)
        .gap(3.0)
        .fill(if error { t.error_bg } else { t.amber_bg })
        .border(
            1.0,
            if error {
                t.error_border
            } else {
                t.amber_border
            },
        )
        .child(label(heading, 14.0, 650.0, if error { t.error } else { t.amber }).role("alert"))
        .child(body(detail, t).wrap().selectable(true))
}

pub(super) fn pairing_card(pairing: &crate::state::Pairing, now: u64, t: Theme) -> El {
    let request = &pairing.request;
    let id = request.pairing_id.clone();
    let remaining = pairing.remaining(now);
    let time = format!("{}:{:02}", remaining / 60, remaining % 60);
    let who = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(title(m::pairing_wants_to_connect(&request.client_name), t).wrap())
        .child(hint(m::pairing_instruction(&request.app, &request.platform), t).wrap())
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(el().w(100.0).child(progress(
                    remaining as f32 / request.expires_in_secs.max(1) as f32,
                    t,
                )))
                .child(hint(m::pairing_time_left(&time), t)),
        );
    let grouped = format!(
        "{} {}",
        request.code.chars().take(3).collect::<String>(),
        request.code.chars().skip(3).collect::<String>()
    );
    let code = request.code.clone();
    let mut digits = row()
        .key(format!("pairing-code-{id}"))
        .role("button")
        .label(m::pairing_code_aria_label(&grouped))
        .help(m::pairing_code_title())
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(5.0)
        .on_press(move |_: &mut State, tx: &mut Tx| tx.copy(code.clone()));
    for (index, digit) in request.code.chars().enumerate() {
        if index == 3 {
            digits = digits.child(el().w(5.0));
        }
        digits = digits.child(
            el().size(32.0, 42.0)
                .radius(7.0)
                .fill(t.tint)
                .center()
                .child(label(digit.to_string(), 24.0, 650.0, t.code)),
        );
    }
    row()
        .key(format!("pairing-{id}"))
        .w_full()
        .items_center()
        .padding(13.0)
        .gap(12.0)
        .radius(14.0)
        .fill(t.card)
        .border(1.5, t.fill)
        .child(who)
        .child(digits)
        .child(
            icon_button(
                format!("dismiss-{id}"),
                m::pairing_dismiss(),
                &CLOSE,
                true,
                t,
            )
            .on_press(move |s: &mut State| s.pairings.retain(|p| p.request.pairing_id != id)),
        )
}
