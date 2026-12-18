use super::*;
use rune::{PopupAnchor, PopupItem, PopupMenu};

pub(super) fn folders(s: &State, server: &ServerView, t: Theme) -> El {
    let add = link("add-folder", m::folders_add_folder(), s.ready(), t)
        .child(icon(&PLUS, 14.0).color(t.accent))
        .on_press(State::pick_folder);
    let mut content = card(t);
    if server.folders.is_empty() {
        content = content.child(
            col()
                .w_full()
                .items_center()
                .padding(22.0)
                .gap(6.0)
                .child(chip(&FOLDER, true, false, t))
                .child(title(m::folders_empty_title(), t))
                .child(
                    hint(m::folders_empty_hint(), t)
                        .w(350.0)
                        .wrap()
                        .align(rune::Align::Center),
                )
                .child(
                    button(
                        "add-folder-empty",
                        m::folders_add_folder(),
                        s.ready(),
                        true,
                        t,
                    )
                    .on_press(State::pick_folder),
                ),
        );
    } else {
        for (index, folder) in server.folders.iter().enumerate() {
            if index > 0 {
                content = content.child(divider(t));
            }
            content = content.child(folder_row(s, folder, t));
        }
    }
    section(m::folders_section_title(), content, Some(add), t)
}

fn folder_row(s: &State, f: &FolderView, t: Theme) -> El {
    // IDs originate in the server's UUID settings.
    let id = f.id.parse::<Uuid>().expect("folder UUID");
    let offline = matches!(f.issue, Some(FolderIssue::Offline { .. }));
    let mut name = label(&f.name, 13.5, 600.0, if offline { t.muted } else { t.text })
        .truncate()
        .key(format!("folder-name-{id}"))
        .help(m::folders_rename_title())
        .on_double_press(move |s: &mut State, tx: &mut Tx| s.start_rename(id, tx));
    if let Some(rename) = s.rename.as_ref().filter(|rename| rename.id == id) {
        name = text_input(&rename.edit, TextStyle::new(13.5, 600.0))
            .key(format!("rename-{id}"))
            .label(m::folders_folder_name_label())
            .single_line()
            .align_y(rune::Align::Center)
            .w_full()
            .h(29.0)
            .px(7.0)
            .radius(6.0)
            .fill(t.field)
            .color(t.text)
            .border(1.0, t.border)
            .focus_border(t.accent)
            .on_edit_opt(|s: &mut State| s.rename.as_mut().map(|r| &mut r.edit))
            .on_submit(|s: &mut State, tx: &mut Tx| s.finish_rename(true, tx))
            .on_focus_change(|s: &mut State, focused, tx| {
                if !focused {
                    s.finish_rename(true, tx);
                }
            })
            .on_escape(|s: &mut State, tx| s.finish_rename(false, tx));
    }
    let mut path = hint(&f.path, t)
        .truncate_head()
        .help(&f.path)
        .selectable(true);
    if f.removable {
        path = path.help(format!("{} · {}", m::folders_removable_drive(), f.path));
    }
    let main = row()
        .key(format!("folder-row-{id}"))
        .on_secondary_press(
            move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                show_menu(s, id, press.into(), tx);
            },
        )
        .w_full()
        .items_center()
        .gap(12.0)
        .px(12.0)
        .py(8.0)
        .child(chip(
            if f.removable { &DRIVE } else { &FOLDER },
            false,
            offline,
            t,
        ))
        .child(col().grow(1.0).min_w(0.0).gap(2.0).child(name).child(path))
        .child(folder_status(f, t))
        .child(
            icon_button(
                format!("folder-actions-{id}"),
                m::folders_actions_label(),
                &MORE,
                s.ready(),
                t,
            )
            .expanded(s.menu == Some(id))
            .on_press(move |s: &mut State, tx: &mut Tx| {
                if s.menu == Some(id) {
                    s.menu = None;
                } else {
                    show_menu(s, id, format!("folder-actions-{id}").into(), tx);
                }
            }),
        );
    let mut result = col().w_full().child(main);
    if !offline {
        if let Some((done, total)) = f.progress {
            let fraction = if total == 0 {
                0.0
            } else {
                done as f32 / total as f32
            };
            let label = f
                .activity
                .as_ref()
                .map(activity_label)
                .unwrap_or(m::folders_activity_indexing());
            let bar = progress(fraction, t)
                .role("progressbar")
                .label(label)
                .range_value(done as f64, 0.0, total.max(1) as f64);
            result = result.child(el().w_full().px(55.0).pt(4.0).pb(14.0).child(bar));
        } else if let Some(activity) = &f.activity {
            let bar = el()
                .w_full()
                .h(4.0)
                .radius(2.0)
                .fill(t.track)
                .role("progressbar")
                .label(activity_label(activity))
                .child(
                    el().w_full()
                        .h_full()
                        .radius(2.0)
                        .fill(t.fill)
                        .cycle(rune::Cycle {
                            period: 1.4,
                            phase: 0.0,
                            stops: &[(0.0, 0.25), (0.5, 0.85), (1.0, 0.25)],
                            still: 0.55,
                            fps: 30.0,
                        }),
                );
            result = result.child(el().w_full().px(55.0).pt(4.0).pb(14.0).child(bar));
        }
    }
    if !f.scan_errors.is_empty() {
        let expanded = s.expanded_errors.contains(&id);
        let count = f.scan_errors.len();
        result = result.child(
            el().w_full().px(55.0).child(
                row()
                    .key(format!("scan-errors-{id}"))
                    .role("button")
                    .focusable(true)
                    .expanded(expanded)
                    .cursor(Cursor::Pointer)
                    .items_center()
                    .gap(5.0)
                    .py(4.0)
                    .child(label(
                        if expanded { "▾" } else { "▸" },
                        12.0,
                        600.0,
                        t.error,
                    ))
                    .child(
                        label(
                            m::folders_scan_errors_summary(count, &number(count)),
                            12.0,
                            400.0,
                            t.error,
                        )
                        .wrap(),
                    )
                    .on_press(move |s: &mut State| {
                        if !s.expanded_errors.remove(&id) {
                            s.expanded_errors.insert(id);
                        }
                    }),
            ),
        );
        if expanded {
            let mut errors = col().w_full().gap(6.0).padding(8.0).fill(t.bg).radius(7.0);
            for error in &f.scan_errors {
                errors = errors.child(hint(error, t).wrap().selectable(true));
            }
            result = result.child(el().w_full().px(55.0).py(5.0).child(errors));
        }
    }
    if s.menu == Some(id) {
        let name = f.name.clone();
        let open = open_folder_label();
        result = result.child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(55.0)
                .py(5.0)
                .child(
                    link(
                        format!("rename-action-{id}"),
                        m::folders_menu_rename(),
                        s.ready(),
                        t,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.menu = None;
                        s.start_rename(id, tx);
                    }),
                )
                .child(
                    link(
                        format!("rescan-{id}"),
                        m::folders_menu_rescan(),
                        s.ready(),
                        t,
                    )
                    .on_press(move |s: &mut State| {
                        s.menu = None;
                        s.send(Command::Rescan(Some(id)));
                    }),
                )
                .child(link(format!("open-{id}"), open, s.ready(), t).on_press(
                    move |s: &mut State| {
                        s.menu = None;
                        s.send(Command::OpenFolder(id));
                    },
                ))
                .child(spacer())
                .child(
                    link(
                        format!("remove-{id}"),
                        m::folders_menu_stop_sharing(),
                        s.ready(),
                        t,
                    )
                    .on_press(move |s: &mut State| {
                        s.menu = None;
                        s.confirmation = Some(Confirmation::RemoveFolder(id, name.clone()));
                    }),
                ),
        );
    }
    result
}

