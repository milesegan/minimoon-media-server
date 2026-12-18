use super::*;

fn switch_row(
    key: &str,
    heading: &str,
    detail: &str,
    on: bool,
    active: bool,
    t: Theme,
    action: impl Fn(&mut State) + 'static,
) -> El {
    let toggle = el()
        .key(key)
        .role("switch")
        .label(heading)
        .checked(on)
        .focusable(active)
        .disabled(!active)
        .opacity(if active { 1.0 } else { 0.45 })
        .cursor(Cursor::Pointer)
        .size(36.0, 22.0)
        .radius(11.0)
        .fill(if on { t.fill } else { t.track })
        .focus_ring(2.0, 1.0, t.accent)
        .child(
            el().key(format!("{key}-knob"))
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(Color::WHITE)
                .absolute(if on { 16.0 } else { 2.0 }, 2.0),
        )
        .on_press(action);
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(14.0)
        .py(11.0)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(label(heading, 13.0, 550.0, t.text))
                .child(hint(detail, t).wrap()),
        )
        .child(toggle)
}
pub(super) fn devices(s: &State, server: &ServerView, t: Theme) -> El {
    let pairing = server.pairing;
    let mut content = card(t).child(switch_row(
        "require-pairing",
        m::devices_require_pairing_title(),
        m::devices_require_pairing_hint(),
        pairing,
        s.ready(),
        t,
        move |s| s.send(Command::Pairing(!pairing)),
    ));
    if server.devices.is_empty() && pairing {
        content = content.child(divider(t)).child(
            el().w_full()
                .padding(14.0)
                .child(hint(m::devices_empty_hint(), t).wrap()),
        );
    }
    if !server.devices.is_empty() {
        let mut list = col()
            .w_full()
            .role("list")
            .label(m::devices_paired_list_label());
        for (index, device) in server.devices.iter().enumerate() {
            if index > 0 {
                list = list.child(divider(t));
            }
            list = list.child(device_row(s, device, t).role("listitem"));
        }
        content = content.child(divider(t)).child(list);
    }
    section(m::devices_section_title(), content, None, t)
}
fn device_row(s: &State, device: &DeviceView, t: Theme) -> El {
    let platform = device.platform.to_lowercase();
    let glyph = if platform.contains("tv") {
        &TV
    } else if platform.contains("ipad") || platform.contains("tablet") {
        &TABLET
    } else if platform.contains("ios")
        || platform.contains("android")
        || platform.contains("iphone")
    {
        &PHONE
    } else {
        &COMPUTER
    };
    let id = device.client_id.clone();
    let name = device.client_name.clone();
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(12.0)
        .py(8.0)
        .child(chip(glyph, false, false, t))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(label(&device.client_name, 13.5, 600.0, t.text).truncate())
                .child(
                    hint(
                        m::devices_subtitle(
                            &device.app,
                            &device.platform,
                            &paired_text(device.paired_at),
                        ),
                        t,
                    )
                    .truncate(),
                ),
        )
        .child(
            button(
                format!("revoke-{id}"),
                m::devices_revoke(),
                s.ready(),
                false,
                t,
            )
            .label(m::devices_revoke_aria_label(&device.client_name))
            .on_press(move |s: &mut State| {
                s.confirmation = Some(Confirmation::Revoke(id.clone(), name.clone()))
            }),
        )
}
pub(super) fn settings(s: &State, server: &ServerView, t: Theme) -> El {
    let awake = server.keep_awake;
    let field = text_input(&s.name, TextStyle::new(13.0, 400.0))
        .key("server-name")
        .label(m::server_name_label())
        .single_line()
        .align_y(rune::Align::Center)
        .help(m::server_name_hint())
        .placeholder(&server.host_name, t.muted)
        .w(260.0)
        .h(31.0)
        .px(9.0)
        .radius(7.0)
        .fill(t.field)
        .color(t.text)
        .border(1.0, t.border)
        .focus_border(t.accent)
        .disabled(!s.ready() && !s.name.focused)
        .on_edit(|s: &mut State| &mut s.name)
        .on_submit(|_: &mut State, tx: &mut Tx| tx.blur())
        .on_focus_change(|s: &mut State, focused, _| {
            if !focused {
                s.save_name(true);
            }
        })
        .on_escape(|s: &mut State, tx| {
            s.save_name(false);
            tx.blur();
        });
    let content = card(t)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(12.0)
                .px(14.0)
                .py(10.0)
                .child(
                    label(m::server_name_label(), 13.0, 550.0, t.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                )
                .child(field),
        )
        .child(divider(t))
        .child(switch_row(
            "keep-awake",
            m::server_keep_awake_title(),
            m::server_keep_awake_hint(),
            awake,
            s.ready(),
            t,
            move |s| s.send(Command::KeepAwake(!awake)),
        ));
    section(m::server_section_title(), content, None, t)
}
fn paired_text(paired_at: u64) -> String {
    let days = now_ms().saturating_sub(paired_at) / 86_400_000;
    if days >= 30 {
        if let Ok(date) = time::OffsetDateTime::from_unix_timestamp((paired_at / 1000) as i64) {
            let (year, month, day) = date.to_calendar_date();
            let month = month as u8;
            let date = match i18n::current() {
                Locale::En => format!("{month}/{day}/{year}"),
                Locale::De => format!("{day}.{month}.{year}"),
                Locale::Es | Locale::Fr => format!("{day}/{month}/{year}"),
                Locale::Ja => format!("{year}/{month}/{day}"),
            };
            return m::devices_paired_on_date(&date);
        }
    }
    let when = match (i18n::current(), days) {
        (Locale::En, 0) => "today".to_string(),
        (Locale::En, 1) => "yesterday".to_string(),
        (Locale::En, n) => format!("{n} days ago"),
        (Locale::De, 0) => "heute".to_string(),
        (Locale::De, 1) => "gestern".to_string(),
        (Locale::De, n) => format!("vor {n} Tagen"),
        (Locale::Es, 0) => "hoy".to_string(),
        (Locale::Es, 1) => "ayer".to_string(),
        (Locale::Es, n) => format!("hace {n} días"),
        (Locale::Fr, 0) => "aujourd’hui".to_string(),
        (Locale::Fr, 1) => "hier".to_string(),
        (Locale::Fr, n) => format!("il y a {n} jours"),
        (Locale::Ja, 0) => "今日".to_string(),
        (Locale::Ja, 1) => "昨日".to_string(),
        (Locale::Ja, n) => format!("{n} 日前"),
    };
    m::devices_paired_relative(&when)
}
