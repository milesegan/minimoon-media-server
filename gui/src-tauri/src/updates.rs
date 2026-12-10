use std::time::Duration;
#[cfg(target_os = "macos")]
use tauri::menu::{Menu, MenuItem, HELP_SUBMENU_ID};
use tauri::{AppHandle, Builder, Manager, WebviewWindow, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::{oneshot, Mutex};

use crate::i18n;

#[cfg(target_os = "macos")]
const CHECK_FOR_UPDATES: &str = "check-for-updates";

#[derive(Default)]
struct UpdateCheck(Mutex<()>);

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
        let Ok(_guard) = state.0.try_lock() else {
            return;
        };

        let result = async {
            window
                .updater_builder()
                .timeout(Duration::from_secs(30))
                .build()?
                .check()
                .await
        }
        .await;

        let locale = i18n::current();
        let update = match result {
            Ok(Some(update)) => update,
            Ok(None) => {
                if manual {
                    show_status(&window, locale.up_to_date(), MessageDialogKind::Info);
                }
                return;
            }
            Err(error) => {
                tracing::warn!(%error, "couldn't check for updates");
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
        if let Err(error) = update.download_and_install(|_, _| {}, || {}).await {
            tracing::warn!(%error, "couldn't install update");
            show_status(
                &window,
                locale.install_update_failed(&error),
                MessageDialogKind::Error,
            );
            return;
        }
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
