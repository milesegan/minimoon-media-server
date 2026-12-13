use std::time::Duration;
#[cfg(target_os = "macos")]
use tauri::menu::{Menu, MenuItem, HELP_SUBMENU_ID};
use tauri::{AppHandle, Builder, Emitter, Manager, WebviewWindow, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::{oneshot, Mutex};

use minimoon_media_server_gui_types::UpdateProgressEvent;

use crate::i18n;

#[cfg(target_os = "macos")]
const CHECK_FOR_UPDATES: &str = "check-for-updates";
const UPDATE_PROGRESS_EVENT: &str = "update-progress";
/// When the server omits `Content-Length`, report progress every 256 KB.
const UNKNOWN_LENGTH_STEP: u64 = 256_000;

#[derive(Default)]
enum CheckPhase {
    #[default]
    Idle,
    Checking {
        manual: bool,
    },
    Prompting,
    Installing,
}

#[derive(Default)]
struct UpdateCheck {
    lock: Mutex<()>,
    phase: std::sync::Mutex<CheckPhase>,
}

struct ProgressGuard {
    window: WebviewWindow,
    emit_idle: bool,
}

impl ProgressGuard {
    fn new(window: WebviewWindow) -> Self {
        Self {
            window,
            emit_idle: true,
        }
    }

    fn clear_now(&mut self) {
        emit_progress(&self.window, UpdateProgressEvent::Idle);
        self.emit_idle = false;
    }
}

impl Drop for ProgressGuard {
    fn drop(&mut self) {
        if let Some(state) = self.window.try_state::<UpdateCheck>() {
            *state.phase.lock().unwrap_or_else(|e| e.into_inner()) = CheckPhase::Idle;
        }
        if self.emit_idle {
            emit_progress(&self.window, UpdateProgressEvent::Idle);
        }
    }
}

/// Accumulates downloaded bytes and throttles UI events to whole-percent steps (or 256 KB steps
/// when `Content-Length` is missing).
#[derive(Default)]
struct DownloadTracker {
    downloaded: u64,
    total: Option<u64>,
    last_step: Option<u64>,
}

impl DownloadTracker {
    fn record(
        &mut self,
        chunk_length: usize,
        content_length: Option<u64>,
    ) -> Option<(u64, Option<u64>)> {
        self.downloaded = self.downloaded.saturating_add(chunk_length as u64);
        let total = content_length.filter(|&len| len > 0).or(self.total);
        let step = match total {
            Some(total) => self
                .downloaded
                .saturating_mul(100)
                .div_euclid(total)
                .min(100),
            None => self.downloaded / UNKNOWN_LENGTH_STEP,
        };
        let changed = self.total != total || self.last_step != Some(step);
        self.total = total;
        if changed {
            self.last_step = Some(step);
            Some((self.downloaded, self.total))
        } else {
            None
        }
    }
}

fn emit_progress(window: &WebviewWindow, event: UpdateProgressEvent) {
    let _ = window.emit(UPDATE_PROGRESS_EVENT, event);
}

pub(super) fn configure(builder: Builder<Wry>) -> Builder<Wry> {
    if tauri::is_dev() {
        return builder;
    }
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(UpdateCheck::default());

    #[cfg(target_os = "macos")]
    let builder = builder
        .menu(|app| {
            let menu = Menu::default(app)?;
            if let Some(help) = menu
                .get(HELP_SUBMENU_ID)
                .and_then(|item| item.as_submenu().cloned())
            {
                help.prepend(&MenuItem::with_id(
                    app,
                    CHECK_FOR_UPDATES,
                    i18n::current().check_for_updates(),
                    true,
                    None::<&str>,
                )?)?;
            }
            Ok(menu)
        })
        .on_menu_event(|app, event| {
            if event.id() == CHECK_FOR_UPDATES {
                check(app, true);
            }
        });

    builder
}

pub(super) fn check(app: &AppHandle, manual: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let Some(state) = window.try_state::<UpdateCheck>() else {
            return;
        };
        let Ok(_guard) = state.lock.try_lock() else {
            // If the silent startup check is still in flight when the user asks to check, promote
            // it to manual under the phase lock so Checking can never be emitted after Idle.
            if manual {
                let mut phase = state.phase.lock().unwrap_or_else(|e| e.into_inner());
                if let CheckPhase::Checking { manual: active } = &mut *phase {
                    if !*active {
                        *active = true;
                        emit_progress(&window, UpdateProgressEvent::Checking);
                    }
                }
            }
            return;
        };

        let mut progress = ProgressGuard::new(window.clone());
        {
            let mut phase = state.phase.lock().unwrap_or_else(|e| e.into_inner());
            *phase = CheckPhase::Checking { manual };
            if manual {
                emit_progress(&window, UpdateProgressEvent::Checking);
            }
        }

        let result = async {
            window
                .updater_builder()
                .timeout(Duration::from_secs(30))
                .build()?
                .check()
                .await
        }
        .await;

        // Transition phase and clear the checking indicator under the same lock as promotion so a
        // late menu click cannot emit Checking after we've already finished.
        let manual = {
            let mut phase = state.phase.lock().unwrap_or_else(|e| e.into_inner());
            let was_manual = matches!(*phase, CheckPhase::Checking { manual: true });
            *phase = match &result {
                Ok(Some(_)) => CheckPhase::Prompting,
                _ => CheckPhase::Idle,
            };
            if was_manual {
                emit_progress(&window, UpdateProgressEvent::Idle);
            }
            was_manual
        };
        let locale = i18n::current();
        let update = match result {
            Ok(Some(update)) => update,
            Ok(None) => {
                progress.emit_idle = false;
                if manual {
                    show_status(&window, locale.up_to_date(), MessageDialogKind::Info);
                }
                return;
            }
            Err(error) => {
                tracing::warn!(%error, "couldn't check for updates");
                progress.emit_idle = false;
                if manual {
                    show_status(
                        &window,
                        locale.check_updates_failed(&error),
                        MessageDialogKind::Error,
                    );
                }
                return;
            }
        };

        let (answer, confirmed) = oneshot::channel();
        window
            .dialog()
            .message(locale.update_available_message(&update.version))
            .parent(&window)
            .title(locale.update_title())
            .buttons(MessageDialogButtons::OkCancelCustom(
                locale.install_and_restart().into(),
                locale.later().into(),
            ))
            .show(move |install| {
                let _ = answer.send(install);
            });

        if confirmed.await != Ok(true) {
            return;
        }

        *state.phase.lock().unwrap_or_else(|e| e.into_inner()) = CheckPhase::Installing;
        let version = update.version.clone();
        emit_progress(
            &window,
            UpdateProgressEvent::Downloading {
                version: version.clone(),
                downloaded: 0,
                total: None,
            },
        );

        let mut tracker = DownloadTracker::default();
        let chunk_window = window.clone();
        let chunk_version = version.clone();
        let finish_window = window.clone();
        let finish_version = version;
        if let Err(error) = update
            .download_and_install(
                move |chunk_length, content_length| {
                    if let Some((downloaded, total)) = tracker.record(chunk_length, content_length)
                    {
                        emit_progress(
                            &chunk_window,
                            UpdateProgressEvent::Downloading {
                                version: chunk_version.clone(),
                                downloaded,
                                total,
                            },
                        );
                    }
                },
                move || {
                    emit_progress(
                        &finish_window,
                        UpdateProgressEvent::Installing {
                            version: finish_version,
                        },
                    );
                },
            )
            .await
        {
            tracing::warn!(%error, "couldn't install update");
            progress.clear_now();
            show_status(
                &window,
                locale.install_update_failed(&error),
                MessageDialogKind::Error,
            );
            return;
        }
        // Leave the "Installing…" indicator visible while the app restarts.
        progress.emit_idle = false;
        window.app_handle().request_restart();
    });
}

