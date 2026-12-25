//! Check the release tag, leaving downloads and installation to the user.
use crate::{i18n::current, ui::State};
use anyhow::{Context, Result};
use rune::AppHandle;
use semver::Version;
use std::time::Duration;

pub const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");

async fn available() -> Result<Option<Version>> {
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
    Ok((version > Version::parse(env!("CARGO_PKG_VERSION"))?).then_some(version))
}

pub fn check(ui: AppHandle<State>, manual: bool) {
    tokio::spawn(async move {
        let result = available().await;
        ui.update(move |s, tx| {
            s.checking = false;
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