fn open_folder_label() -> &'static str {
    if cfg!(target_os = "macos") {
        m::folders_menu_open_in_finder()
    } else if cfg!(windows) {
        m::folders_menu_open_in_explorer()
    } else {
        m::folders_menu_open_folder()
    }
}

fn show_menu(s: &mut State, id: Uuid, anchor: PopupAnchor, tx: &mut Tx) {
    if !s.ready() {
        return;
    }
    // On hosts with native menus, present the OS menu. Else the same actions appear inline.
    if !s.native_window || !rune::popup_menu_supported() {
        s.menu = Some(id);
        return;
    }
    let menu = PopupMenu::new()
        .item(PopupItem::new("rename", m::folders_menu_rename()))
        .item(PopupItem::new("rescan", m::folders_menu_rescan()))
        .item(PopupItem::new("open", open_folder_label()))
        .separator()
        .item(PopupItem::new("remove", m::folders_menu_stop_sharing()));
    tx.popup_menu(
        menu,
        anchor,
        move |s: &mut State, picked, tx| match picked {
            Some("rename") => s.start_rename(id, tx),
            Some("rescan") => s.send(Command::Rescan(Some(id))),
            Some("open") => s.send(Command::OpenFolder(id)),
            Some("remove") => {
                if let Some(folder) = s
                    .server()
                    .and_then(|server| server.folders.iter().find(|f| f.id == id.to_string()))
                {
                    s.confirmation = Some(Confirmation::RemoveFolder(id, folder.name.clone()));
                }
            }
            _ => {}
        },
    );
}

