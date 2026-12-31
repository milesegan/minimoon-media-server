//! Opt-in updater for publisher-signed GitHub release archives.
use super::*;
use anyhow::ensure;
use base64::{engine::general_purpose::STANDARD, Engine};
use self_update::{
    backends::github::{Update, UpdateBuilder},
    VerifyingKey,
};

/// The app's folder in an archive. Copies from before the rename to Ollumo look for this name and
/// for [`asset`]'s, so both stay. The installed app keeps whatever folder it's in.
#[cfg(target_os = "macos")]
const ARCHIVED_APP: &str = "MiniMoon Media Server.app";

fn public_key() -> Option<VerifyingKey> {
    STANDARD
        .decode(option_env!("MINIMOON_UPDATE_PUBLIC_KEY")?.trim())
        .ok()?
        .try_into()
        .ok()
}

fn asset(version: &Version) -> String {
    let platform = self_update::get_target();
    format!("MiniMoon-Media-Server-{version}-{platform}.tar.gz")
}

pub async fn offered(version: &Version) -> bool {
    if public_key().is_none() || cfg!(debug_assertions) {
        return false;
    }
    // Releases without an update archive still have a manual installer.
    let url = format!(
        "{}/releases/download/v{version}/{}",
        env!("CARGO_PKG_REPOSITORY"),
        asset(version)
    );
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return false;
    };
    client
        .head(url)
        .send()
        .await
        .is_ok_and(|r| r.status().is_success() || r.status().is_redirection())
}

fn builder(version: &Version, key: VerifyingKey) -> Result<UpdateBuilder> {
    ensure!(
        *version > Version::parse(env!("CARGO_PKG_VERSION"))? && version.pre.is_empty(),
        "Expected a newer stable release"
    );
    let archive = asset(version);
    let mut update = Update::configure();
    update
        .repo_owner("milesegan")
        .repo_name("ollumo-media-server")
        .current_version(env!("CARGO_PKG_VERSION"))
        .release_tag(format!("v{version}"))
        .bin_name(env!("CARGO_BIN_NAME"))
        // self_update authenticates the exact archive filename as signature context.
        .asset_matcher(move |assets| assets.iter().find(|a| a.name() == archive).cloned())
        .verifying_keys([key])
        .check_install_path_writable(true)
        .timeout(Duration::from_secs(180))
        .max_download_size(256 * 1024 * 1024)
        .show_output(false)
        .no_confirm(true);
    #[cfg(target_os = "macos")]
    update.bundle_path_in_archive(ARCHIVED_APP);
    #[cfg(not(target_os = "macos"))]
    update.bin_path_in_archive(format!(
        "{}{}",
        env!("CARGO_BIN_NAME"),
        std::env::consts::EXE_SUFFIX
    ));
    #[cfg(target_os = "macos")]
    update.verify_binary(|bundle| {
        let status = std::process::Command::new("/usr/bin/codesign")
            .args([
                "--verify",
                "--deep",
                "--strict",
                "-R=identifier \"com.plastaq.minimoon-media-server\"",
            ])
            .arg(bundle)
            .status()?;
        if !status.success() {
            return Err(self_update::Error::verification_rejected(
                "Invalid app signature",
            ));
        }
        Ok(())
    });
    Ok(update)
}

fn install(version: &Version) -> Result<()> {
    let update = builder(
        version,
        public_key().context("Missing update verification key")?,
    )?;
    ensure!(
        update.build()?.update()?.is_updated(),
        "Update was not installed"
    );
    #[cfg(windows)]
    if let Err(e) = record_windows_version(version) {
        // The executable was already replaced. A stale Settings entry is not an install failure.
        eprintln!("Could not refresh the installed version: {e}");
    }
    Ok(())
}

// The installer keeps this key under the app's first name. NSIS uses the current user's 32-bit registry view. Leave portable copies alone.
#[cfg(windows)]
fn record_windows_version(version: &Version) -> std::io::Result<()> {
    use winreg::{
        enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_32KEY},
        RegKey,
    };
    let uninstall = std::env::current_exe()?.with_file_name("Uninstall.exe");
    if !uninstall.is_file() {
        return Ok(());
    }
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MiniMoon Media Server",
        KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_32KEY,
    )?;
    let registered: String = key.get_value("UninstallString")?;
    if std::path::Path::new(registered.trim_matches('"')).canonicalize()?
        == uninstall.canonicalize()?
    {
        key.set_value("DisplayVersion", &version.to_string())?;
    }
    Ok(())
}

pub fn start(ui: AppHandle<State>, version: Version) {
    tokio::spawn(async move {
        let result = tokio::task::spawn_blocking(move || install(&version))
            .await
            .map_err(anyhow::Error::from)
            .and_then(|r| r);
        ui.update(move |s, _| {
            if let Some(offer) = &mut s.update {
                offer.phase = match result {
                    Ok(()) => Phase::Installed,
                    Err(e) => {
                        s.error = Some(current().install_failed(&e));
                        Phase::Ready
                    }
                };
            }
        });
    });
}

#[cfg(test)]
mod tests;
