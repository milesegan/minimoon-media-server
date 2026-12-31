use super::*;
use crate::{
    covers::{Cover, FolderArt},
    Playing,
};
use minimoon_media_server::{
    library::IndexActivity, scan::ScanError, server::BindError, settings::PairedDevice,
    volume::Unavailable,
};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use std::sync::Arc;
use tokio::sync::mpsc;

fn sample() -> (State, mpsc::UnboundedReceiver<Command>) {
    let (sender, receiver) = mpsc::unbounded_channel();
    let mut s = State::new(PathBuf::from("data"), sender);
    s.native_menus = true;
    s.checking = false;
    s.music = Some("/Users/maya/Music".into());
    s.videos = Some("/Users/maya/Movies".into());
    s.server = Some(Snapshot {
        name: "Living Room".into(),
        address: Some("http://192.168.1.20:41325".into()),
        pairing: true,
        login: Some(true),
        folders: vec![music()],
        ..Default::default()
    });
    (s, receiver)
}

fn window(state: State, size: (f32, f32)) -> Runtime<State> {
    set_up_text();
    let mut rt = Runtime::new(
        state,
        view,
        size,
        Env {
            system_dark: false,
            scale: 1.,
        },
    );
    rt.update(|_, tx| tx.set_font_families(FONTS.0, FONTS.1));
    rt
}

fn settle(rt: &mut Runtime<State>) {
    for _ in 0..45 {
        rt.frame(1. / 60.);
    }
}

fn press(rt: &mut Runtime<State>, key: &str) {
    settle(rt);
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.02);
}

fn removed_folder() -> RemovedFolder {
    let data = tempfile::tempdir().unwrap();
    let media = tempfile::tempdir().unwrap();
    let mut options = minimoon_media_server::LibraryOptions::new(data.path());
    options.watch = false;
    let library = minimoon_media_server::Library::start(options).unwrap();
    let id = library.add_shared_folder(media.path(), None).unwrap();
    library.remove_shared_folder(id).unwrap()
}

/// A press that lasts long enough to be drawn.
fn slow_press(rt: &mut Runtime<State>, key: &str) {
    settle(rt);
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    settle(rt);
    rt.pointer_up(x, y);
    rt.frame(0.02);
}

fn strike(rt: &mut Runtime<State>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    rt.frame(0.02);
}

/// Opens an options menu and picks from it, in either kind of menu.
fn pick(rt: &mut Runtime<State>, key: &str, action: &str) {
    press(rt, key);
    if rt.state.native_menus {
        rt.resolve_popup(Some(action)).unwrap()
    } else {
        press(rt, action)
    }
}

fn music() -> SharedFolderStatus {
    SharedFolderStatus {
        id: Uuid::nil(),
        name: "Music".into(),
        path: "/Volumes/Library/Music".into(),
        removable: true,
        available: true,
        unavailable_reason: None,
        unavailable: None,
        indexed: true,
        scanning: false,
        activity: IndexActivity::Idle,
        outdated: 0,
        outdated_total: 0,
        scan_errors: vec![],
        failed_scans: 0,
        files: 640,
        songs: 634,
        videos: 0,
        changes: 1,
        temporary_failures: 0,
        unreadable: 0,
    }
}

fn folder(n: u128, name: &str, songs: usize, videos: usize) -> SharedFolderStatus {
    SharedFolderStatus {
        id: Uuid::from_u128(n),
        name: name.into(),
        path: format!("/Volumes/Archive/{name}").into(),
        files: songs + videos,
        songs,
        videos,
        ..music()
    }
}

fn device(id: &str, name: &str, app: &str, platform: &str) -> PairedDevice {
    PairedDevice {
        client_id: id.into(),
        client_name: name.into(),
        app: app.into(),
        platform: platform.into(),
        token_hash: String::new(),
        generation: 0,
        paired_at: 0,
        revoked: false,
    }
}

fn phone(id: &str) -> PairedDevice {
    device(id, "Maya’s iPhone", "minimoon", "iOS")
}

fn playing(client: Option<&str>, title: &str) -> Playing {
    Playing {
        client: client.map(str::to_owned),
        address: Some([192, 168, 1, 31].into()),
        title: title.into(),
        art: None,
    }
}

fn request() -> PairingRequest {
    PairingRequest {
        pairing_id: "pair-1".into(),
        code: "521864".into(),
        client_name: "Kitchen".into(),
        app: "minimoon".into(),
        platform: "iOS".into(),
        expires_in: std::time::Duration::from_secs(120),
    }
}

fn port_taken(already_running: bool) -> Failure {
    let kind = std::io::ErrorKind::AddrInUse;
    Failure {
        already_running,
        other_port: (!already_running).then_some(41326),
        ..Failure::from(
            anyhow::Error::new(std::io::Error::from(kind)).context(BindError { port: 41325, kind }),
        )
    }
}

