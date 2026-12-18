//! The embedded server and its commands live on a worker, away from the window event loop.
use crate::state::State;
use anyhow::{bail, Context, Result};
use minimoon_media_server::settings::AuthMode;
use minimoon_media_server::{MediaServer, ServerOptions};
use minimoon_media_server_gui_types::desktop::{display_path, reveal, server_view};
use minimoon_media_server_gui_types::{i18n, PairingEvent, Status, StatusPhase};
use rune::{AppHandle, Attention, QuitCleanup, WindowHandle};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{broadcast, mpsc};
use uuid::Uuid;

pub enum Command {
    Pause(bool),
    SetName(String),
    Pairing(bool),
    KeepAwake(bool),
    AddFolder(PathBuf),
    RenameFolder(Uuid, String),
    RemoveFolder(Uuid),
    Rescan(Option<Uuid>),
    OpenFolder(Uuid),
    OpenDataFolder,
    Reindex,
    Revoke(String),
    CheckUpdates,
    Shutdown(Option<QuitCleanup>),
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub async fn serve(
    options: ServerOptions,
    data_dir: PathBuf,
    mut commands: mpsc::UnboundedReceiver<Command>,
    app: AppHandle<State>,
    window: WindowHandle,
) {
    let (server, startup_error) = match MediaServer::start(options).await {
        Ok(server) => (Some(Arc::new(server)), None),
        Err(error) => {
            tracing::error!("can't start the server: {error:#}");
            (None, Some(format!("{error:#}")))
        }
    };
    let mut requests = server.as_ref().map(|server| server.pairing_requests());
    let mut timer = tokio::time::interval(Duration::from_secs(1));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            command = commands.recv() => {
                match command {
                    Some(Command::Shutdown(cleanup)) => {
                        shutdown(server.as_deref()).await;
                        if let Some(cleanup) = cleanup {
                            cleanup.finish();
                        }
                        return;
                    }
                    Some(Command::CheckUpdates) => {
                        let app = app.clone();
                        tokio::spawn(async move {
                            let result = check_updates().await.map_err(|error| format!("{error:#}"));
                            app.update(move |s, _| s.update_checked(result));
                        });
                    }
                    Some(command) => {
                        let reindex = matches!(command, Command::Reindex);
                        let result = execute(server.clone(), &data_dir, command).await;
                        let status = status(server.clone(), &data_dir, startup_error.as_deref()).await;
                        app.update(move |s, tx| {
                            s.pending = s.pending.saturating_sub(1);
                            s.set_status(status, tx);
                            match result {
                                Ok(()) if reindex => s.toast(crate::messages::footer_reindexing_toast(), false),
                                Err(error) => s.toast(format!("{error:#}"), true),
                                _ => {}
                            }
                        });
                    }
                    None => {
                        shutdown(server.as_deref()).await;
                        return;
                    }
                }
            }
            _ = timer.tick() => {
                let status = status(server.clone(), &data_dir, startup_error.as_deref()).await;
                app.update_if(move |s, tx| s.set_status(status, tx));
            }
            request = async {
                match &mut requests {
                    Some(requests) => requests.recv().await,
                    None => std::future::pending().await,
                }
            } => match request {
                Ok(request) => {
                    let event = PairingEvent {
                        pairing_id: request.pairing_id,
                        code: request.code,
                        client_name: request.client_name,
                        app: request.app,
                        platform: request.platform,
                        expires_in_secs: request.expires_in.as_secs(),
                    };
                    let shown = now_ms();
                    window.request_attention(Some(Attention::Critical));
                    app.update(move |s, _| s.add_pairing(event, shown));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => requests = None,
            }
        }
    }
}

async fn shutdown(server: Option<&MediaServer>) {
    if let Some(server) = server {
        server.shutdown().await;
    }
}

async fn status(
    server: Option<Arc<MediaServer>>,
    data_dir: &std::path::Path,
    startup_error: Option<&str>,
) -> Status {
    let data_dir = display_path(data_dir).display().to_string();
    let result = match server {
        Some(server) => server_view(server).await,
        None => Err(startup_error.unwrap_or_default().to_owned()),
    };
    match result {
        Ok(view) => Status {
            phase: StatusPhase::Running,
            error: None,
            data_dir,
            server: Some(view),
        },
        Err(error) => Status {
            phase: StatusPhase::Failed,
            error: Some(error),
            data_dir,
            server: None,
        },
    }
}

