//! Check for newer GitHub releases. The manual download is always available.
#[cfg(feature = "self-update")]
pub mod signed;

use crate::{i18n::current, ui::State};
use anyhow::{Context, Result};
use rune::AppHandle;
use semver::Version;
use std::time::Duration;

pub const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");

pub struct Offer {
    pub version: Version,
    pub phase: Phase,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Manual,
    #[cfg(feature = "self-update")]
    Ready,
    #[cfg(feature = "self-update")]
    Installing,
    #[cfg(feature = "self-update")]
    Installed,
}

impl Offer {
    pub fn busy(&self) -> bool {
        match self.phase {
            Phase::Manual => false,
            #[cfg(feature = "self-update")]
            Phase::Ready => false,
            #[cfg(feature = "self-update")]
            Phase::Installing | Phase::Installed => true,
        }
    }
}

async fn available() -> Result<Option<Offer>> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
        .redirect(reqwest::redirect::Policy::none())
        .build()?
        .head(RELEASES)
        .send()
        .await?
        .error_for_status()?;
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .context("missing release URL")?
        .to_str()?;
    let tag = location
        .rsplit_once("/releases/tag/v")
        .context("missing release version")?
        .1;
    let version = Version::parse(tag)?;
    if version <= Version::parse(env!("CARGO_PKG_VERSION"))? || !version.pre.is_empty() {
        return Ok(None);
    }
    let phase = Phase::Manual;
    #[cfg(feature = "self-update")]
    let phase = if signed::offered(&version).await {
        Phase::Ready
    } else {
        phase
    };
    Ok(Some(Offer { version, phase }))
}

pub fn check(ui: AppHandle<State>, manual: bool) {
    tokio::spawn(async move {
        let result = available().await;
        ui.update(move |s, tx| {
            s.checking = false;
            s.update = None;
            match result {
                Ok(Some(version)) => s.update = Some(version),
                Ok(None) if manual => s.message = Some(current().up_to_date().into()),
                Err(e) if manual => s.error = Some(current().check_updates_failed(&e)),
                _ => return,
            }
            tx.scroll_into_view("notice");
        });
    });
}