#[test]
fn window_follows_content_until_the_display_limit() {
    let (state, _commands) = sample();
    let mut rt = window(state, (WIDTH, 440.));
    rt.core_mut().host.set_fit_height(true);
    let one = rt.content_height();
    assert_eq!(one, HEIGHT);
    rt.state.server.as_mut().unwrap().folders = (0..7).map(|n| folder(n, "Folk", 12, 0)).collect();
    let two_rows = rt.content_height();
    assert!(two_rows > one, "{two_rows}");
    rt.state.server.as_mut().unwrap().folders = (0..14).map(|n| folder(n, "Folk", 12, 0)).collect();
    assert_eq!(rt.content_height(), TALLEST);
    rt.state.height_limit = 360.;
    assert_eq!(rt.content_height(), 360.);

    // The list scrolls between a header and footer that stay put.
    rt.set_viewport((WIDTH, 360.), 2.);
    settle(&mut rt);
    let top = rt.presented("folder-list").unwrap().0[1];
    assert!(top >= HEAD);
    rt.update(|_, tx| tx.scroll_to_bottom("folder-list"));
    settle(&mut rt);
    assert!(rt.scroll_offset_f64("folder-list").unwrap().1 > 0.);
    assert_eq!(rt.presented("folders").unwrap().0[1], GAP);
    let [_, y, _, h] = rt.presented("total").unwrap().0;
    assert!(y > top && y + h <= 360.5 - GAP, "footer at {y}, height {h}");
}

#[test]
fn a_full_screen_window_fills_with_folders() {
    for full in [true, false] {
        let (mut state, _commands) = sample();
        state.server.as_mut().unwrap().folders = (0..6).map(|n| folder(n, "Folk", 12, 0)).collect();
        let mut rt = window(state, (1200., 700.));
        rt.set_full_screen(full);
        rt.set_maximized(!full);
        if full {
            rt.set_full_screen_top_inset(48.);
        }
        settle(&mut rt);
        let inset = if full { 48. } else { 0. };
        assert_eq!(rt.presented("folders").unwrap().0[1], inset + GAP);
        let [_, y, _, h] = rt.presented("total").unwrap().0;
        assert!((y + h - 700. + GAP).abs() < 1., "footer ends at {}", y + h);
        // Every folder shows, one under the other, across the whole section.
        let place = |n| rt.presented(&Uuid::from_u128(n).to_string()).unwrap().0;
        for n in 1..6 {
            assert!(place(n)[1] >= place(n - 1)[1] + place(n - 1)[3]);
        }
        assert!(place(5)[2] > 600., "{:?}", place(5));
    }
}

