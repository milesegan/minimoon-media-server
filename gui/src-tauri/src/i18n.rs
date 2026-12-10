//! Native UI localization for the desktop shell (dialogs, menu items and backend errors).
//!
//! Matches the same languages supported by the webview (`en`, `de`, `es`, `fr`, `ja`) and
//! resolves the active language from the OS's preferred language list.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    De,
    Es,
    Fr,
    Ja,
}

static CURRENT: OnceLock<Locale> = OnceLock::new();

/// The app's active locale, resolved once from the OS preferred languages.
pub fn current() -> Locale {
    *CURRENT.get_or_init(|| resolve_locale(&preferred_languages()))
}

/// JavaScript snippet injected before page scripts so the webview uses the same OS / per-app
/// preferred language list as the native shell (e.g. macOS per-app settings and `-AppleLanguages`).
pub fn webview_init_script() -> String {
    init_script_for(&preferred_languages())
}

fn init_script_for<S: AsRef<str>>(languages: &[S]) -> String {
    let mut out = String::from("window.__MINIMOON_LANGUAGES__=[");
    for (index, lang) in languages.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push('"');
        for ch in lang.as_ref().chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                '<' => out.push_str("\\u003c"),
                '>' => out.push_str("\\u003e"),
                '\u{2028}' => out.push_str("\\u2028"),
                '\u{2029}' => out.push_str("\\u2029"),
                c if c.is_control() => {
                    use std::fmt::Write;
                    let _ = write!(out, "\\u{:04x}", c as u32);
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }
    out.push_str("];");
    out
}

/// Picks the first supported language from a list of BCP 47 or POSIX locale tags.
pub fn resolve_locale<S: AsRef<str>>(tags: &[S]) -> Locale {
    for tag in tags {
        let primary = tag
            .as_ref()
            .trim()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => return Locale::En,
            "de" => return Locale::De,
            "es" => return Locale::Es,
            "fr" => return Locale::Fr,
            "ja" => return Locale::Ja,
            _ => {}
        }
    }
    Locale::En
}

#[cfg(target_os = "macos")]
fn preferred_languages() -> Vec<String> {
    use core_foundation::array::{CFArray, CFArrayRef};
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFLocaleCopyPreferredLanguages() -> CFArrayRef;
    }

    // SAFETY: CFLocaleCopyPreferredLanguages returns a newly created CFArray of CFStrings
    // (or null on failure), honoring per-app AppleLanguages and system settings.
    let raw = unsafe { CFLocaleCopyPreferredLanguages() };
    if raw.is_null() {
        return Vec::new();
    }
    // SAFETY: raw is non-null and follows the Core Foundation Create Rule.
    let array: CFArray<CFString> = unsafe { CFArray::wrap_under_create_rule(raw) };
    array.iter().map(|lang| lang.to_string()).collect()
}

#[cfg(target_os = "windows")]
fn preferred_languages() -> Vec<String> {
    const MUI_LANGUAGE_NAME: u32 = 0x8;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserPreferredUILanguages(
            dw_flags: u32,
            pul_num_languages: *mut u32,
            pwsz_languages_buffer: *mut u16,
            pcch_languages_buffer: *mut u32,
        ) -> i32;
    }

    let mut count = 0u32;
    let mut len = 0u32;
    // SAFETY: Passing null buffer queries the required length.
    let ok = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut len,
        )
    };
    if ok == 0 || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: buf has space for `len` UTF-16 code units.
    let ok = unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len)
    };
    if ok == 0 {
        return Vec::new();
    }
    buf.split(|&ch| ch == 0)
        .filter(|slice| !slice.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn preferred_languages() -> Vec<String> {
    let mut tags = Vec::new();
    if let Ok(language) = std::env::var("LANGUAGE") {
        tags.extend(
            language
                .split(':')
                .filter(|s| !s.is_empty())
                .map(String::from),
        );
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() {
                tags.push(val);
            }
        }
    }
    tags
}

// MARK: Messages

