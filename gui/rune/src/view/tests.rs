use super::fixtures::demo;
use super::*;
use minimoon_media_server_gui_types::PairingEvent;
use rune::{Env, FileDialogKind, Key, KeyEvent, Runtime};
use std::path::PathBuf;
use tokio::sync::mpsc;

fn runtime() -> (Runtime<State>, mpsc::UnboundedReceiver<Command>) {
    let (send, receive) = mpsc::unbounded_channel();
    let mut state = State::new("/tmp/minimoon".into(), Some(send));
    demo(&mut state, true, false);
    let mut rt = Runtime::new(state, view, (760.0, 780.0), Env::new(false, 1.0));
    rt.frame(0.0);
    (rt, receive)
}

#[test]
fn pause_and_folder_picker_send_commands_through_the_native_controls() {
    let (mut rt, mut commands) = runtime();
    rt.click("pause");
    assert!(matches!(commands.try_recv(), Ok(Command::Pause(true))));
    assert!(!rt.state.ready());
    rt.update(|s, _| s.pending = 0);
    rt.frame(0.016);

    rt.click("add-folder");
    assert!(matches!(
        rt.file_dialog(),
        Some((FileDialogKind::Folder, _))
    ));
    rt.resolve_file_dialog(None).unwrap();
    rt.frame(0.016);
    assert!(rt.state.ready());
    assert!(commands.try_recv().is_err());
    rt.click("add-folder");
    let path = PathBuf::from("/tmp/music");
    rt.resolve_file_dialog(Some(path.clone())).unwrap();
    rt.frame(0.016);
    assert!(matches!(commands.try_recv(), Ok(Command::AddFolder(chosen)) if chosen == path));
}

#[test]
fn remove_and_revoke_require_confirmation() {
    let (mut rt, mut commands) = runtime();
    let folder = "00000000-0000-0000-0000-000000000001";
    rt.click(&format!("folder-actions-{folder}"));
    rt.click(&format!("remove-{folder}"));
    assert!(rt.state.confirmation.is_some());
    assert!(commands.try_recv().is_err());
    rt.click("cancel-confirmation");
    assert!(rt.state.confirmation.is_none());
    rt.click("revoke-phone");
    assert!(commands.try_recv().is_err());
    rt.click("confirm-action");
    assert!(matches!(commands.try_recv(), Ok(Command::Revoke(id)) if id == "phone"));
}

#[test]
fn rename_and_server_name_are_committed_by_keyboard() {
    let (mut rt, mut commands) = runtime();
    let folder = "00000000-0000-0000-0000-000000000001";
    rt.click(&format!("folder-actions-{folder}"));
    rt.click(&format!("rename-action-{folder}"));
    assert!(rt.state.rename.is_some());
    // Replace the selected folder name and commit with Return.
    for ch in "Songs".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(
        matches!(commands.try_recv(), Ok(Command::RenameFolder(id, name)) if id.to_string() == folder && name == "Songs")
    );
    rt.update(|s, _| s.pending = 0);
    rt.frame(0.016);

    rt.click("server-name");
    for ch in "Studio".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(matches!(commands.try_recv(), Ok(Command::SetName(name)) if name == "Studio"));
}

#[test]
fn pairing_code_disappears_on_dismissal_or_when_device_has_paired() {
    let (mut rt, _) = runtime();
    let request = PairingEvent {
        pairing_id: "pending".into(),
        code: "123456".into(),
        client_name: "Kitchen".into(),
        app: "MiniMoon".into(),
        platform: "iOS".into(),
        expires_in_secs: 120,
    };
    let shown = now_ms();
    let event = request.clone();
    rt.update(move |s, _| s.add_pairing(event, shown));
    rt.frame(0.016);
    assert!(rt.find("pairing-code-pending").is_some());
    rt.click("dismiss-pending");
    assert!(rt.state.pairings.is_empty());

    rt.update(move |s, tx| {
        s.add_pairing(request, shown);
        let mut status = s.status.clone();
        status.server.as_mut().unwrap().devices.push(DeviceView {
            client_id: "kitchen".into(),
            client_name: "Kitchen".into(),
            app: "MiniMoon".into(),
            platform: "iOS".into(),
            paired_at: shown,
        });
        s.set_status(status, tx);
    });
    rt.frame(0.016);
    assert!(rt.state.pairings.is_empty());
}
