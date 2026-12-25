//! Native desktop host for the same in-process server as the CLI.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod icons;
mod ui;
mod updates;

use anyhow::{bail, Context, Result};
use minimoon_media_server::{
    library::{LibraryOptions, SharedFolderStatus},
    network::preferred_bind_ip,
    settings::{default_data_dir, AuthMode, PairedDevice},
    MediaServer, ServerOptions,
};
use rune::{App, AppHandle, AppSpec};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::{broadcast::error::RecvError, mpsc};
use tracing_subscriber::filter::LevelFilter;
use ui::State;
use uuid::Uuid;

const TITLE: &str = "MiniMoon Media Server";
const USAGE: &str = "usage: minimoon-media-server-gui [--data-dir <dir>] [--port <port>]";

#[derive(Default)]
struct Snapshot {
    name: String,
    custom_name: Option<String>,
    address: Option<String>,
    paused: bool,
    pairing: bool,
    awake: bool,
    streams: usize,
    folders: Vec<SharedFolderStatus>,
    devices: Vec<PairedDevice>,
}

impl Snapshot {
    async fn read(server: &MediaServer) -> Self {
        let settings = server.library().settings();
        let address = server.local_addr().await.map(|addr| {
            if addr.ip().is_unspecified() {
                let host = preferred_bind_ip()
                    .map(|ip| ip.to_string())
                    .unwrap_or_else(|_| "localhost".into());
                format!("http://{host}:{}", addr.port())
            } else {
                format!("http://{addr}")
            }
        });
        Self {
            name: settings.display_name(),
            custom_name: settings.name,
            address,
            paused: server.is_paused().await,
            pairing: settings.auth == AuthMode::Pairing,
            awake: settings.keep_awake,
            streams: server.active_downloads(),
            folders: server.library().shared_folders(),
            devices: settings
                .pairing
                .devices
                .into_iter()
                .filter(|d| !d.revoked)
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Command {
    Start,
    Pause(bool),
    Name(String),
    Pairing(bool),
    Awake(bool),
    Add(PathBuf),
    Rename(Uuid, String),
    Remove(Uuid),
    Rescan(Option<Uuid>),
    Reindex,
    Revoke(String),
    Open(PathBuf),
    Check,
    #[cfg(feature = "self-update")]
    Install(semver::Version),
    #[cfg(feature = "self-update")]
    Restart,
    Quit,
}

impl Command {
    async fn apply(self, server: &MediaServer) -> Result<()> {
        let library = server.library();
        match self {
            Self::Pause(on) => server.set_paused(on).await?,
            Self::Name(name) => {
                server.set_name(Some(name.trim().to_owned()).filter(|n| !n.is_empty()))?
            }
            Self::Pairing(on) => server.set_auth_mode(if on {
                AuthMode::Pairing
            } else {
                AuthMode::None
            })?,
            Self::Awake(on) => server.set_keep_awake(on)?,
            Self::Add(path) => {
                library.add_shared_folder(&path, None)?;
            }
            Self::Rename(id, name) => {
                if name.trim().is_empty() {
                    bail!("{}", i18n::current().folder_needs_name())
                }
                library.rename_shared_folder(id, name.trim())?
            }
            Self::Remove(id) => library.remove_shared_folder(id)?,
            Self::Rescan(id) => library.rescan(id),
            Self::Reindex => library.reindex_everything()?,
            Self::Revoke(id) => server.revoke_device(&id)?,
            #[cfg(feature = "self-update")]
            Self::Install(_) | Self::Restart => unreachable!(),
            Self::Start | Self::Open(_) | Self::Check | Self::Quit => unreachable!(),
        }
        Ok(())
    }
}

enum Exit {
    Quit,
    #[cfg(feature = "self-update")]
    Restart,
}

// Block on library locks here, away from both Rune and Tokio's I/O workers.
// Serialize commands and reads so an older poll cannot overwrite a successful edit.
async fn serve(
    options: ServerOptions,
    ui: AppHandle<State>,
    mut commands: mpsc::UnboundedReceiver<Command>,
) -> Exit {
    if !cfg!(debug_assertions) {
        updates::check(ui.clone(), false);
    }
    let mut server = None;
    let mut poll = tokio::time::interval(Duration::from_secs(1));
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let exit = loop {
        let command = tokio::select! {
            _ = poll.tick(), if server.is_some() => None,
            command = commands.recv() => match command {
                None | Some(Command::Quit) => break Exit::Quit,
                other => other,
            }
        };
        let result = match command {
            None => None,
            Some(Command::Start) => {
                if server.is_some() {
                    continue;
                }
                match MediaServer::start(options.clone()).await {
                    Ok(running) => {
                        forward_requests(&running, ui.clone());
                        server = Some(running);
                        Some(Ok(()))
                    }
                    Err(error) => Some(Err(error)),
                }
            }
            #[cfg(feature = "self-update")]
            Some(Command::Install(version)) => {
                updates::signed::start(ui.clone(), version);
                continue;
            }
            #[cfg(feature = "self-update")]
            Some(Command::Restart) => {
                if server
                    .as_ref()
                    .is_some_and(|server| server.active_downloads() > 0)
                {
                    continue;
                }
                ui.update(|_, tx| tx.quit());
                break Exit::Restart;
            }
            Some(Command::Check) => {
                updates::check(ui.clone(), true);
                continue;
            }
            Some(Command::Open(path)) => Some(reveal(&path)),
            Some(command) => {
                let running = server.as_ref().expect("controls require a running server");
                Some(command.apply(running).await)
            }
        };
        let snapshot = match &server {
            Some(server) => Some(Snapshot::read(server).await),
            None => None,
        };
        ui.update(move |s, tx| {
            if let Some(view) = snapshot {
                if s.server_name() != Some(view.name.as_str()) {
                    tx.set_title(format!("{} – {TITLE}", view.name));
                }
                s.refresh(view)
            }
            if let Some(result) = result {
                let failed = result.is_err();
                s.finish(result);
                if failed {
                    tx.scroll_into_view(if s.error.is_some() {
                        "notice"
                    } else {
                        "failure"
                    })
                }
            }
        });
    };
    if let Some(server) = server {
        server.shutdown().await
    }
    exit
}

fn forward_requests(server: &MediaServer, ui: AppHandle<State>) {
    let mut requests = server.pairing_requests();

    tokio::spawn(async move {
        loop {
            match requests.recv().await {
                Ok(request) => ui.update(move |s, tx| {
                    tx.scroll_into_view(request.pairing_id.clone());
                    s.pair(request)
                }),
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            }
        }
    });
}

/// Strips Windows verbatim path prefixes (`\\?\` / `\\?\UNC\`) that `canonicalize` adds,
/// which look unfamiliar in the UI and confuse `explorer.exe`.
fn display_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        strip_verbatim_prefix(path)
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

#[cfg(any(windows, test))]
fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        PathBuf::from(local)
    } else {
        path.to_path_buf()
    }
}

/// Shows `path` in the platform's file manager.
fn reveal(path: &Path) -> Result<()> {
    let path = display_path(path);
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let locale = i18n::current();
    let status = std::process::Command::new(opener)
        .arg(&path)
        .status()
        .with_context(|| locale.cant_run_opener(opener))?;
    // Explorer exits with 1 even when it opened the folder.
    if !status.success() && !cfg!(windows) {
        bail!("{}", locale.cant_open_path(&path.display().to_string()));
    }
    Ok(())
}

struct Args {
    data_dir: Option<PathBuf>,
    port: Option<u16>,
}

fn parse_args() -> Result<Args> {
    let mut parsed = Args {
        data_dir: None,
        port: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => {
                parsed.data_dir = Some(args.next().context(USAGE)?.into());
            }
            "--port" => {
                parsed.port = Some(args.next().context(USAGE)?.parse().context(USAGE)?);
            }
            // macOS passes these when launching from Finder or with NSUserDefaults overrides.
            _ if arg.starts_with("-psn_") => {}
            "-AppleLanguages" => {
                let _ = args.next();
            }
            _ => bail!("unknown argument {arg}\n\n{USAGE}"),
        }
    }
    Ok(parsed)
}