#[test]
fn the_window_buttons_have_the_corner_to_themselves() {
    let (state, _commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.set_titlebar_inset(CHROME.titlebar_inset());
    // A short display leaves the least room above the title.
    rt.state.height_limit = 360.;
    rt.set_viewport((WIDTH, 360.), 1.);
    settle(&mut rt);
    let title = rt.presented("title").unwrap().0;
    for [x, y, w, h] in CHROME.traffic_light_rects().unwrap() {
        assert!(x + w < GAP + LEFT && y >= 0. && y + h <= title[1]);
    }
}

#[test]
fn pausing_empties_the_ring() {
    let (state, _commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.poll = Some(poll);
    settle(&mut rt);
    let commits = rt.stats.commits;
    settle(&mut rt);
    assert_eq!(rt.stats.commits, commits, "a full ring rests");
    rt.update(|s, _| s.server.as_mut().unwrap().paused = true);
    rt.frame(1. / 60.);
    assert!(
        rt.wake_deadline().is_some(),
        "the ring asks for its next frame"
    );
    for _ in 0..90 {
        rt.frame(1. / 60.);
    }
    assert_eq!(rt.wake_deadline(), None, "an empty ring rests");
}

#[test]
fn controls_send_commands_and_wait_for_completion() {
    let (state, mut commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.state.server.as_mut().unwrap().devices = vec![phone("first")];
    press(&mut rt, "pause");
    press(&mut rt, "pairing");
    assert_eq!(commands.try_recv().unwrap(), Command::Pause(true));
    assert!(commands.try_recv().is_err());
    rt.update(|s, _| s.finish(Ok(Done::Nothing)));
    press(&mut rt, "pairing");
    assert_eq!(commands.try_recv().unwrap(), Command::Pairing(false));
    rt.update(|s, _| s.finish(Ok(Done::Nothing)));
    press(&mut rt, "settings");
    for (key, command) in [
        ("awake", Command::Awake(true)),
        ("login", Command::Login(false)),
        ("rescan-all", Command::Rescan(None)),
        ("reindex", Command::Reindex),
        ("data", Command::Open("data".into())),
        ("updates", Command::Check),
    ] {
        press(&mut rt, key);
        assert_eq!(commands.try_recv().unwrap(), command);
        rt.update(|s, _| s.finish(Ok(Done::Nothing)));
    }
}

#[test]
fn the_first_launch_offers_the_users_own_folders() {
    let (mut state, mut commands) = sample();
    let v = state.server.as_mut().unwrap();
    v.folders.clear();
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    assert_eq!(rt.state.title(), TITLE);
    assert!(rt.find("pause").is_none());
    press(&mut rt, "approved");
    assert!(commands.try_recv().is_err());
    press(&mut rt, "anyone");
    assert_eq!(commands.try_recv().unwrap(), Command::Pairing(false));
    rt.update(|s, _| s.finish(Ok(Done::Nothing)));
    press(&mut rt, "share-music");
    assert_eq!(
        commands.try_recv().unwrap(),
        Command::Add(vec!["/Users/maya/Music".into()])
    );
}

#[test]
fn device_menus_dispatch_the_selected_action() {
    for native in [true, false] {
        let (mut state, mut commands) = sample();
        state.native_menus = native;
        state.server.as_mut().unwrap().devices = vec![phone("first"), phone("second")];
        let mut rt = window(state, (WIDTH, HEIGHT));
        pick(&mut rt, "device-second", "revoke");
        press(&mut rt, "cancel");
        assert!(commands.try_recv().is_err());
        pick(&mut rt, "device-second", "revoke");
        press(&mut rt, "confirm");
        assert_eq!(
            commands.try_recv().unwrap(),
            Command::Revoke("second".into())
        );
    }
}

#[test]
fn folder_menus_rename_and_rescan() {
    for native in [true, false] {
        let (mut state, mut commands) = sample();
        state.native_menus = native;
        let key = format!("folder-{}", Uuid::nil());
        let mut rt = window(state, (WIDTH, HEIGHT));
        pick(&mut rt, &key, "rescan");
        assert_eq!(
            commands.try_recv().unwrap(),
            Command::Rescan(Some(Uuid::nil()))
        );
        rt.update(|s, _| s.finish(Ok(Done::Nothing)));
        pick(&mut rt, &key, "rename");
        settle(&mut rt);
        assert!(rt.state.folder_name.focused);
        rt.update(|s, _| s.folder_name.text = "Records".into());
        strike(&mut rt, Key::Enter);
        assert_eq!(
            commands.try_recv().unwrap(),
            Command::Rename(Uuid::nil(), "Records".into())
        );
        assert!(rt.state.rename.is_some());
        rt.update(|s, _| s.finish(Ok(Done::Nothing)));
        assert!(rt.state.rename.is_none());
    }
}

#[test]
fn leaving_a_folders_name_keeps_it_and_escape_does_not() {
    let id = Uuid::nil();
    for (typed, escapes, sent) in [
        ("Records", false, true),
        ("Records", true, false),
        ("Music", false, false),
        ("  ", false, false),
    ] {
        let (state, mut commands) = sample();
        let mut rt = window(state, (WIDTH, HEIGHT));
        pick(&mut rt, &format!("folder-{id}"), "rename");
        settle(&mut rt);
        rt.update(|s, _| s.folder_name.text = typed.into());
        if escapes {
            strike(&mut rt, Key::Escape);
        } else {
            rt.window_focus(false);
        }
        settle(&mut rt);
        let command = commands.try_recv().ok();
        let expected = sent.then(|| Command::Rename(id, "Records".into()));
        assert_eq!(command, expected, "{typed}, escape: {escapes}");
        assert_eq!(rt.state.rename.is_some(), sent);
    }
}

#[test]
fn a_click_that_ends_typing_still_counts() {
    let id = Uuid::nil();
    let renamed = Command::Rename(id, "Records".into());
    let removed = removed_folder();
    for (key, clicked) in [
        ("pause", Command::Pause(true)),
        ("quick-rescan", Command::Rescan(None)),
        ("undo", Command::Restore(removed.clone())),
    ] {
        let (mut state, mut commands) = sample();
        state.removed = Some(removed.clone());
        let mut rt = window(state, (WIDTH, HEIGHT));
        pick(&mut rt, &format!("folder-{id}"), "rename");
        settle(&mut rt);
        rt.update(|s, _| s.folder_name.text = "Records".into());
        slow_press(&mut rt, key);
        assert_eq!(commands.try_recv().unwrap(), renamed, "{key}");
        assert_eq!(commands.try_recv().ok(), Some(clicked), "{key}");
        rt.update(|s, _| s.finish(Ok(Done::Nothing)));
        assert!(rt.state.rename.is_none() && rt.state.busy());
        rt.update(|s, _| s.finish(Ok(Done::Nothing)));
        assert!(!rt.state.busy());
    }
}

#[test]
fn news_takes_the_empty_place_under_the_folders() {
    let (state, _commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.core_mut().host.set_fit_height(true);
    settle(&mut rt);
    assert!(rt.find("notice").is_none());
    let row = rt.presented("add").unwrap().0[3];
    assert_eq!(row, COVER_ROW);
    let folders = (0..3).map(|n| folder(n, "Folk", 12, 0)).collect();
    rt.update(|s, _| {
        s.server.as_mut().unwrap().folders = folders;
        s.error = Some("The disk is full. ".repeat(4));
    });
    settle(&mut rt);
    assert!(rt.find("notice").is_some());
    let button = rt.presented("add").unwrap().0[3];
    assert_eq!(button, CONTROL, "adding moves to the head");
    assert_eq!(rt.content_height(), HEIGHT, "the window doesn't jump");
    press(&mut rt, "dismiss-error");
    settle(&mut rt);
    assert!(rt.find("notice").is_none());
    assert_eq!(rt.presented("add").unwrap().0[3], COVER_ROW);
}

#[test]
fn apps_go_by_their_public_names() {
    assert_eq!(app_name("ollumo"), "Ollumo");
    // What the video app first sent, which paired devices keep.
    assert_eq!(app_name("matinee"), "Ollumo");
    assert_eq!(app_name("minimoon-tv"), "MiniMoon");
    assert_eq!(app_name("Jellyfin"), "Jellyfin");
    assert_eq!(app_name("日本語"), "日本語");
}

#[test]
fn a_finished_rename_leaves_another_folders_name_open() {
    // Hold on to the receiver, or nothing can be sent.
    let (mut state, _commands) = sample();
    let first = state.server.as_ref().unwrap().folders[0].id;
    let ids = [first, Uuid::from_u128(99)];
    state.rename = Some(ids[0]);
    state.folder_name = TextEdit::new("Evenings");
    state.save_folder_name();
    state.rename = Some(ids[1]);
    state.finish(Ok(Done::Nothing));
    assert_eq!(state.rename, Some(ids[1]));
}

#[test]
fn escape_keeps_a_device() {
    let (mut state, mut commands) = sample();
    state.server.as_mut().unwrap().devices = vec![phone("first")];
    let mut rt = window(state, (WIDTH, HEIGHT));
    pick(&mut rt, "device-first", "revoke");
    settle(&mut rt);
    assert!(rt.find("device-first").is_none());
    strike(&mut rt, Key::Escape);
    settle(&mut rt);
    assert!(rt.find("confirm").is_none() && rt.find("device-first").is_some());
    assert!(commands.try_recv().is_err());
}

#[test]
fn a_dragged_folder_has_somewhere_to_land() {
    let (state, _commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.update(|s, _| s.dropping = true);
    settle(&mut rt);
    let [x, y, w, h] = rt.presented("landing").unwrap().0;
    assert_eq!([x, y], [GAP + LEFT + GAP, GAP]);
    assert_eq!([x + w, y + h], [WIDTH - GAP - SIDE - GAP, HEIGHT - GAP]);
}

#[test]
fn what_plays_comes_first_in_a_row_like_the_others() {
    let (mut state, _commands) = sample();
    let v = state.server.as_mut().unwrap();
    v.devices = (0..4).map(|n| phone(&n.to_string())).collect();
    v.playing = vec![playing(Some("2"), "Cello Suite No. 1")];
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    let place = |id: &str| rt.presented(id).unwrap().0;
    assert!(place("2")[1] < place("0")[1] && place("0")[1] < place("1")[1]);
    assert_eq!(place("2")[3], place("0")[3]);
}

#[test]
fn a_right_click_opens_a_rows_menu() {
    let (mut state, mut commands) = sample();
    state.server.as_mut().unwrap().devices = vec![phone("first")];
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    let (x, y) = rt.find(&Uuid::nil().to_string()).unwrap();
    rt.pointer_move(x, y);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    rt.frame(0.02);
    rt.resolve_popup(Some("rescan")).unwrap();
    assert_eq!(
        commands.try_recv().unwrap(),
        Command::Rescan(Some(Uuid::nil()))
    );
}

#[test]
fn a_touch_screen_always_shows_the_dots() {
    let (mut state, _commands) = sample();
    state.server.as_mut().unwrap().devices = vec![phone("first")];
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    let menus = [format!("folder-{}", Uuid::nil()), "device-first".into()];
    for key in &menus {
        assert_eq!(
            rt.presented(key).unwrap().1,
            0.,
            "{key} waits for the pointer"
        );
    }
    rt.set_touch_controls(true);
    settle(&mut rt);
    for key in &menus {
        assert_eq!(rt.presented(key).unwrap().1, 1., "{key}");
    }
}

#[test]
fn the_letters_end_level_with_the_second_cover() {
    let mut rt = window(scene("sharing"), (WIDTH, HEIGHT));
    settle(&mut rt);
    let [_, y, _, h] = rt.presented("letters").unwrap().0;
    let [_, row, _, height] = rt.presented(&Uuid::from_u128(2).to_string()).unwrap().0;
    assert_eq!(y + h, row + height - PAD);
}

#[tokio::test]
async fn a_folder_that_stops_being_shared_can_come_back() -> anyhow::Result<()> {
    use minimoon_media_server::{LibraryOptions, MediaServer, ServerOptions};
    let (data, media) = (tempfile::tempdir()?, tempfile::tempdir()?);
    let mut options = ServerOptions::new(LibraryOptions::new(data.path()));
    options.bind = "127.0.0.1".parse()?;
    options.port = 0;
    options.library.watch = false;
    options.advertise = false;
    let server = MediaServer::start(options).await?;
    server.library().add_shared_folder(media.path(), None)?;
    let mut covers = Default::default();

    let (mut state, mut commands) = sample();
    state.server = Some(Snapshot::read(&server, &mut covers).await);
    let id = state.server.as_ref().unwrap().folders[0].id;
    let mut rt = window(state, (WIDTH, HEIGHT));
    pick(&mut rt, &format!("folder-{id}"), "remove");
    for undone in [false, true] {
        let result = commands.try_recv()?.apply(&server).await;
        let snapshot = Snapshot::read(&server, &mut covers).await;
        rt.update(|s, _| s.refresh(snapshot));
        rt.update(|s, _| s.finish(result.map_err(Failure::from)));
        let shared = &rt.state.server.as_ref().unwrap().folders;
        assert_eq!(shared.iter().any(|f| f.id == id), undone);
        if !undone {
            press(&mut rt, "undo");
        }
    }
    settle(&mut rt);
    assert!(rt.find("undo").is_none());
    server.shutdown().await;
    Ok(())
}

#[test]
fn unreadable_files_are_listed() {
    let (mut state, _commands) = sample();
    let id = Uuid::nil();
    let v = state.server.as_mut().unwrap();
    v.folders[0].unreadable = 1;
    v.folders[0].scan_errors = vec![ScanError {
        path: "Private".into(),
        message: "Permission denied".into(),
    }];
    v.art.insert(
        id,
        Arc::new(FolderArt {
            covers: vec![],
            unreadable: vec!["Voice memo.m4a".into()],
        }),
    );
    let mut rt = window(state, (WIDTH, HEIGHT));
    press(&mut rt, &format!("status-{id}"));
    settle(&mut rt);
    assert!(rt.find("files").is_some());
    press(&mut rt, "files-done");
    settle(&mut rt);
    assert!(rt.find("files").is_none());
}

#[cfg(feature = "self-update")]
#[test]
fn installing_blocks_duplicate_checks_and_playback_blocks_restart() {
    use crate::updates::{Offer, Phase};
    let (mut state, mut commands) = sample();
    let version = semver::Version::new(99, 0, 0);
    state.update = Some(Offer {
        version: version.clone(),
        phase: Phase::Ready,
    });
    let mut rt = window(state, (WIDTH, HEIGHT));
    press(&mut rt, "install");
    assert_eq!(commands.try_recv().unwrap(), Command::Install(version));
    assert!(rt.find("dismiss-update").is_none());
    // While it installs, its row takes the place of the button that checks.
    press(&mut rt, "settings");
    settle(&mut rt);
    assert!(rt.find("updates").is_none());
    rt.update(|s, _| {
        s.update.as_mut().unwrap().phase = Phase::Installed;
        s.server.as_mut().unwrap().streams = 1;
    });
    press(&mut rt, "restart");
    assert!(commands.try_recv().is_err());
    rt.update(|s, _| s.server.as_mut().unwrap().streams = 0);
    press(&mut rt, "restart");
    assert_eq!(commands.try_recv().unwrap(), Command::Restart);
}

#[test]
fn checking_from_a_menu_leads_to_the_answer() {
    let (state, mut commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.update(|s, _| s.check_from_menu());
    settle(&mut rt);
    assert_eq!(commands.try_recv().unwrap(), Command::Check);
    assert!(rt.state.settings_open && rt.state.asked);
    // The check at launch may still be running: it answers, and nothing starts another.
    rt.update(|s, _| s.asked = false);
    rt.update(|s, _| s.check_from_menu());
    assert!(rt.state.asked && commands.try_recv().is_err());
}

#[test]
fn checking_from_a_menu_keeps_a_waiting_code_on_screen() {
    let (sender, mut commands) = mpsc::unbounded_channel();
    let mut state = scene("pairing");
    state.commands = sender;
    let mut rt = window(state, (WIDTH, HEIGHT));
    rt.update(|s, _| s.check_from_menu());
    assert_eq!(commands.try_recv().unwrap(), Command::Check);
    assert!(!rt.state.settings_open);
}

#[test]
fn a_new_name_is_saved_on_leaving_settings() {
    let (state, mut commands) = sample();
    let mut rt = window(state, (WIDTH, HEIGHT));
    press(&mut rt, "settings");
    rt.update(|s, _| s.name = TextEdit::new("Draft"));
    rt.set_system_dark(true);
    settle(&mut rt);
    assert_eq!(rt.state.name.text, "Draft");
    // Another command is still running, so the name goes behind it.
    press(&mut rt, "awake");
    assert_eq!(commands.try_recv().unwrap(), Command::Awake(true));
    press(&mut rt, "done");
    assert!(!rt.state.settings_open);
    assert_eq!(commands.try_recv().unwrap(), Command::Name("Draft".into()));
    // The last one counts, even when it's the first again.
    for name in ["Studio", "Studio", "Draft"] {
        rt.update(|s, _| s.send(Command::Name(name.into())));
    }
    assert_eq!(commands.try_recv().unwrap(), Command::Name("Studio".into()));
    assert_eq!(commands.try_recv().unwrap(), Command::Name("Draft".into()));
    assert!(commands.try_recv().is_err());
}

#[test]
fn closing_the_window_keeps_a_new_name_and_leaves_dialogs() {
    let (mut state, mut commands) = sample();
    state.open_settings();
    state.name = TextEdit::new("Draft");
    state.disconnecting = Some("first".into());
    state.window_closed();
    assert_eq!(commands.try_recv().unwrap(), Command::Name("Draft".into()));
    assert!(!state.settings_open && state.disconnecting.is_none());

    state.rename = Some(Uuid::nil());
    state.folder_name = TextEdit::new("Records");
    state.window_closed();
    let renamed = Command::Rename(Uuid::nil(), "Records".into());
    assert_eq!(commands.try_recv().unwrap(), renamed);
    assert!(state.rename.is_none());
}

#[test]
fn a_failed_undo_can_be_tried_again() {
    let (mut state, mut commands) = sample();
    let removed = removed_folder();
    state.send(Command::Restore(removed.clone()));
    commands.try_recv().unwrap();
    state.finish(Err(anyhow::anyhow!("disk full").into()));
    assert_eq!(state.removed, Some(removed));
}

#[test]
fn a_failed_rename_leaves_its_error_in_view() {
    let (mut state, _commands) = sample();
    state.rename = Some(Uuid::nil());
    state.send(Command::Rename(Uuid::nil(), "Records".into()));
    state.finish(Err(anyhow::anyhow!("disk full").into()));
    assert!(state.rename.is_none());
    assert_eq!(state.error.as_deref(), Some("disk full"));
}

#[test]
fn polls_and_save_acknowledgements_preserve_newer_edits() {
    let (mut state, _commands) = sample();
    state.open_settings();
    state.name = TextEdit::new("Studio");
    state.save_name();
    state.name = TextEdit::new("Studio B");
    state.refresh(Snapshot {
        custom_name: Some("Studio".into()),
        ..Default::default()
    });
    state.finish(Ok(Done::Nothing));
    assert_eq!(state.name.text, "Studio B");
}

#[test]
fn pairing_deduplicates_and_expires() {
    let (mut state, _) = sample();
    state.open_settings();
    state.pair(request());
    state.pair(request());
    assert_eq!(state.pairings.len(), 1);
    assert!(!state.settings_open, "the code has to be on screen");
    state.pairings[0].expires = Instant::now();
    let server = state.server.take().unwrap();
    state.refresh(server);
    assert!(state.pairings.is_empty());
}

#[test]
fn a_waiting_code_mounts_above_devices_until_dismissed() {
    let (mut state, _) = sample();
    state.server.as_mut().unwrap().devices = vec![phone("first")];
    state.pair(request());
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    assert!(rt.find("pair-1").is_some());
    assert!(rt.find("devices").is_some());
    assert!(rt.find("connect").is_none());
    press(&mut rt, "dismiss");
    settle(&mut rt);
    assert!(rt.find("pair-1").is_none());
    assert!(rt.find("devices").is_some());
    assert!(rt.find("connect").is_some());
}

#[test]
fn folder_status_tracks_work_and_availability() {
    let l = Locale::En;
    let status = |f: &SharedFolderStatus| home::folder_status(f, l);
    let mut f = music();
    assert_eq!(status(&f), ("634 songs".into(), false));
    f.videos = 1;
    assert_eq!(status(&f), ("634 songs and 1 video".into(), false));
    f.videos = 0;
    f.songs = 0;
    assert_eq!(status(&f), ("No music or videos".into(), false));
    f.unreadable = 3;
    assert_eq!(status(&f), (l.unreadable_files(3), true));
    f.activity = IndexActivity::Reading {
        done: 5,
        total: 1042,
    };
    assert_eq!(status(&f), ("5 of 1,042 read".into(), false));
    f.available = false;
    f.unavailable = Some(Unavailable::Missing);
    assert_eq!(status(&f), ("Plug in “Library”".into(), true));
    f.removable = false;
    assert_eq!(status(&f), ("Folder not found".into(), true));
}

#[test]
fn the_status_names_the_most_pressing_thing() {
    let (mut state, _) = sample();
    let words = |state: &State| state.status().0;
    assert!(state.is_sharing());
    let v = state.server.as_mut().unwrap();
    v.playing = vec![playing(Some("first"), "Cello Suite No. 1")];
    assert_eq!(words(&state), Locale::En.sharing_folders(1));
    assert_eq!(state.activity(), Locale::En.devices_playing(1));
    let f = &mut state.server.as_mut().unwrap().folders[0];
    f.unavailable = Some(Unavailable::Missing);
    assert_eq!(words(&state), Locale::En.drive_unplugged("Music"));
    state.server.as_mut().unwrap().paused = true;
    assert_eq!(words(&state), Locale::En.paused_status());
    assert!(!state.is_sharing());
    state.failure = Some(port_taken(false));
    assert_eq!(words(&state), Locale::En.not_running());
}

#[test]
fn another_copy_of_the_app_is_never_worked_around() {
    let (mut state, mut commands) = sample();
    state.server = None;
    state.failure = Some(port_taken(true));
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    assert!(rt.find("other-port").is_none());
    rt.update(|s, _| s.failure = Some(port_taken(false)));
    press(&mut rt, "other-port");
    assert_eq!(commands.try_recv().unwrap(), Command::Port(41326));
}

#[tokio::test]
async fn retry_recovers_startup_and_resume_on_the_same_port() -> anyhow::Result<()> {
    use minimoon_media_server::{LibraryOptions, MediaServer, ServerOptions};
    use std::net::TcpListener;
    let data = tempfile::tempdir()?;
    let occupied = TcpListener::bind("127.0.0.1:0")?;
    let addr = occupied.local_addr()?;
    let mut options = ServerOptions::new(LibraryOptions::new(data.path()));
    options.bind = addr.ip();
    options.port = addr.port();
    options.library.watch = false;
    options.advertise = false;
    let (sender, mut commands) = mpsc::unbounded_channel();
    let mut state = State::new(data.path().to_owned(), sender);
    state.send(Command::Start);
    assert_eq!(commands.try_recv()?, Command::Start);
    let error = MediaServer::start(options.clone()).await.err().unwrap();
    let bind = error.downcast_ref::<BindError>().unwrap();
    assert_eq!(bind.kind, std::io::ErrorKind::AddrInUse);
    assert_eq!(bind.port, addr.port());
    assert_eq!(data.path().read_dir()?.count(), 0);
    let failure = Failure::from(error).diagnose(data.path());
    assert!(!failure.already_running);
    assert!(failure.other_port.is_some_and(|port| port > addr.port()));
    state.finish(Err(failure));
    let mut rt = window(state, (WIDTH, HEIGHT));
    settle(&mut rt);
    assert!(rt.find("failure").is_some());
    drop(occupied);
    press(&mut rt, "retry");
    assert_eq!(commands.try_recv()?, Command::Start);
    let server = MediaServer::start(options).await?;
    let media = tempfile::tempdir()?;
    server.library().add_shared_folder(media.path(), None)?;
    let mut covers = Default::default();
    let snapshot = Snapshot::read(&server, &mut covers).await;
    rt.update(|s, _| s.refresh(snapshot));
    rt.update(|s, _| s.finish(Ok(Done::Nothing)));
    assert!(rt.state.failure.is_none());
    assert_eq!(server.local_addr().await, Some(addr));

    server.set_paused(true).await?;
    let occupied = TcpListener::bind(addr)?;
    let snapshot = Snapshot::read(&server, &mut covers).await;
    rt.update(|s, _| s.refresh(snapshot));
    press(&mut rt, "pause");
    let result = commands.try_recv()?.apply(&server).await;
    let snapshot = Snapshot::read(&server, &mut covers).await;
    rt.update(|s, _| s.refresh(snapshot));
    rt.update(|s, _| s.finish(result.map_err(Failure::from)));
    assert!(rt.state.failure.is_some());
    assert!(server.is_paused().await);
    drop(occupied);
    press(&mut rt, "retry");
    let resume = commands.try_recv().expect("retry resume");
    assert_eq!(resume, Command::Pause(false));
    let result = resume.apply(&server).await;
    let snapshot = Snapshot::read(&server, &mut covers).await;
    rt.update(|s, _| s.refresh(snapshot));
    rt.update(|s, _| s.finish(result.map_err(Failure::from)));
    assert!(rt.state.failure.is_none());
    assert_eq!(server.local_addr().await, Some(addr));
    server.shutdown().await;
    Ok(())
}

#[test]
fn every_view_fits_the_smallest_window_in_every_language() {
    std::thread::scope(|threads| {
        for locale in [Locale::En, Locale::De, Locale::Es, Locale::Fr, Locale::Ja] {
            threads.spawn(move || every_view_fits(locale));
        }
    });
}

fn every_view_fits(locale: Locale) {
    crate::i18n::tests::LOCALE.set(Some(locale));
    for name in SCENES {
        let mut rt = window(scene(name), (WIDTH, HEIGHT));
        rt.set_titlebar_inset(CHROME.titlebar_inset());
        rt.core_mut().host.set_fit_height(true);
        settle(&mut rt);
        if name != "many" {
            assert_eq!(rt.content_height(), HEIGHT, "{name} in {locale:?}");
        }
        for key in controls(name) {
            let [x, y, w, h] = rt
                .presented(key)
                .unwrap_or_else(|| panic!("no {key} in {name}, {locale:?}"))
                .0;
            assert!(
                x >= 0. && x + w <= WIDTH - 12. && y >= 0. && y + h <= TALLEST,
                "{key} in {name}, {locale:?}: {x} {y} {w} {h}"
            );
        }
    }
}

/// The buttons and switches each scene is about.
fn controls(scene: &str) -> &'static [&'static str] {
    match scene {
        "first" => &[
            "settings",
            "share-music",
            "share-videos",
            "add",
            "anyone",
            "approved",
        ],
        "connect" => &["pause", "settings", "add", "copy"],
        "pairing" => &["pause", "settings", "add", "dismiss"],
        "files" => &["show-files", "files-done"],
        "rename" => &["folder-name"],
        "disconnect" => &["cancel", "confirm"],
        "settings" => &[
            "done",
            "server-name",
            "login",
            "awake",
            "updates",
            "copy",
            "rescan-all",
            "reindex",
            "data",
        ],
        "failed" | "denied" => &["retry", "other-port", "copy-details", "data"],
        "running" => &["retry", "copy-details", "data"],
        _ => &["pause", "settings", "add", "connect", "pairing"],
    }
}

const SCENES: [&str; 18] = [
    "sharing",
    "first",
    "connect",
    "pairing",
    "attention",
    "files",
    "rename",
    "paused",
    "disconnect",
    "settings",
    "failed",
    "denied",
    "running",
    "many",
    "long",
    "removed",
    "update",
    "landing",
];

/// The sample covers: a sheet of 4 by 3 square pictures named by `MINIMOON_SNAP_COVERS`.
fn covers() -> Vec<Cover> {
    let Some(sheet) = std::env::var_os("MINIMOON_SNAP_COVERS") else {
        return vec![];
    };
    let sheet = image::open(sheet).unwrap().into_rgba8();
    let side = sheet.width() / 4;
    (0..12)
        .map(|n| {
            let cell = image::imageops::crop_imm(&sheet, n % 4 * side, n / 4 * side, side, side);
            Cover::new(side, side, cell.to_image().into_raw())
        })
        .collect()
}

/// The scenes the manual snapshot draws.
pub fn scene(name: &str) -> State {
    let (mut state, _commands) = sample();
    let sheet = covers();
    let art = |cells: &[usize]| {
        Arc::new(FolderArt {
            covers: cells
                .iter()
                .filter_map(|n| sheet.get(*n).cloned())
                .collect(),
            unreadable: vec!["Rehearsal, take 4.flac".into(), "Voice memo.m4a".into()],
        })
    };
    let v = state.server.as_mut().unwrap();
    v.folders = vec![
        folder(1, "Music", 634, 0),
        folder(2, "Films", 0, 178),
        folder(3, "Concerts", 212, 48),
    ];
    for (n, cells) in [(1, &[1, 3, 7, 6][..]), (2, &[9, 10, 11])] {
        v.art.insert(Uuid::from_u128(n), art(cells));
    }
    v.devices = vec![
        phone("phone"),
        device("tv", "Bedroom TV", "ollumo", "tvOS"),
        device("ipad", "Study iPad", "minimoon", "iOS"),
    ];
    v.playing = vec![Playing {
        art: sheet.get(3).map(|cover| cover.awake.clone()),
        ..playing(Some("phone"), "Cello Suite No. 1")
    }];
    match name {
        "sharing" => {}
        "first" => {
            v.folders.clear();
            v.playing.clear();
            v.devices.clear();
        }
        "connect" => {
            v.folders = vec![SharedFolderStatus {
                activity: IndexActivity::Reading {
                    done: 12,
                    total: 178,
                },
                ..folder(4, "Movies", 0, 178)
            }];
            v.playing.clear();
            v.devices.clear();
        }
        "pairing" => state.pair(request()),
        "attention" => {
            v.folders[1].unavailable = Some(Unavailable::Missing);
            v.folders[1].available = false;
            v.folders[2] = SharedFolderStatus {
                unreadable: 2,
                ..folder(5, "Recordings", 41, 0)
            };
            v.art.insert(Uuid::from_u128(5), art(&[6]));
            v.folders[0].activity = IndexActivity::Reading {
                done: 412,
                total: 634,
            };
        }
        "files" => {
            v.folders[0].unreadable = 2;
            state.files_open = Some(Uuid::from_u128(1));
        }
        "rename" => {
            state.rename = Some(Uuid::from_u128(1));
            state.folder_name = TextEdit::new("Music");
        }
        "paused" => {
            v.paused = true;
            v.playing.clear();
        }
        "disconnect" => state.disconnecting = Some("tv".into()),
        "settings" => {
            state.open_settings();
            state.name = TextEdit::new("Living Room");
        }
        "failed" => state.failure = Some(port_taken(false)),
        "denied" => {
            let kind = std::io::ErrorKind::PermissionDenied;
            state.failure = Some(Failure {
                other_port: Some(41326),
                ..Failure::from(
                    anyhow::Error::new(std::io::Error::from(kind))
                        .context(BindError { port: 41325, kind }),
                )
            })
        }
        "running" => state.failure = Some(port_taken(true)),
        "many" => {
            v.folders.extend(
                [
                    "Bach",
                    "Ballet",
                    "Chamber music",
                    "Choir",
                    "Concerts",
                    "Folk",
                    "Jazz",
                ]
                .iter()
                .zip(10..)
                .map(|(name, n)| folder(n, name, 100 + n as usize, 0)),
            );
            for n in 10..17 {
                v.art
                    .insert(Uuid::from_u128(n), art(&[n as usize % 11 + 1]));
            }
        }
        "long" => {
            v.name = "Musikzimmer im Dachgeschoss".into();
            v.folders[0].name = "Kammermusik und Liederabende".into();
            v.folders[1].name = "Familienvideos".into();
            v.art.remove(&Uuid::from_u128(2));
            v.devices[0].client_name = "Maximilians iPhone 17 Pro Max".into();
            v.devices[1].client_name = "Fernseher im Schlafzimmer".into();
            v.playing[0].title =
                "Brandenburgisches Konzert Nr. 3 G-Dur, BWV 1048: I. Allegro moderato".into();
        }
        "removed" => state.error = Some("The folder “Concerts” is already shared.".into()),
        "update" => {
            use crate::updates::{Offer, Phase};
            state.update = Some(Offer {
                version: semver::Version::new(1, 2, 0),
                #[cfg(feature = "self-update")]
                phase: Phase::Ready,
                #[cfg(not(feature = "self-update"))]
                phase: Phase::Manual,
            })
        }
        "landing" => state.dropping = true,
        other => panic!("no scene {other}"),
    }
    state
}

/// `MINIMOON_SNAP=pairing MINIMOON_SNAP_DARK=1 cargo test … snapshot -- --ignored` draws one
/// scene into the temporary directory. `MINIMOON_SNAP_LOCALE=de` picks a language, and
/// `MINIMOON_SNAP_HEIGHT=360` a short display. `MINIMOON_SNAP_SCRIPT=input.json` replays input first.
#[test]
#[ignore = "manual visual check"]
fn snapshot() {
    set_up_text();
    fn night(s: &State, cx: &mut Cx<State>) -> El {
        themed_view(s, cx, true)
    }
    fn day(s: &State, cx: &mut Cx<State>) -> El {
        themed_view(s, cx, false)
    }
    if let Ok(tag) = std::env::var("MINIMOON_SNAP_LOCALE") {
        crate::i18n::tests::LOCALE.set(Some(crate::i18n::resolve_locale(&[tag])));
    }
    let name = std::env::var("MINIMOON_SNAP").unwrap_or_else(|_| "sharing".into());
    let dark = std::env::var_os("MINIMOON_SNAP_DARK").is_some();
    let mut state = scene(&name);
    let height = match std::env::var("MINIMOON_SNAP_HEIGHT") {
        Ok(height) => {
            state.height_limit = height.parse().unwrap();
            state.height_limit
        }
        Err(_) if name == "many" => TALLEST,
        Err(_) => HEIGHT,
    };
    let theme = if dark { "dark" } else { "light" };
    let mut args = vec![
        "--chrome".into(),
        "--snap".into(),
        std::env::temp_dir()
            .join(format!("minimoon-{name}-{theme}.png"))
            .display()
            .to_string(),
        "--scale".into(),
        "2".into(),
    ];
    // A script of input to draw the scene after, such as a pointer that moves over a row.
    if let Ok(script) = std::env::var("MINIMOON_SNAP_SCRIPT") {
        args.extend(["--script".into(), script, "--at".into(), "1".into()]);
    }
    rune::App::new(rune::AppSpec {
        families: FONTS,
        ..rune::AppSpec::without_init(TITLE, (WIDTH, height), if dark { night } else { day })
    })
    .with_state(state)
    .chrome(CHROME)
    .args(args)
    .try_run()
    .unwrap();
}
