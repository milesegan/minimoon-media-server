//! Server snapshots and filesystem integration shared by desktop frontends.
use crate::{
    i18n, DeviceView, FolderActivity, FolderIssue, FolderView, ServerView, UnavailableReason,
};
use anyhow::{bail, Context, Result};
use minimoon_media_server::library::{IndexActivity, SharedFolderStatus, NOT_INDEXED_YET};
use minimoon_media_server::network::preferred_bind_ip;
use minimoon_media_server::settings::{default_server_name, AuthMode, PairedDevice};
use minimoon_media_server::volume::Unavailable;
use minimoon_media_server::MediaServer;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn unavailable_reason(
    unavailable: Option<Unavailable>,
    fallback: Option<&str>,
) -> Option<UnavailableReason> {
    if let Some(reason) = unavailable {
        return Some(match reason {
            Unavailable::Missing => UnavailableReason::Missing,
            Unavailable::Unreadable(error) => UnavailableReason::Unreadable { error },
            Unavailable::WrongVolume { expected, found } => {
                UnavailableReason::WrongVolume { expected, found }
            }
        });
    }
    fallback
        .filter(|reason| *reason != NOT_INDEXED_YET)
        .map(|message| UnavailableReason::Other {
            message: message.to_string(),
        })
}

fn folder_view(folder: SharedFolderStatus) -> FolderView {
    let issue = (!folder.available).then(|| {
        let reason = unavailable_reason(folder.unavailable, folder.unavailable_reason.as_deref());
        match (folder.indexed, reason) {
            (false, None) => FolderIssue::NotIndexed,
            (false, Some(reason)) => FolderIssue::NotShared { reason },
            (true, reason) => FolderIssue::Offline { reason },
        }
    });
    let (activity, progress) = match folder.activity {
        IndexActivity::Reading { done, total } => (
            Some(if folder.indexed {
                FolderActivity::ReadingNewFiles
            } else {
                FolderActivity::Indexing
            }),
            Some((done, total)),
        ),
        IndexActivity::Listing => (
            Some(if folder.indexed {
                FolderActivity::CheckingForChanges
            } else {
                FolderActivity::ListingFiles
            }),
            None,
        ),
        IndexActivity::Idle if folder.outdated > 0 => {
            let total = folder.outdated_total.max(folder.outdated);
            (
                Some(FolderActivity::UpdatingMetadata),
                Some((total - folder.outdated, total)),
            )
        }
        IndexActivity::Idle => (None, None),
    };
    let display = display_path(&folder.path);
    FolderView {
        id: folder.id.to_string(),
        name: folder.name,
        path: display.display().to_string(),
        removable: folder.removable,
        shared: folder.available,
        issue,
        activity,
        progress,
        files: folder.files,
        unreadable: folder.unreadable,
        scan_errors: folder
            .scan_errors
            .iter()
            .map(|error| format!("{}: {}", display.join(&error.path).display(), error.message))
            .collect(),
    }
}

fn device_view(device: PairedDevice) -> DeviceView {
    DeviceView {
        client_id: device.client_id,
        client_name: device.client_name,
        app: device.app,
        platform: device.platform,
        paired_at: device.paired_at,
    }
}

/// Gather a consistent view without doing library reads on an async or UI thread.
pub async fn server_view(server: Arc<MediaServer>) -> Result<ServerView, String> {
    let paused = server.is_paused().await;
    let address = server.local_addr().await.map(|address| {
        let ip = if address.ip().is_unspecified() {
            preferred_bind_ip()
                .map(|ip| ip.to_string())
                .unwrap_or_else(|_| "localhost".into())
        } else {
            address.ip().to_string()
        };
        format!("http://{ip}:{}", address.port())
    });
    let view = tokio::task::spawn_blocking(move || {
        let settings = server.library().settings();
        ServerView {
            name: settings.display_name(),
            custom_name: settings.name.clone(),
            host_name: default_server_name(),
            pairing: settings.auth == AuthMode::Pairing,
            keep_awake: settings.keep_awake,
            paused,
            address,
            downloads: server.active_downloads(),
            folders: server
                .library()
                .shared_folders()
                .into_iter()
                .map(folder_view)
                .collect(),
            // From the settings already copied, like `MediaServer::paired_devices`.
            devices: settings
                .pairing
                .devices
                .into_iter()
                .filter(|device| !device.revoked)
                .map(device_view)
                .collect(),
        }
    })
    .await
    .map_err(|error| error.to_string())?;
    Ok(view)
}

/// Strips Windows verbatim path prefixes (`\\?\` / `\\?\UNC\`) that `canonicalize` adds,
/// which look unfamiliar in the UI and confuse `explorer.exe`.
pub fn display_path(path: &Path) -> PathBuf {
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
pub fn reveal(path: &Path) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use super::*;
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