async fn execute(
    server: Option<Arc<MediaServer>>,
    data_dir: &std::path::Path,
    command: Command,
) -> Result<()> {
    if matches!(command, Command::OpenDataFolder) {
        let path = data_dir.to_owned();
        return tokio::task::spawn_blocking(move || reveal(&path)).await?;
    }
    let server = server.context(i18n::current().server_still_starting())?;
    if let Command::Pause(paused) = command {
        return server.set_paused(paused).await;
    }
    tokio::task::spawn_blocking(move || match command {
        Command::SetName(name) => {
            let name = name.trim();
            server.set_name((!name.is_empty()).then(|| name.to_owned()))
        }
        Command::Pairing(on) => server.set_auth_mode(if on {
            AuthMode::Pairing
        } else {
            AuthMode::None
        }),
        Command::KeepAwake(on) => server.set_keep_awake(on),
        Command::AddFolder(path) => server.library().add_shared_folder(&path, None).map(|_| ()),
        Command::RenameFolder(id, name) => {
            let name = name.trim();
            if name.is_empty() {
                bail!("{}", i18n::current().folder_needs_name());
            }
            server.library().rename_shared_folder(id, name)
        }
        Command::RemoveFolder(id) => server.library().remove_shared_folder(id),
        Command::Rescan(id) => {
            server.library().rescan(id);
            Ok(())
        }
        Command::OpenFolder(id) => {
            let settings = server.library().settings();
            let folder = settings
                .folder(id)
                .context(i18n::current().folder_not_shared())?;
            reveal(&folder.path)
        }
        Command::Reindex => server.library().reindex_everything(),
        Command::Revoke(id) => server.revoke_device(&id),
        Command::Pause(_)
        | Command::OpenDataFolder
        | Command::CheckUpdates
        | Command::Shutdown(_) => unreachable!(),
    })
    .await?
}

/// The signed release manifest is the same source used by the installed desktop app. Only its
/// version is read here; a source-built Rune app does not have an installer to update in place.
async fn check_updates() -> Result<Option<String>> {
    let manifest: serde_json::Value = reqwest::Client::builder()
        .user_agent(concat!("MiniMoon Media Server/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .build()?
        .get("https://github.com/milesegan/minimoon-media-server/releases/latest/download/latest.json")
        .send().await?
        .error_for_status()?
        .json().await?;
    let version = manifest["version"]
        .as_str()
        .context("missing release version")?;
    let latest = semver::Version::parse(version.trim_start_matches('v'))?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
    Ok((latest > current).then(|| latest.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use minimoon_media_server::library::LibraryOptions;
    use std::net::{IpAddr, Ipv4Addr};

    #[tokio::test]
    async fn native_commands_change_the_embedded_server_and_refresh_its_view() {
        let temp = tempfile::tempdir().unwrap();
        let data_dir = temp.path().join("data");
        let folder = temp.path().join("music");
        std::fs::create_dir(&folder).unwrap();
        let mut options = ServerOptions::new(LibraryOptions::new(&data_dir));
        options.port = 0;
        options.bind = IpAddr::V4(Ipv4Addr::LOCALHOST);
        options.advertise = false;
        let server = Arc::new(MediaServer::start(options).await.unwrap());
        let send = |command| execute(Some(server.clone()), &data_dir, command);

        send(Command::SetName(" Studio ".into())).await.unwrap();
        send(Command::Pairing(true)).await.unwrap();
        send(Command::AddFolder(folder)).await.unwrap();
        let view = server_view(server.clone()).await.unwrap();
        assert_eq!(view.name, "Studio");
        assert!(view.pairing);
        let id = view.folders[0].id.parse().unwrap();
        send(Command::RenameFolder(id, "Songs".into()))
            .await
            .unwrap();
        send(Command::Pause(true)).await.unwrap();
        let view = server_view(server.clone()).await.unwrap();
        assert_eq!(view.folders[0].name, "Songs");
        assert!(view.paused);
        assert!(view.address.is_none());

        send(Command::RemoveFolder(id)).await.unwrap();
        send(Command::Pause(false)).await.unwrap();
        let view = server_view(server.clone()).await.unwrap();
        assert!(view.folders.is_empty());
        assert!(!view.paused);
        assert!(view.address.is_some());
        server.shutdown().await;
    }
}
