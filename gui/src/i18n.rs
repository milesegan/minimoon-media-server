//! Desktop strings and OS language selection.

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
    pub fn folder_needs_name(self) -> &'static str {
        match self {
            Self::En => "A folder must have a name.",
            Self::De => "Ein Ordner benötigt einen Namen.",
            Self::Es => "La carpeta debe tener un nombre.",
            Self::Fr => "Un dossier doit avoir un nom.",
            Self::Ja => "フォルダ名を入力してください。",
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

    pub fn starting(self) -> &'static str {
        match self {
            Self::En => "Starting…",
            Self::De => "Wird gestartet …",
            Self::Es => "Iniciando…",
            Self::Fr => "Démarrage…",
            Self::Ja => "起動中…",
        }
    }
    pub fn failed(self) -> &'static str {
        match self {
            Self::En => "Not running",
            Self::De => "Nicht aktiv",
            Self::Es => "No está en ejecución",
            Self::Fr => "Arrêté",
            Self::Ja => "停止中",
        }
    }
    pub fn paused(self) -> &'static str {
        match self {
            Self::En => "Paused",
            Self::De => "Pausiert",
            Self::Es => "En pausa",
            Self::Fr => "En pause",
            Self::Ja => "一時停止中",
        }
    }
    pub fn sharing(self) -> &'static str {
        match self {
            Self::En => "Sharing on this network",
            Self::De => "In diesem Netzwerk freigegeben",
            Self::Es => "Compartiendo en esta red",
            Self::Fr => "Partage actif sur ce réseau",
            Self::Ja => "このネットワークで共有中",
        }
    }
    pub fn pause_sharing(self) -> &'static str {
        match self {
            Self::En => "Pause Sharing",
            Self::De => "Freigabe pausieren",
            Self::Es => "Pausar uso compartido",
            Self::Fr => "Suspendre le partage",
            Self::Ja => "共有を一時停止",
        }
    }
    pub fn resume_sharing(self) -> &'static str {
        match self {
            Self::En => "Resume Sharing",
            Self::De => "Freigabe fortsetzen",
            Self::Es => "Reanudar uso compartido",
            Self::Fr => "Reprendre le partage",
            Self::Ja => "共有を再開",
        }
    }
    pub fn address(self) -> &'static str {
        match self {
            Self::En => "Address",
            Self::De => "Adresse",
            Self::Es => "Dirección",
            Self::Fr => "Adresse",
            Self::Ja => "アドレス",
        }
    }
    pub fn playing_now(self) -> &'static str {
        match self {
            Self::En => "Playing now",
            Self::De => "Aktuelle Wiedergabe",
            Self::Es => "Reproduciendo ahora",
            Self::Fr => "Lecture en cours",
            Self::Ja => "再生中",
        }
    }
    pub fn library(self) -> &'static str {
        match self {
            Self::En => "Library",
            Self::De => "Mediathek",
            Self::Es => "Biblioteca",
            Self::Fr => "Bibliothèque",
            Self::Ja => "ライブラリ",
        }
    }
    pub fn nothing(self) -> &'static str {
        match self {
            Self::En => "Nothing",
            Self::De => "Nichts",
            Self::Es => "Nada",
            Self::Fr => "Aucune",
            Self::Ja => "なし",
        }
    }
    pub fn nothing_shared(self) -> &'static str {
        match self {
            Self::En => "Nothing shared",
            Self::De => "Nichts freigegeben",
            Self::Es => "Nada compartido",
            Self::Fr => "Aucun partage",
            Self::Ja => "共有なし",
        }
    }
    pub fn off_while_paused(self) -> &'static str {
        match self {
            Self::En => "Off while paused",
            Self::De => "Bei Pause aus",
            Self::Es => "Desactivada en pausa",
            Self::Fr => "Désactivée en pause",
            Self::Ja => "一時停止中はオフ",
        }
    }
    pub fn not_available(self) -> &'static str {
        match self {
            Self::En => "Not available",
            Self::De => "Nicht verfügbar",
            Self::Es => "No disponible",
            Self::Fr => "Indisponible",
            Self::Ja => "利用不可",
        }
    }
    pub fn copy_address_title(self) -> &'static str {
        match self {
            Self::En => "Copy server address",
            Self::De => "Serveradresse kopieren",
            Self::Es => "Copiar la dirección del servidor",
            Self::Fr => "Copier l’adresse du serveur",
            Self::Ja => "サーバアドレスをコピー",
        }
    }
    pub fn paused_detail(self) -> &'static str {
        match self {
Self::En=>"Devices can't browse or play your media until you resume sharing.",
Self::De=>"Geräte können Ihre Medien erst wieder durchsuchen oder wiedergeben, wenn Sie die Freigabe fortsetzen.",
Self::Es=>"Los dispositivos no pueden explorar ni reproducir tu contenido hasta que reanudes el uso compartido.",
Self::Fr=>"Les appareils ne peuvent ni parcourir ni lire vos médias tant que vous ne reprenez pas le partage.",
Self::Ja=>"共有を再開するまで、デバイスからはメディアの閲覧も再生もできません。",
}
    }
    pub fn dismiss(self) -> &'static str {
        match self {
            Self::En => "Dismiss",
            Self::De => "Schließen",
            Self::Es => "Descartar",
            Self::Fr => "Fermer",
            Self::Ja => "閉じる",
        }
    }
    pub fn folders(self) -> &'static str {
        match self {
            Self::En => "Shared folders",
            Self::De => "Freigegebene Ordner",
            Self::Es => "Carpetas compartidas",
            Self::Fr => "Dossiers partagés",
            Self::Ja => "共有フォルダ",
        }
    }
    pub fn devices(self) -> &'static str {
        match self {
            Self::En => "Devices",
            Self::De => "Geräte",
            Self::Es => "Dispositivos",
            Self::Fr => "Appareils",
            Self::Ja => "デバイス",
        }
    }
    pub fn server(self) -> &'static str {
        match self {
            Self::En => "This server",
            Self::De => "Dieser Server",
            Self::Es => "Este servidor",
            Self::Fr => "Ce serveur",
            Self::Ja => "このサーバ",
        }
    }
    pub fn add_folder(self) -> &'static str {
        match self {
            Self::En => "Add Folder…",
            Self::De => "Ordner hinzufügen …",
            Self::Es => "Añadir carpeta…",
            Self::Fr => "Ajouter un dossier…",
            Self::Ja => "フォルダを追加…",
        }
    }
    pub fn empty_title(self) -> &'static str {
        match self {
            Self::En => "No shared folders yet",
            Self::De => "Noch keine freigegebenen Ordner",
            Self::Es => "Aún no hay carpetas compartidas",
            Self::Fr => "Aucun dossier partagé",
            Self::Ja => "共有フォルダがありません",
        }
    }
    pub fn folder_hint(self) -> &'static str {
        match self {
Self::En=>"Add a folder of music or video to share it with devices on this network.",
Self::De=>"Fügen Sie einen Ordner mit Musik oder Videos hinzu, um ihn für Geräte in diesem Netzwerk freizugeben.",
Self::Es=>"Añade una carpeta de música o vídeo para compartirla con los dispositivos de esta red.",
Self::Fr=>"Ajoutez un dossier de musique ou de vidéos pour le partager avec les appareils sur ce réseau.",
Self::Ja=>"音楽やビデオのフォルダを追加すると、このネットワーク上のデバイスと共有できます。",
}
    }
    pub fn device_hint(self) -> &'static str {
        match self {
Self::En=>"No devices paired yet. When a device asks to connect, its code appears at the top of this window.",
Self::De=>"Noch keine Geräte gekoppelt. Wenn ein Gerät eine Verbindung anfordert, erscheint dessen Code oben in diesem Fenster.",
Self::Es=>"Aún no hay dispositivos enlazados. Cuando un dispositivo solicite conectarse, su código aparecerá en la parte superior de esta ventana.",
Self::Fr=>"Aucun appareil jumelé pour l’instant. Lorsqu’un appareil demande à se connecter, son code s’affiche en haut de cette fenêtre.",
Self::Ja=>"ペアリング済みのデバイスはまだありません。デバイスが接続を要求すると、このウインドウの上部にコードが表示されます。",
}
    }
    pub fn folder_name_label(self) -> &'static str {
        match self {
            Self::En => "Folder name",
            Self::De => "Ordnername",
            Self::Es => "Nombre de la carpeta",
            Self::Fr => "Nom du dossier",
            Self::Ja => "フォルダ名",
        }
    }
    pub fn removable_drive(self) -> &'static str {
        match self {
            Self::En => "Removable drive",
            Self::De => "Wechsellaufwerk",
            Self::Es => "Unidad extraíble",
            Self::Fr => "Disque amovible",
            Self::Ja => "リムーバブルドライブ",
        }
    }
    pub fn rename(self) -> &'static str {
        match self {
            Self::En => "Rename",
            Self::De => "Umbenennen",
            Self::Es => "Renombrar",
            Self::Fr => "Renommer",
            Self::Ja => "名前を変更",
        }
    }
    pub fn rescan(self) -> &'static str {
        match self {
            Self::En => "Rescan",
            Self::De => "Erneut scannen",
            Self::Es => "Volver a escanear",
            Self::Fr => "Réanalyser",
            Self::Ja => "再スキャン",
        }
    }
    pub fn open_folder(self) -> &'static str {
        match self {
            Self::En => "Open Folder",
            Self::De => "Ordner öffnen",
            Self::Es => "Abrir carpeta",
            Self::Fr => "Ouvrir le dossier",
            Self::Ja => "フォルダを開く",
        }
    }
    pub fn stop_sharing(self) -> &'static str {
        match self {
            Self::En => "Stop Sharing…",
            Self::De => "Freigabe beenden …",
            Self::Es => "Dejar de compartir…",
            Self::Fr => "Arrêter le partage…",
            Self::Ja => "共有を停止…",
        }
    }
    pub fn offline(self) -> &'static str {
        match self {
            Self::En => "Offline",
            Self::De => "Offline",
            Self::Es => "Sin conexión",
            Self::Fr => "Hors ligne",
            Self::Ja => "オフライン",
        }
    }
    pub fn not_shared(self) -> &'static str {
        match self {
            Self::En => "Not shared",
            Self::De => "Nicht freigegeben",
            Self::Es => "No compartida",
            Self::Fr => "Non partagé",
            Self::Ja => "未共有",
        }
    }
    pub fn not_shared_until_indexed(self) -> &'static str {
        match self {
            Self::En => "Not shared until indexed",
            Self::De => "Erst nach Indizierung freigegeben",
            Self::Es => "No se comparte hasta indexarse",
            Self::Fr => "Non partagé avant indexation",
            Self::Ja => "インデックス作成後に共有されます",
        }
    }
    pub fn missing(self) -> &'static str {
        match self {
            Self::En => "Folder not found",
            Self::De => "Ordner nicht gefunden",
            Self::Es => "No se encontró la carpeta",
            Self::Fr => "Dossier introuvable",
            Self::Ja => "フォルダが見つかりません",
        }
    }
    pub fn reading_new_files(self) -> &'static str {
        match self {
            Self::En => "Reading new files",
            Self::De => "Neue Dateien werden gelesen",
            Self::Es => "Leyendo archivos nuevos",
            Self::Fr => "Lecture des nouveaux fichiers",
            Self::Ja => "新しいファイルを読み込み中",
        }
    }
    pub fn indexing(self) -> &'static str {
        match self {
            Self::En => "Indexing",
            Self::De => "Indizierung",
            Self::Es => "Indexando",
            Self::Fr => "Indexation",
            Self::Ja => "インデックス作成中",
        }
    }
    pub fn checking_for_changes(self) -> &'static str {
        match self {
            Self::En => "Checking for changes",
            Self::De => "Auf Änderungen prüfen",
            Self::Es => "Buscando cambios",
            Self::Fr => "Recherche de modifications",
            Self::Ja => "変更を確認中",
        }
    }
    pub fn listing_files(self) -> &'static str {
        match self {
            Self::En => "Listing files",
            Self::De => "Dateien werden aufgelistet",
            Self::Es => "Listando archivos",
            Self::Fr => "Recensement des fichiers",
            Self::Ja => "ファイル一覧を取得中",
        }
    }
    pub fn updating_metadata(self) -> &'static str {
        match self {
            Self::En => "Updating metadata",
            Self::De => "Metadaten werden aktualisiert",
            Self::Es => "Actualizando metadatos",
            Self::Fr => "Mise à jour des métadonnées",
            Self::Ja => "メタデータを更新中",
        }
    }
    pub fn require_pairing_title(self) -> &'static str {
        match self {
            Self::En => "Require a pairing code",
            Self::De => "Kopplungscode anfordern",
            Self::Es => "Solicitar un código de enlace",
            Self::Fr => "Demander un code de jumelage",
            Self::Ja => "ペアリングコードを要求",
        }
    }
    pub fn require_pairing_hint(self) -> &'static str {
        match self {
            Self::En => "New devices must enter a code shown in this window.",
            Self::De => {
                "Neue Geräte müssen einen Code eingeben, der in diesem Fenster angezeigt wird."
            }
            Self::Es => {
                "Los dispositivos nuevos deben introducir un código que aparece en esta ventana."
            }
            Self::Fr => "Les nouveaux appareils doivent saisir un code affiché dans cette fenêtre.",
            Self::Ja => {
                "新しいデバイスは、このウインドウに表示されるコードを入力する必要があります。"
            }
        }
    }
    pub fn revoke(self) -> &'static str {
        match self {
            Self::En => "Revoke…",
            Self::De => "Widerrufen …",
            Self::Es => "Revocar…",
            Self::Fr => "Révoquer…",
            Self::Ja => "取り消す…",
        }
    }
    pub fn name_label(self) -> &'static str {
        match self {
            Self::En => "Name shown to devices",
            Self::De => "Name für Geräte",
            Self::Es => "Nombre visible para los dispositivos",
            Self::Fr => "Nom affiché aux appareils",
            Self::Ja => "デバイスに表示される名前",
        }
    }
    pub fn name_hint(self) -> &'static str {
        match self {
            Self::En => "Leave blank to use this computer's name.",
            Self::De => "Leer lassen, um den Namen dieses Computers zu verwenden.",
            Self::Es => "Déjalo vacío para usar el nombre de este ordenador.",
            Self::Fr => "Laissez vide pour utiliser le nom de cet ordinateur.",
            Self::Ja => "空欄にすると、このコンピュータの名前が使われます。",
        }
    }
    pub fn keep_awake_title(self) -> &'static str {
        match self {
            Self::En => "Keep this computer awake",
            Self::De => "Diesen Computer aktiv halten",
            Self::Es => "Mantener este ordenador activo",
            Self::Fr => "Maintenir cet ordinateur actif",
            Self::Ja => "このコンピュータをスリープさせない",
        }
    }
    pub fn keep_awake_hint(self) -> &'static str {
        match self {
            Self::En => "Prevent sleep even when nothing is playing.",
            Self::De => "Ruhezustand auch verhindern, wenn nichts wiedergegeben wird.",
            Self::Es => "Evita el reposo incluso cuando no se esté reproduciendo nada.",
            Self::Fr => "Empêche la mise en veille même lorsqu’aucune lecture n’est en cours.",
            Self::Ja => "何も再生していないときも有効にします。",
        }
    }
    pub fn rescan_all(self) -> &'static str {
        match self {
            Self::En => "Rescan all folders",
            Self::De => "Alle Ordner erneut scannen",
            Self::Es => "Volver a escanear todas las carpetas",
            Self::Fr => "Réanalyser tous les dossiers",
            Self::Ja => "すべてのフォルダを再スキャン",
        }
    }
    pub fn reindex_everything(self) -> &'static str {
        match self {
            Self::En => "Reindex everything",
            Self::De => "Alles neu indizieren",
            Self::Es => "Reindexar todo",
            Self::Fr => "Tout réindexer",
            Self::Ja => "すべて再インデックス",
        }
    }
    pub fn show_data_folder(self) -> &'static str {
        match self {
            Self::En => "Show data folder",
            Self::De => "Datenordner anzeigen",
            Self::Es => "Mostrar carpeta de datos",
            Self::Fr => "Afficher le dossier de données",
            Self::Ja => "データフォルダを表示",
        }
    }
    pub fn check_for_updates(self) -> &'static str {
        match self {
            Self::En => "Check for updates",
            Self::De => "Nach Updates suchen",
            Self::Es => "Buscar actualizaciones",
            Self::Fr => "Rechercher des mises à jour",
            Self::Ja => "アップデートを確認",
        }
    }
}
impl Locale {
    pub fn save(self) -> &'static str {
        match self {
            Self::En => "Save",
            Self::De => "Speichern",
            Self::Es => "Guardar",
            Self::Fr => "Enregistrer",
            Self::Ja => "保存",
        }
    }

    fn number(self, n: usize) -> String {
        let separator = match self {
            Self::Fr => ' ',
            Self::De | Self::Es => '.',
            _ => ',',
        };
        let mut digits = n.to_string();
        for i in (1..digits.len()).rev().skip(2).step_by(3) {
            digits.insert(i, separator)
        }
        digits
    }
    pub fn paired(self, ms: u64) -> String {
        let Ok(date) = time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        else {
            return String::new();
        };
        let (y, m, d) = date.to_calendar_date();
        let m = m as u8;
        match self {
            Self::En => format!("Paired {y}-{m:02}-{d:02}"),
            Self::De => format!("Gekoppelt am {d:02}.{m:02}.{y}"),
            Self::Es => format!("Vinculado el {d:02}/{m:02}/{y}"),
            Self::Fr => format!("Jumelé le {d:02}/{m:02}/{y}"),
            Self::Ja => format!("{y}年{m}月{d}日にペアリング"),
        }
    }
    pub fn files(self, n: usize) -> String {
        let (one, many) = match self {
            Self::En => ("file", "files"),
            Self::De => ("Datei", "Dateien"),
            Self::Es => ("archivo", "archivos"),
            Self::Fr => ("fichier", "fichiers"),
            Self::Ja => return format!("{}件のファイル", self.number(n)),
        };
        format!("{} {}", self.number(n), if n == 1 { one } else { many })
    }
    pub fn streams(self, n: usize) -> String {
        let (one, many) = match self {
            Self::En => ("stream", "streams"),
            Self::De => ("Stream", "Streams"),
            Self::Es => ("reproducción", "reproducciones"),
            Self::Fr => ("flux", "flux"),
            Self::Ja => return format!("{n}件のストリーム"),
        };
        format!("{} {}", self.number(n), if n == 1 { one } else { many })
    }
    pub fn unreadable(self, n: usize) -> String {
        match self {
            Self::En => format!("{n} with unreadable metadata"),
            Self::De => format!("{n} mit unlesbaren Metadaten"),
            Self::Es => format!("{n} con metadatos ilegibles"),
            Self::Fr => format!("{n} avec des métadonnées illisibles"),
            Self::Ja => format!("{n}件のメタデータが読み取れません"),
        }
    }
    pub fn more(self) -> &'static str {
        match self {
            Self::En => "More",
            Self::De => "Mehr",
            Self::Es => "Más",
            Self::Fr => "Plus",
            Self::Ja => "その他",
        }
    }

    pub fn pairing_title(self, name: &str) -> String {
        match self {
            Self::En => format!("{name} wants to pair"),
            Self::De => format!("{name} möchte sich koppeln"),
            Self::Es => format!("{name} quiere enlazarse"),
            Self::Fr => format!("{name} souhaite se jumeler"),
            Self::Ja => format!("{name} がペアリングを要求しています"),
        }
    }

    pub fn instruction(self, app: &str, platform: &str) -> String {
        match self {
            Self::En => format!("Enter this code in {app} on {platform}."),
            Self::De => format!("Geben Sie diesen Code in {app} auf {platform} ein."),
            Self::Es => format!("Introduce este código en {app} en {platform}."),
            Self::Fr => format!("Saisissez ce code dans {app} sur {platform}."),
            Self::Ja => format!("{platform} の {app} にこのコードを入力してください。"),
        }
    }
}