fn show_status(window: &WebviewWindow, message: impl Into<String>, kind: MessageDialogKind) {
    window
        .dialog()
        .message(message)
        .parent(window)
        .title(i18n::current().update_title())
        .kind(kind)
        .show(|_| {});
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttles_sized_downloads_to_whole_percentages() {
        let mut tracker = DownloadTracker::default();
        assert_eq!(tracker.record(50, Some(10_000)), Some((50, Some(10_000))));
        // Still 0%, so suppressed.
        assert_eq!(tracker.record(40, Some(10_000)), None);
        // Crosses 1%.
        assert_eq!(tracker.record(20, Some(10_000)), Some((110, Some(10_000))));
        // Reaches 100% and caps there even if extra bytes arrive.
        assert_eq!(
            tracker.record(9_890, Some(10_000)),
            Some((10_000, Some(10_000)))
        );
        assert_eq!(tracker.record(100, Some(10_000)), None);
    }

    #[test]
    fn throttles_unknown_length_downloads_by_chunk_step() {
        let mut tracker = DownloadTracker::default();
        assert_eq!(tracker.record(10_000, None), Some((10_000, None)));
        assert_eq!(tracker.record(10_000, Some(0)), None);
        assert_eq!(
            tracker.record(UNKNOWN_LENGTH_STEP as usize, None),
            Some((20_000 + UNKNOWN_LENGTH_STEP, None))
        );
    }
}