fn main() -> Result<()> {
    let args = parse_args()?;
    let filter = tracing_subscriber::filter::Targets::new()
        .with_default(LevelFilter::WARN)
        .with_target("lofty", LevelFilter::ERROR)
        .with_target("mdns_sd", LevelFilter::ERROR);
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();

    let data_dir = match args.data_dir {
        Some(dir) => dir,
        None => default_data_dir()?,
    };
    let mut options = ServerOptions::new(LibraryOptions::new(&data_dir));
    if let Some(port) = args.port {
        options.port = port;
    }

    let (commands, rx) = mpsc::unbounded_channel();
    let mut state = State::new(data_dir, commands.clone());
    state.send(Command::Start);
    let app = App::new(AppSpec {
        min_size: Some((740., 140.)),
        ..AppSpec::without_init(TITLE, (780., 740.), ui::view)
    })
    .chrome(ui::CHROME)
    .fit_content_height()
    .with_state(state)
    .args([]);
    let handle = app.handle();
    let window_ui = handle.clone();
    let app = app.on_window(move |window| {
        let window = window.clone();
        window_ui.update(move |s, _| {
            s.window = Some(window);
            s.update_height_limit();
        });
    });
    let runtime = tokio::runtime::Runtime::new()?;
    let worker = std::thread::spawn(move || runtime.block_on(serve(options, handle, rx)));
    let result = app.try_run();
    let _ = commands.send(Command::Quit);
    let exit = worker
        .join()
        .map_err(|_| anyhow::anyhow!("server thread panicked"))?;
    result.map_err(|e| anyhow::anyhow!("{e}"))?;
    match exit {
        Exit::Quit => Ok(()),
        #[cfg(feature = "self-update")]
        Exit::Restart => match self_update::restart::restart()? {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn commands_control_the_embedded_server() -> Result<()> {
        let data = tempfile::tempdir()?;
        let media = tempfile::tempdir()?;
        let mut options = ServerOptions::new(LibraryOptions::new(data.path()));
        options.library.watch = false;
        options.bind = "127.0.0.1".parse()?;
        options.port = 0;
        options.advertise = false;
        let server = MediaServer::start(options).await?;
        Command::Name("  Studio ".into()).apply(&server).await?;
        Command::Pairing(true).apply(&server).await?;
        Command::Add(media.path().to_owned()).apply(&server).await?;
        let v = Snapshot::read(&server).await;
        assert_eq!(v.name, "Studio");
        assert!(v.pairing && v.address.is_some());
        let id = v.folders[0].id;
        assert!(Command::Rename(id, "  ".into())
            .apply(&server)
            .await
            .is_err());
        Command::Rename(id, " Music ".into()).apply(&server).await?;
        Command::Pause(true).apply(&server).await?;
        let v = Snapshot::read(&server).await;
        assert_eq!(v.folders[0].name, "Music");
        assert!(v.paused && v.address.is_none());
        Command::Remove(id).apply(&server).await?;
        Command::Pause(false).apply(&server).await?;
        let v = Snapshot::read(&server).await;
        assert!(v.folders.is_empty() && !v.paused);
        server.shutdown().await;
        Ok(())
    }
    #[test]
    fn strips_windows_verbatim_prefixes() {
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\C:\Users\me\Music")),
            PathBuf::from(r"C:\Users\me\Music")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\UNC\nas\media\Music")),
            PathBuf::from(r"\\nas\media\Music")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"C:\Users\me\Music")),
            PathBuf::from(r"C:\Users\me\Music")
        );
    }
}