impl Locale {
    pub fn up_to_date(self) -> &'static str {
        match self {
            Self::En => "MiniMoon Media Server is up to date.",
            Self::De => "MiniMoon Media Server ist auf dem neuesten Stand.",
            Self::Es => "MiniMoon Media Server está actualizado.",
            Self::Fr => "MiniMoon Media Server est à jour.",
            Self::Ja => "MiniMoon Media Serverは最新です。",
        }
    }

    pub fn check_updates_failed(self, error: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Couldn't check for updates.\n\n{error}"),
            Self::De => format!("Nach Updates konnte nicht gesucht werden.\n\n{error}"),
            Self::Es => format!("No se pudieron buscar actualizaciones.\n\n{error}"),
            Self::Fr => format!("Impossible de rechercher des mises à jour.\n\n{error}"),
            Self::Ja => format!("アップデートを確認できませんでした。\n\n{error}"),
        }
    }
    pub fn releases(self) -> &'static str {
        match self {
            Self::En => "View release",
            Self::De => "Version ansehen",
            Self::Es => "Ver versión",
            Self::Fr => "Voir la version",
            Self::Ja => "リリースを見る",
        }
    }
}

impl Locale {
    pub fn bind_message(
        self,
        failure: &minimoon_media_server::server::BindError,
    ) -> (String, &'static str) {
        use std::io::ErrorKind;
        let port = failure.port;
        match (failure.kind, self) {
            (ErrorKind::AddrInUse, Self::En) => (
                format!("Port {port} is already in use"),
                "Another copy of MiniMoon Media Server may be running. Quit the other copy or stop the app using this port, then try again.",
            ),
            (ErrorKind::AddrInUse, Self::De) => (
                format!("Port {port} wird bereits verwendet"),
                "Möglicherweise läuft MiniMoon Media Server bereits. Beende die andere Instanz oder die App, die diesen Port verwendet, und versuche es erneut.",
            ),
            (ErrorKind::AddrInUse, Self::Es) => (
                format!("El puerto {port} ya está en uso"),
                "Es posible que MiniMoon Media Server ya esté en ejecución. Cierra la otra instancia o la aplicación que usa el puerto y vuelve a intentarlo.",
            ),
            (ErrorKind::AddrInUse, Self::Fr) => (
                format!("Le port {port} est déjà utilisé"),
                "MiniMoon Media Server est peut-être déjà ouvert. Quittez l’autre instance ou l’application qui utilise ce port, puis réessayez.",
            ),
            (ErrorKind::AddrInUse, Self::Ja) => (
                format!("ポート {port} は使用中です"),
                "MiniMoon Media Server がすでに起動している可能性があります。別のインスタンスまたはこのポートを使用しているアプリを終了し、再試行してください。",
            ),
            (ErrorKind::PermissionDenied, Self::En) => (
                format!("Access to port {port} was denied"),
                "Check that MiniMoon Media Server is allowed to listen on this port, or restart it with a different --port value.",
            ),
            (ErrorKind::PermissionDenied, Self::De) => (
                format!("Zugriff auf Port {port} verweigert"),
                "Prüfe die Berechtigungen oder starte den Server mit einem anderen Wert für --port neu.",
            ),
            (ErrorKind::PermissionDenied, Self::Es) => (
                format!("Acceso denegado al puerto {port}"),
                "Comprueba los permisos o reinicia el servidor con otro valor de --port.",
            ),
            (ErrorKind::PermissionDenied, Self::Fr) => (
                format!("Accès au port {port} refusé"),
                "Vérifiez les autorisations ou redémarrez le serveur avec une autre valeur pour --port.",
            ),
            (ErrorKind::PermissionDenied, Self::Ja) => (
                format!("ポート {port} へのアクセスが拒否されました"),
                "権限を確認するか、--port に別の値を指定してサーバーを再起動してください。",
            ),
            (_, Self::En) => (
                format!("Can’t open port {port}"),
                "Check your network settings and try again. Expand the details to see the system error.",
            ),
            (_, Self::De) => (
                format!("Port {port} kann nicht geöffnet werden"),
                "Prüfe die Netzwerkeinstellungen und versuche es erneut. Die Details zeigen den Systemfehler.",
            ),
            (_, Self::Es) => (
                format!("No se puede abrir el puerto {port}"),
                "Comprueba la configuración de red e inténtalo de nuevo. Consulta los detalles del error.",
            ),
            (_, Self::Fr) => (
                format!("Impossible d’ouvrir le port {port}"),
                "Vérifiez les réglages réseau et réessayez. Affichez les détails pour consulter l’erreur système.",
            ),
            (_, Self::Ja) => (
                format!("ポート {port} を開けません"),
                "ネットワーク設定を確認し、再試行してください。詳細でシステムエラーを確認できます。",
            ),
        }
    }
    pub fn retry(self) -> &'static str {
        match self {
            Self::En => "Try again",
            Self::De => "Erneut versuchen",
            Self::Es => "Volver a intentarlo",
            Self::Fr => "Réessayer",
            Self::Ja => "再試行",
        }
    }
    pub fn details(self) -> &'static str {
        match self {
            Self::En => "Technical details",
            Self::De => "Technische Details",
            Self::Es => "Detalles técnicos",
            Self::Fr => "Détails techniques",
            Self::Ja => "技術情報",
        }
    }
}