impl Locale {
    pub fn server_still_starting(self) -> &'static str {
        match self {
            Self::En => "The server is still starting.",
            Self::De => "Der Server wird noch gestartet.",
            Self::Es => "El servidor todavía se está iniciando.",
            Self::Fr => "Le serveur est encore en cours de démarrage.",
            Self::Ja => "サーバは起動中です。",
        }
    }

    pub fn choose_folder_to_share(self) -> &'static str {
        match self {
            Self::En => "Choose a Folder to Share",
            Self::De => "Ordner zur Freigabe auswählen",
            Self::Es => "Elegir una carpeta para compartir",
            Self::Fr => "Choisir un dossier à partager",
            Self::Ja => "共有するフォルダを選択",
        }
    }

    pub fn cant_share_location(self) -> &'static str {
        match self {
            Self::En => "That location can't be shared.",
            Self::De => "Dieser Speicherort kann nicht freigegeben werden.",
            Self::Es => "No se puede compartir esa ubicación.",
            Self::Fr => "Impossible de partager cet emplacement.",
            Self::Ja => "その場所は共有できません。",
        }
    }

    pub fn folder_needs_name(self) -> &'static str {
        match self {
            Self::En => "A folder must have a name.",
            Self::De => "Ein Ordner benötigt einen Namen.",
            Self::Es => "La carpeta debe tener un nombre.",
            Self::Fr => "Un dossier doit avoir un nom.",
            Self::Ja => "フォルダ名を入力してください。",
        }
    }

    pub fn folder_not_shared(self) -> &'static str {
        match self {
            Self::En => "That folder isn't shared.",
            Self::De => "Dieser Ordner ist nicht freigegeben.",
            Self::Es => "Esa carpeta no está compartida.",
            Self::Fr => "Ce dossier n’est pas partagé.",
            Self::Ja => "そのフォルダは共有されていません。",
        }
    }

    pub fn stop_sharing_title(self) -> &'static str {
        match self {
            Self::En => "Stop Sharing?",
            Self::De => "Freigabe beenden?",
            Self::Es => "¿Dejar de compartir?",
            Self::Fr => "Arrêter le partage\u{00a0}?",
            Self::Ja => "共有を停止しますか？",
        }
    }

    pub fn stop_sharing_message(self, name: &str) -> String {
        match self {
            Self::En => format!(
                "Devices will no longer see “{name}”. Your files won't be deleted or changed."
            ),
            Self::De => format!(
                "Geräte sehen „{name}“ dann nicht mehr. Ihre Dateien werden weder gelöscht noch verändert."
            ),
            Self::Es => format!(
                "Los dispositivos dejarán de ver «{name}». Tus archivos no se eliminarán ni se modificarán."
            ),
            Self::Fr => format!(
                "Les appareils ne verront plus «\u{00a0}{name}\u{00a0}». Vos fichiers ne seront ni supprimés ni modifiés."
            ),
            Self::Ja => format!(
                "デバイスから「{name}」が見えなくなります。ファイルが削除されたり変更されたりすることはありません。"
            ),
        }
    }

    pub fn stop_sharing_ok(self) -> &'static str {
        match self {
            Self::En => "Stop Sharing",
            Self::De => "Freigabe beenden",
            Self::Es => "Dejar de compartir",
            Self::Fr => "Arrêter le partage",
            Self::Ja => "共有を停止",
        }
    }

    pub fn cancel(self) -> &'static str {
        match self {
            Self::En => "Cancel",
            Self::De => "Abbrechen",
            Self::Es => "Cancelar",
            Self::Fr => "Annuler",
            Self::Ja => "キャンセル",
        }
    }

    pub fn cant_run_opener(self, opener: &str) -> String {
        match self {
            Self::En => format!("Couldn't run {opener}."),
            Self::De => format!("{opener} konnte nicht ausgeführt werden."),
            Self::Es => format!("No se pudo ejecutar {opener}."),
            Self::Fr => format!("Impossible d’exécuter {opener}."),
            Self::Ja => format!("{opener}を実行できませんでした。"),
        }
    }

    pub fn cant_open_path(self, path: &str) -> String {
        match self {
            Self::En => format!("Couldn't open {path}."),
            Self::De => format!("{path} konnte nicht geöffnet werden."),
            Self::Es => format!("No se pudo abrir {path}."),
            Self::Fr => format!("Impossible d’ouvrir {path}."),
            Self::Ja => format!("{path}を開けませんでした。"),
        }
    }

    pub fn device_not_paired(self) -> &'static str {
        match self {
            Self::En => "That device isn't paired.",
            Self::De => "Dieses Gerät ist nicht gekoppelt.",
            Self::Es => "Ese dispositivo no está enlazado.",
            Self::Fr => "Cet appareil n’est pas jumelé.",
            Self::Ja => "そのデバイスはペアリングされていません。",
        }
    }

    pub fn revoke_device_title(self) -> &'static str {
        match self {
            Self::En => "Revoke Access?",
            Self::De => "Zugriff widerrufen?",
            Self::Es => "¿Revocar acceso?",
            Self::Fr => "Révoquer l’accès\u{00a0}?",
            Self::Ja => "アクセスを取り消しますか？",
        }
    }

    pub fn revoke_device_message(self, name: &str) -> String {
        match self {
            Self::En => format!("“{name}” will need a new pairing code to connect again."),
            Self::De => {
                format!("„{name}“ benötigt einen neuen Kopplungscode, um sich erneut zu verbinden.")
            }
            Self::Es => {
                format!("«{name}» necesitará un nuevo código de enlace para volver a conectarse.")
            }
            Self::Fr => format!(
                "«\u{00a0}{name}\u{00a0}» aura besoin d’un nouveau code de jumelage pour se reconnecter."
            ),
            Self::Ja => {
                format!("「{name}」を再接続するには新しいペアリングコードが必要になります。")
            }
        }
    }

    pub fn revoke_ok(self) -> &'static str {
        match self {
            Self::En => "Revoke",
            Self::De => "Widerrufen",
            Self::Es => "Revocar",
            Self::Fr => "Révoquer",
            Self::Ja => "取り消す",
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn update_title(self) -> &'static str {
        match self {
            Self::En => "MiniMoon Media Server Update",
            Self::De => "MiniMoon Media Server-Update",
            Self::Es => "Actualización de MiniMoon Media Server",
            Self::Fr => "Mise à jour de MiniMoon Media Server",
            Self::Ja => "MiniMoon Media Serverのアップデート",
        }
    }

    #[cfg(target_os = "macos")]
    pub fn check_for_updates(self) -> &'static str {
        match self {
            Self::En => "Check for Updates…",
            Self::De => "Nach Updates suchen …",
            Self::Es => "Buscar actualizaciones…",
            Self::Fr => "Rechercher des mises à jour…",
            Self::Ja => "アップデートを確認…",
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn up_to_date(self) -> &'static str {
        match self {
            Self::En => "MiniMoon Media Server is up to date.",
            Self::De => "MiniMoon Media Server ist auf dem neuesten Stand.",
            Self::Es => "MiniMoon Media Server está actualizado.",
            Self::Fr => "MiniMoon Media Server est à jour.",
            Self::Ja => "MiniMoon Media Serverは最新です。",
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn check_updates_failed(self, error: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Couldn't check for updates.\n\n{error}"),
            Self::De => format!("Nach Updates konnte nicht gesucht werden.\n\n{error}"),
            Self::Es => format!("No se pudieron buscar actualizaciones.\n\n{error}"),
            Self::Fr => format!("Impossible de rechercher des mises à jour.\n\n{error}"),
            Self::Ja => format!("アップデートを確認できませんでした。\n\n{error}"),
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn update_available_message(self, version: &str) -> String {
        match self {
            Self::En => format!(
                "Version {version} is available. It will download in the background, then restart the server. Any active streams will be interrupted."
            ),
            Self::De => format!(
                "Version {version} ist verfügbar. Sie wird im Hintergrund heruntergeladen, danach wird der Server neu gestartet. Laufende Streams werden dabei unterbrochen."
            ),
            Self::Es => format!(
                "La versión {version} está disponible. Se descargará en segundo plano y luego se reiniciará el servidor. Las reproducciones activas se interrumpirán."
            ),
            Self::Fr => format!(
                "La version {version} est disponible. Elle sera téléchargée en arrière-plan, puis le serveur redémarrera. Les lectures en cours seront interrompues."
            ),
            Self::Ja => format!(
                "バージョン{version}が利用可能です。バックグラウンドでダウンロードした後、サーバを再起動します。再生中のストリームは中断されます。"
            ),
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn install_and_restart(self) -> &'static str {
        match self {
            Self::En => "Install and Restart",
            Self::De => "Installieren und neu starten",
            Self::Es => "Instalar y reiniciar",
            Self::Fr => "Installer et redémarrer",
            Self::Ja => "インストールして再起動",
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn later(self) -> &'static str {
        match self {
            Self::En => "Later",
            Self::De => "Später",
            Self::Es => "Más tarde",
            Self::Fr => "Plus tard",
            Self::Ja => "あとで",
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn install_update_failed(self, error: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Couldn't install the update.\n\n{error}"),
            Self::De => format!("Das Update konnte nicht installiert werden.\n\n{error}"),
            Self::Es => format!("No se pudo instalar la actualización.\n\n{error}"),
            Self::Fr => format!("Impossible d’installer la mise à jour.\n\n{error}"),
            Self::Ja => format!("アップデートをインストールできませんでした。\n\n{error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_regional_and_posix_locale_tags() {
        assert_eq!(resolve_locale(&["de-AT", "en-US"]), Locale::De);
        assert_eq!(resolve_locale(&["es_MX.UTF-8"]), Locale::Es);
        assert_eq!(resolve_locale(&["fr-CA"]), Locale::Fr);
        assert_eq!(resolve_locale(&["ja-JP"]), Locale::Ja);
        assert_eq!(resolve_locale(&["en-GB"]), Locale::En);
    }

    #[test]
    fn skips_unsupported_languages_and_falls_back_to_english() {
        assert_eq!(resolve_locale(&["pt-BR", "fr-FR", "en-US"]), Locale::Fr);
        assert_eq!(resolve_locale(&["zh-Hans", "ko-KR"]), Locale::En);
        assert_eq!(resolve_locale::<&str>(&[]), Locale::En);
        assert_eq!(resolve_locale(&["C", "POSIX"]), Locale::En);
    }

    #[test]
    fn formats_safe_webview_init_script() {
        assert_eq!(
            init_script_for(&["de-AT", "en-US"]),
            r#"window.__MINIMOON_LANGUAGES__=["de-AT","en-US"];"#
        );
        assert_eq!(
            init_script_for(&[r#"a"b\c<script>"#]),
            r#"window.__MINIMOON_LANGUAGES__=["a\"b\\c\u003cscript\u003e"];"#
        );
    }
}