fn folder_status(f: &FolderView, t: Theme) -> El {
    let files = m::figures_files(f.files, &number(f.files));
    let mut main = body(&files, t);
    let mut sub = None;
    if let Some(FolderIssue::Offline { reason }) = &f.issue {
        main = el()
            .self_end()
            .px(8.0)
            .py(2.0)
            .radius(9.0)
            .fill(t.error_bg)
            .child(label(m::folders_offline(), 11.5, 600.0, t.error));
        sub = Some(
            reason
                .as_ref()
                .map(unavailable)
                .unwrap_or_else(|| m::folders_unknown_reason().into()),
        );
    } else if let Some(activity) = &f.activity {
        let text = activity_label(activity);
        main = label(text, 12.5, 550.0, t.accent);
        sub = f
            .progress
            .map(|(done, total)| m::folders_progress(&number(done), &number(total)))
            .or_else(|| (f.files > 0).then_some(files));
    } else if !f.shared {
        match &f.issue {
            Some(FolderIssue::NotShared { reason }) => {
                main = label(m::folders_not_shared(), 12.5, 550.0, t.amber);
                sub = Some(unavailable(reason));
            }
            Some(FolderIssue::NotIndexed) => main = hint(m::folders_not_shared_until_indexed(), t),
            _ => main = hint(m::folders_not_shared(), t),
        }
    } else if f.unreadable > 0 {
        sub = Some(m::folders_unreadable_metadata(
            f.unreadable,
            &number(f.unreadable),
        ));
    }
    let mut result = col().w(200.0).items_end().gap(2.0).child(main.truncate());
    if let Some(sub) = sub {
        result = result.child(
            label(
                &sub,
                12.0,
                400.0,
                if f.unreadable > 0 && f.activity.is_none() && f.shared {
                    t.amber
                } else {
                    t.muted
                },
            )
            .truncate()
            .help(&sub),
        );
    }
    result
}
fn activity_label(activity: &FolderActivity) -> &'static str {
    match activity {
        FolderActivity::ReadingNewFiles => m::folders_activity_reading_new_files(),
        FolderActivity::Indexing => m::folders_activity_indexing(),
        FolderActivity::CheckingForChanges => m::folders_activity_checking_for_changes(),
        FolderActivity::ListingFiles => m::folders_activity_listing_files(),
        FolderActivity::UpdatingMetadata => m::folders_activity_updating_metadata(),
    }
}
fn unavailable(reason: &UnavailableReason) -> String {
    match reason {
        UnavailableReason::Missing => m::folders_unavailable_missing().to_string(),
        UnavailableReason::Unreadable { error } => m::folders_unavailable_unreadable(error),
        UnavailableReason::WrongVolume { expected, found } => {
            m::folders_unavailable_wrong_volume(expected, found)
        }
        UnavailableReason::Other { message } => message.clone(),
    }
}