#[cfg(feature = "self-update")]
impl Locale {
    pub fn install_update(self) -> &'static str {
        match self {
            Self::En => "Install update",
            Self::De => "Update installieren",
            Self::Es => "Instalar actualización",
            Self::Fr => "Installer la mise à jour",
            Self::Ja => "アップデートをインストール",
        }
    }
    pub fn installing(self) -> &'static str {
        match self {
            Self::En => "Installing…",
            Self::De => "Installation läuft…",
            Self::Es => "Instalando…",
            Self::Fr => "Installation…",
            Self::Ja => "インストール中…",
        }
    }
    pub fn restart(self) -> &'static str {
        match self {
            Self::En => "Restart now",
            Self::De => "Jetzt neu starten",
            Self::Es => "Reiniciar ahora",
            Self::Fr => "Redémarrer maintenant",
            Self::Ja => "今すぐ再起動",
        }
    }
    pub fn wait_for_idle(self) -> &'static str {
        match self {
            Self::En => "Waiting for playback to finish",
            Self::De => "Warten auf Wiedergabeende",
            Self::Es => "Esperando el fin de la reproducción",
            Self::Fr => "En attente de la fin de la lecture",
            Self::Ja => "再生の終了を待っています",
        }
    }
    pub fn install_failed(self, error: &dyn std::fmt::Display) -> String {
        let message = match self {
            Self::En => "Couldn’t install the update.",
            Self::De => "Update konnte nicht installiert werden.",
            Self::Es => "No se pudo instalar la actualización.",
            Self::Fr => "Impossible d’installer la mise à jour.",
            Self::Ja => "アップデートをインストールできませんでした。",
        };
        format!("{message}\n{error}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_large_file_counts() {
        assert_eq!(Locale::En.files(1), "1 file");
        assert_eq!(Locale::En.files(1234567), "1,234,567 files");
        assert_eq!(Locale::De.files(1234), "1.234 Dateien");
    }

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
}
