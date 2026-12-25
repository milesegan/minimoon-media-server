//! Native desktop host for the same in-process server as the CLI.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod covers;
mod i18n;
mod icons;
mod tray;
mod ui;
mod updates;

use anyhow::{bail, Context, Result};
use covers::{Covers, FolderArt};
use minimoon_media_server::{
    library::{LibraryOptions, RemovedFolder, SharedFolderStatus},
    network::{free_port_after, is_server_on, preferred_bind_ip},
    server::BindError,
    settings::{default_data_dir, AuthMode, PairedDevice, Settings},
    MediaServer, ServerOptions,
};
use rune::{
    login_item::{self, LoginItemOptions, LoginItemStatus},
    App, AppHandle, AppSpec, Pixels,
};
use std::{
    collections::HashMap,
    net::IpAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::sync::{broadcast::error::RecvError, mpsc};
use tracing_subscriber::filter::LevelFilter;
use tray::Background;
use ui::State;
use uuid::Uuid;

const TITLE: &str = "MiniMoon Media Server";
const USAGE: &str =
    "usage: minimoon-media-server-gui [--data-dir <dir>] [--port <port>] [--hidden]";

#[derive(Default)]
struct Snapshot {
    name: String,
    custom_name: Option<String>,
    address: Option<String>,
    paused: bool,
    pairing: bool,
    awake: bool,
    /// Open downloads, which an update waits for.
    #[cfg_attr(not(feature = "self-update"), allow(dead_code))]
    streams: usize,
    folders: Vec<SharedFolderStatus>,
    devices: Vec<PairedDevice>,
    art: HashMap<Uuid, Arc<FolderArt>>,
    playing: Vec<Playing>,
    /// Whether the app starts at login, where the system can do that.
    login: Option<bool>,
}

/// What a device is streaming, as people would name it.
#[derive(Clone)]
struct Playing {
    client: Option<String>,
    address: Option<IpAddr>,
    title: String,
    art: Option<Pixels>,
}

impl Snapshot {
    async fn read(server: &MediaServer, covers: &mut Covers) -> Self {
        let library = server.library();
        let settings = library.settings();
        let folders = library.shared_folders();
        let playing = server.playing();
        covers.update(library, &folders, &playing);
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
            folders,
            devices: settings
                .pairing
                .devices
                .into_iter()
                .filter(|d| !d.revoked)
                .collect(),
            art: covers.folders(),
            playing: playing
                .into_iter()
                .map(|p| Playing {
                    title: library.title(p.folder, &p.path),
                    art: covers.item(&p),
                    client: p.viewer.client,
                    address: p.viewer.address,
                })
                .collect(),
            login: None,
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
    Login(bool),
    /// Listen on another port, starting or resuming.
    Port(u16),
    Add(Vec<PathBuf>),
    /// Share a folder again after `Remove`.
    Restore(RemovedFolder),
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

/// What a finished command leaves to show.
#[derive(Debug)]
enum Done {
    Nothing,
    Removed(RemovedFolder),
    /// The system wants the user to allow opening at login.
    NeedsApproval,
}

/// Why a command failed, and what might help when the server couldn't start.
#[derive(Debug)]
struct Failure {
    error: anyhow::Error,
    /// Another copy of this app holds the port, sharing the same folders.
    already_running: bool,
    other_port: Option<u16>,
}

type Outcome = Result<Done, Failure>;

impl From<anyhow::Error> for Failure {
    fn from(error: anyhow::Error) -> Self {
        Self {
            error,
            already_running: false,
            other_port: None,
        }
    }
}

impl Failure {
    /// Looks at what's on the port. Blocks for up to a couple of seconds.
    fn diagnose(mut self, data_dir: &Path) -> Self {
        use std::io::ErrorKind::{AddrInUse, PermissionDenied};
        let Some(bind) = self.error.downcast_ref::<BindError>() else {
            return self;
        };
        let (port, kind) = (bind.port, bind.kind);
        self.already_running = kind == AddrInUse
            && Settings::peek(data_dir)
                .is_some_and(|settings| is_server_on(port, settings.server_id));
        // Two copies must never share one index, whatever port they use.
        if !self.already_running && matches!(kind, AddrInUse | PermissionDenied) {
            self.other_port = free_port_after(port);
        }
        self
    }
}

const APP_ID: &str = "com.plastaq.minimoon-media-server";

fn login_options() -> LoginItemOptions {
    LoginItemOptions::new()
        .app_id(APP_ID)
        .display_name(TITLE)
        .arg("--hidden")
}

fn starts_at_login() -> Option<bool> {
    match login_item::status_with(&login_options()) {
        LoginItemStatus::Enabled => Some(true),
        LoginItemStatus::Disabled | LoginItemStatus::RequiresApproval => Some(false),
        // macOS says this of an app that has never been a login item, and of one that can't be:
        // a program outside a bundle.
        LoginItemStatus::NotFound if cfg!(target_os = "macos") => std::env::current_exe()
            .is_ok_and(|exe| {
                exe.parent()
                    .is_some_and(|dir| dir.ends_with("Contents/MacOS"))
            })
            .then_some(false),
        _ => None,
    }
}

fn start_at_login(on: bool) -> Result<Done> {
    let options = login_options();
    login_item::set_enabled_with(on, &options)?;
    let blocked = on && login_item::status_with(&options) == LoginItemStatus::RequiresApproval;
    Ok(if blocked {
        Done::NeedsApproval
    } else {
        Done::Nothing
    })
}

impl Command {
    async fn apply(self, server: &MediaServer) -> Result<Done> {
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
            Self::Port(port) => server.set_port(port).await?,
            Self::Add(paths) => {
                let mut result = Ok(());
                for path in paths {
                    if let Err(error) = library.add_shared_folder(&path, None) {
                        result = result.and(Err(error));
                    }
                }
                result?
            }
            Self::Restore(folder) => library.restore_shared_folder(folder)?,
            Self::Rename(id, name) => {
                if name.trim().is_empty() {
                    bail!("{}", i18n::current().folder_needs_name())
                }
                library.rename_shared_folder(id, name.trim())?
            }
            Self::Remove(id) => return Ok(Done::Removed(library.remove_shared_folder(id)?)),
            Self::Login(on) => return start_at_login(on),
            Self::Rescan(id) => library.rescan(id),
            Self::Reindex => library.reindex_everything()?,
            Self::Revoke(id) => server.revoke_device(&id)?,
            #[cfg(feature = "self-update")]
            Self::Install(_) | Self::Restart => unreachable!(),
            Self::Start | Self::Open(_) | Self::Check | Self::Quit => unreachable!(),
        }
        Ok(Done::Nothing)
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
    mut options: ServerOptions,
    ui: AppHandle<State>,
    mut commands: mpsc::UnboundedReceiver<Command>,
) -> Exit {
    if !cfg!(debug_assertions) {
        updates::check(ui.clone(), false);
    }
    let mut server: Option<MediaServer> = None;
    let mut covers = Covers::default();
    let mut login = starts_at_login();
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
            Some(command @ (Command::Start | Command::Port(_))) if server.is_none() => {
                if let Command::Port(port) = command {
                    options.port = port;
                }
                Some(match MediaServer::start(options.clone()).await {
                    Ok(running) => {
                        forward_requests(&running, ui.clone());
                        // It listens there already, so this only remembers the choice.
                        let saved = match command {
                            Command::Port(port) => running.set_port(port).await,
                            _ => Ok(()),
                        };
                        if let Err(error) = saved {
                            tracing::warn!("can't save the port: {error:#}");
                        }
                        server = Some(running);
                        Ok(Done::Nothing)
                    }
                    Err(error) => Err(error),
                })
            }
            Some(Command::Start) => continue,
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
            Some(Command::Open(path)) => Some(reveal(&path).map(|()| Done::Nothing)),
            Some(command) => {
                let running = server.as_ref().expect("controls require a running server");
                let changes_login = matches!(command, Command::Login(_));
                let result = command.apply(running).await;
                if changes_login {
                    login = starts_at_login();
                }
                Some(result)
            }
        };
        let result: Option<Outcome> = result.map(|result| {
            result.map_err(|error| Failure::from(error).diagnose(&options.library.data_dir))
        });
        let snapshot = match &server {
            Some(server) => Some(Snapshot {
                login,
                ..Snapshot::read(server, &mut covers).await
            }),
            None => None,
        };
        ui.update(move |s, tx| {
            if let Some(view) = snapshot {
                if s.server().map(|old| &old.name) != Some(&view.name) {
                    tx.set_title(format!("{} – {TITLE}", view.name));
                }
                s.refresh(view)
            }
            if let Some(result) = result {
                s.finish(result)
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
                Ok(request) => ui.update(move |s, _| s.pair(request)),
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
    /// Started at login: stay in the notification area.
    hidden: bool,
}

fn parse_args() -> Result<Args> {
    let mut parsed = Args {
        data_dir: None,
        port: None,
        hidden: false,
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
            "--hidden" => parsed.hidden = true,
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

/// Copies with their own data directories run side by side.
fn instance_id(data_dir: &Path) -> String {
    use std::hash::{Hash, Hasher};
    if default_data_dir().is_ok_and(|default| default == data_dir) {
        return APP_ID.into();
    }
    let path = std::fs::canonicalize(data_dir)
        .or_else(|_| std::path::absolute(data_dir))
        .unwrap_or_else(|_| data_dir.to_owned());
    let mut hasher = std::hash::DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{APP_ID}.data-{:x}", hasher.finish())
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
    // Two copies must never share one data directory. This one's window opens instead.
    if !rune::single_instance(&instance_id(&data_dir)) {
        return Ok(());
    }
    let mut options = ServerOptions::new(LibraryOptions::new(&data_dir));
    if let Some(port) = args.port {
        options.port = port;
    }

    let (commands, rx) = mpsc::unbounded_channel();
    let mut state = State::new(data_dir, commands.clone());
    state.send(Command::Start);
    let mut app = App::new(AppSpec {
        min_size: Some((ui::WIDTH, 140.)),
        ..AppSpec::without_init(TITLE, (ui::WIDTH, ui::HEIGHT), ui::view)
    })
    .chrome(ui::CHROME)
    .fit_content_height()
    .with_state(state)
    .keep_running()
    .on_reopen(|s, has_window, _| !has_window && s.open_window())
    .on_close(|s, tx| {
        s.window_closed();
        // Without an icon to come back to, closing the window quits.
        if !s.background.as_ref().is_some_and(|b| b.takes_over()) {
            tx.quit()
        }
    })
    .args([]);
    let handle = app.handle();
    let window_ui = handle.clone();
    app = app.on_window(move |window| {
        let window = window.clone();
        window_ui.update(move |s, _| {
            s.window_opened(window);
        });
    });
    match Background::new(&mut app) {
        Ok(background) => {
            // Linux finds out later whether anything shows the icon.
            if args.hidden && !cfg!(target_os = "linux") {
                app = app.windowless();
            }
            handle.update(move |s, _| {
                s.background = Some(background);
                s.sync();
            });
        }
        Err(error) => tracing::warn!("no tray icon: {error}"),
    }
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
        Exit::Restart => {
            rune::release_instance();
            // Someone asked for this restart in the window, so it comes back.
            let args = std::env::args_os().skip(1).filter(|arg| arg != "--hidden");
            match self_update::restart::restart_with(args)? {}
        }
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
        let mut covers = Covers::default();
        Command::Name("  Studio ".into()).apply(&server).await?;
        Command::Pairing(true).apply(&server).await?;
        Command::Add(vec![media.path().to_owned()])
            .apply(&server)
            .await?;
        let v = Snapshot::read(&server, &mut covers).await;
        assert_eq!(v.name, "Studio");
        assert!(v.pairing && v.address.is_some());
        let id = v.folders[0].id;
        assert!(Command::Rename(id, "  ".into())
            .apply(&server)
            .await
            .is_err());
        Command::Rename(id, " Music ".into()).apply(&server).await?;
        Command::Pause(true).apply(&server).await?;
        let v = Snapshot::read(&server, &mut covers).await;
        assert_eq!(v.folders[0].name, "Music");
        assert!(v.paused && v.address.is_none());
        let removed = match Command::Remove(id).apply(&server).await? {
            Done::Removed(folder) => folder,
            other => panic!("{other:?}"),
        };
        Command::Restore(removed).apply(&server).await?;
        let v = Snapshot::read(&server, &mut covers).await;
        assert_eq!((v.folders[0].id, v.folders[0].name.as_str()), (id, "Music"));
        Command::Remove(id).apply(&server).await?;
        Command::Pause(false).apply(&server).await?;
        let v = Snapshot::read(&server, &mut covers).await;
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
