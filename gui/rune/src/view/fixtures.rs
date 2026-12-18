use super::*;
#[cfg(feature = "tooling")]
use minimoon_media_server_gui_types::PairingEvent;
use minimoon_media_server_gui_types::Status;

// Headless scenes contain sample data only. The server starts from on_ready, skipped by Rune
// snapshots, so these never touch real settings or bind a network port.
#[cfg(feature = "tooling")]
type Scene = (&'static str, fn(&mut State));
#[cfg(feature = "tooling")]
pub const SCENES: &[Scene] = &[
    ("empty", |s| demo(s, false, false)),
    ("running", |s| demo(s, true, false)),
    ("paused", |s| demo(s, true, true)),
    ("pairing", |s| {
        demo(s, true, false);
        s.add_pairing(
            PairingEvent {
                pairing_id: "demo".into(),
                code: "284916".into(),
                client_name: "Living Room Apple TV".into(),
                app: "Matinee".into(),
                platform: "tvOS".into(),
                expires_in_secs: 120,
            },
            now_ms(),
        );
    }),
    ("failed", |s| {
        s.status = Status {
            phase: StatusPhase::Failed,
            error: Some("Address already in use (os error 48)".into()),
            data_dir: "/tmp/minimoon".into(),
            server: None,
        };
    }),
];
pub(super) fn demo(s: &mut State, populated: bool, paused: bool) {
    use minimoon_media_server_gui_types::FolderView;
    let folders = if populated {
        vec![
            FolderView {
                id: "00000000-0000-0000-0000-000000000001".into(),
                name: "Music".into(),
                path: "/Users/example/Music".into(),
                removable: false,
                shared: true,
                issue: None,
                activity: None,
                progress: None,
                files: 48213,
                unreadable: 0,
                scan_errors: vec![],
            },
            FolderView {
                id: "00000000-0000-0000-0000-000000000002".into(),
                name: "Movies".into(),
                path: "/Volumes/Media/Movies".into(),
                removable: true,
                shared: true,
                issue: None,
                activity: Some(FolderActivity::ReadingNewFiles),
                progress: Some((128, 420)),
                files: 986,
                unreadable: 0,
                scan_errors: vec![],
            },
        ]
    } else {
        vec![]
    };
    s.status = Status {
        phase: StatusPhase::Running,
        error: None,
        data_dir: "/tmp/minimoon".into(),
        server: Some(ServerView {
            name: "MiniMoon".into(),
            custom_name: None,
            host_name: "MiniMoon".into(),
            pairing: true,
            keep_awake: false,
            paused,
            address: (!paused).then(|| "http://192.168.1.24:8787".into()),
            downloads: if populated { 2 } else { 0 },
            folders,
            devices: if populated {
                vec![DeviceView {
                    client_id: "phone".into(),
                    client_name: "iPhone".into(),
                    app: "MiniMoon".into(),
                    platform: "iOS".into(),
                    paired_at: now_ms(),
                }]
            } else {
                vec![]
            },
        }),
    };
}
