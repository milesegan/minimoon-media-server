//! Native labels, ported from the desktop app’s existing five translations.
use minimoon_media_server_gui_types::i18n::{current, Locale};

pub fn app_name() -> &'static str {
    "MiniMoon Media Server"
}

pub fn window_title(server_name: &str) -> String {
    format!("{server_name} – MiniMoon Media Server")
}

pub fn state_starting() -> &'static str {
    match current() {
        Locale::En => "Starting…",
        Locale::De => "Wird gestartet …",
        Locale::Es => "Iniciando…",
        Locale::Fr => "Démarrage…",
        Locale::Ja => "起動中…",
    }
}

pub fn state_failed() -> &'static str {
    match current() {
        Locale::En => "Not running",
        Locale::De => "Nicht aktiv",
        Locale::Es => "No está en ejecución",
        Locale::Fr => "Arrêté",
        Locale::Ja => "停止中",
    }
}

pub fn state_paused() -> &'static str {
    match current() {
        Locale::En => "Paused",
        Locale::De => "Pausiert",
        Locale::Es => "En pausa",
        Locale::Fr => "En pause",
        Locale::Ja => "一時停止中",
    }
}

pub fn state_sharing() -> &'static str {
    match current() {
        Locale::En => "Sharing on this network",
        Locale::De => "In diesem Netzwerk freigegeben",
        Locale::Es => "Compartiendo en esta red",
        Locale::Fr => "Partage actif sur ce réseau",
        Locale::Ja => "このネットワークで共有中",
    }
}

pub fn pause_sharing() -> &'static str {
    match current() {
        Locale::En => "Pause Sharing",
        Locale::De => "Freigabe pausieren",
        Locale::Es => "Pausar uso compartido",
        Locale::Fr => "Suspendre le partage",
        Locale::Ja => "共有を一時停止",
    }
}

pub fn resume_sharing() -> &'static str {
    match current() {
        Locale::En => "Resume Sharing",
        Locale::De => "Freigabe fortsetzen",
        Locale::Es => "Reanudar uso compartido",
        Locale::Fr => "Reprendre le partage",
        Locale::Ja => "共有を再開",
    }
}

pub fn figures_address() -> &'static str {
    match current() {
        Locale::En => "Address",
        Locale::De => "Adresse",
        Locale::Es => "Dirección",
        Locale::Fr => "Adresse",
        Locale::Ja => "アドレス",
    }
}

pub fn figures_playing_now() -> &'static str {
    match current() {
        Locale::En => "Playing now",
        Locale::De => "Aktuelle Wiedergabe",
        Locale::Es => "Reproduciendo ahora",
        Locale::Fr => "Lecture en cours",
        Locale::Ja => "再生中",
    }
}

pub fn figures_library() -> &'static str {
    match current() {
        Locale::En => "Library",
        Locale::De => "Mediathek",
        Locale::Es => "Biblioteca",
        Locale::Fr => "Bibliothèque",
        Locale::Ja => "ライブラリ",
    }
}

pub fn figures_nothing() -> &'static str {
    match current() {
        Locale::En => "Nothing",
        Locale::De => "Nichts",
        Locale::Es => "Nada",
        Locale::Fr => "Aucune",
        Locale::Ja => "なし",
    }
}

pub fn figures_streams(count: usize, formatted: &str) -> String {
    match current() {
        Locale::En => {
            if count == 1 {
                format!("{formatted} stream")
            } else {
                format!("{formatted} streams")
            }
        }
        Locale::De => {
            if count == 1 {
                format!("{formatted} Stream")
            } else {
                format!("{formatted} Streams")
            }
        }
        Locale::Es => {
            if count == 1 {
                format!("{formatted} reproducción")
            } else {
                format!("{formatted} reproducciones")
            }
        }
        Locale::Fr => format!("{formatted} flux"),
        Locale::Ja => format!("{formatted}件のストリーム"),
    }
}

pub fn figures_nothing_shared() -> &'static str {
    match current() {
        Locale::En => "Nothing shared",
        Locale::De => "Nichts freigegeben",
        Locale::Es => "Nada compartido",
        Locale::Fr => "Aucun partage",
        Locale::Ja => "共有なし",
    }
}

pub fn figures_files(count: usize, formatted: &str) -> String {
    match current() {
        Locale::En => {
            if count == 1 {
                format!("{formatted} file")
            } else {
                format!("{formatted} files")
            }
        }
        Locale::De => {
            if count == 1 {
                format!("{formatted} Datei")
            } else {
                format!("{formatted} Dateien")
            }
        }
        Locale::Es => {
            if count == 1 {
                format!("{formatted} archivo")
            } else {
                format!("{formatted} archivos")
            }
        }
        Locale::Fr => {
            if count <= 1 {
                format!("{formatted} fichier")
            } else {
                format!("{formatted} fichiers")
            }
        }
        Locale::Ja => format!("{formatted}件のファイル"),
    }
}

pub fn figures_off_while_paused() -> &'static str {
    match current() {
        Locale::En => "Off while paused",
        Locale::De => "Bei Pause aus",
        Locale::Es => "Desactivada en pausa",
        Locale::Fr => "Désactivée en pause",
        Locale::Ja => "一時停止中はオフ",
    }
}

pub fn figures_not_available() -> &'static str {
    match current() {
        Locale::En => "Not available",
        Locale::De => "Nicht verfügbar",
        Locale::Es => "No disponible",
        Locale::Fr => "Indisponible",
        Locale::Ja => "利用不可",
    }
}

pub fn figures_copy_address_title() -> &'static str {
    match current() {
        Locale::En => "Copy server address",
        Locale::De => "Serveradresse kopieren",
        Locale::Es => "Copiar la dirección del servidor",
        Locale::Fr => "Copier l’adresse du serveur",
        Locale::Ja => "サーバアドレスをコピー",
    }
}

pub fn figures_copied(address: &str) -> String {
    match current() {
        Locale::En => format!("Copied {address}"),
        Locale::De => format!("{address} kopiert"),
        Locale::Es => format!("Copiado: {address}"),
        Locale::Fr => format!("{address} copié"),
        Locale::Ja => format!("{address} をコピーしました"),
    }
}

pub fn figures_copy_failed(error: &str) -> String {
    match current() {
        Locale::En => format!("Couldn't copy address: {error}"),
        Locale::De => format!("Adresse konnte nicht kopiert werden: {error}"),
        Locale::Es => format!("No se pudo copiar la dirección: {error}"),
        Locale::Fr => format!("Impossible de copier l’adresse : {error}"),
        Locale::Ja => format!("アドレスをコピーできませんでした：{error}"),
    }
}

pub fn banners_start_failed() -> &'static str {
    match current() {
        Locale::En => "The server couldn't start.",
        Locale::De => "Der Server konnte nicht gestartet werden.",
        Locale::Es => "No se pudo iniciar el servidor.",
        Locale::Fr => "Impossible de démarrer le serveur.",
        Locale::Ja => "サーバを起動できませんでした。",
    }
}

pub fn banners_paused_title() -> &'static str {
    match current() {
        Locale::En => "Sharing is paused.",
        Locale::De => "Freigabe ist pausiert.",
        Locale::Es => "El uso compartido está en pausa.",
        Locale::Fr => "Le partage est suspendu.",
        Locale::Ja => "共有は一時停止中です。",
    }
}

pub fn banners_paused_detail() -> &'static str {
    match current() {
        Locale::En => "Devices can't browse or play your media until you resume sharing.",
        Locale::De => "Geräte können Ihre Medien erst wieder durchsuchen oder wiedergeben, wenn Sie die Freigabe fortsetzen.",
        Locale::Es => "Los dispositivos no pueden explorar ni reproducir tu contenido hasta que reanudes el uso compartido.",
        Locale::Fr => "Les appareils ne peuvent ni parcourir ni lire vos médias tant que vous ne reprenez pas le partage.",
        Locale::Ja => "共有を再開するまで、デバイスからはメディアの閲覧も再生もできません。",
    }
}

pub fn pairing_wants_to_connect(client_name: &str) -> String {
    match current() {
        Locale::En => format!("{client_name} wants to connect"),
        Locale::De => format!("{client_name} möchte sich verbinden"),
        Locale::Es => format!("{client_name} quiere conectarse"),
        Locale::Fr => format!("{client_name} souhaite se connecter"),
        Locale::Ja => format!("{client_name}が接続を要求しています"),
    }
}

pub fn pairing_instruction(app: &str, platform: &str) -> String {
    match current() {
        Locale::En => format!("Enter this code in {app} on {platform}."),
        Locale::De => format!("Geben Sie diesen Code in {app} auf {platform} ein."),
        Locale::Es => format!("Introduce este código en {app} ({platform})."),
        Locale::Fr => format!("Saisissez ce code dans {app} sur {platform}."),
        Locale::Ja => format!("{platform}の{app}でこのコードを入力してください。"),
    }
}

pub fn pairing_time_left(time: &str) -> String {
    match current() {
        Locale::En => format!("{time} left"),
        Locale::De => format!("Noch {time}"),
        Locale::Es => format!("Quedan {time}"),
        Locale::Fr => format!("{time} restant"),
        Locale::Ja => format!("残り {time}"),
    }
}

pub fn pairing_dismiss() -> &'static str {
    match current() {
        Locale::En => "Dismiss",
        Locale::De => "Schließen",
        Locale::Es => "Descartar",
        Locale::Fr => "Fermer",
        Locale::Ja => "閉じる",
    }
}

pub fn pairing_code_aria_label(grouped_code: &str) -> String {
    match current() {
        Locale::En => format!("Pairing code {grouped_code}"),
        Locale::De => format!("Kopplungscode {grouped_code}"),
        Locale::Es => format!("Código de enlace {grouped_code}"),
        Locale::Fr => format!("Code de jumelage {grouped_code}"),
        Locale::Ja => format!("ペアリングコード {grouped_code}"),
    }
}

pub fn pairing_code_title() -> &'static str {
    match current() {
        Locale::En => "Enter this code on the device",
        Locale::De => "Geben Sie diesen Code auf dem Gerät ein",
        Locale::Es => "Introduce este código en el dispositivo",
        Locale::Fr => "Saisissez ce code sur l’appareil",
        Locale::Ja => "このコードをデバイスで入力してください",
    }
}

pub fn folders_section_title() -> &'static str {
    match current() {
        Locale::En => "Shared folders",
        Locale::De => "Freigegebene Ordner",
        Locale::Es => "Carpetas compartidas",
        Locale::Fr => "Dossiers partagés",
        Locale::Ja => "共有フォルダ",
    }
}

pub fn folders_add_folder() -> &'static str {
    match current() {
        Locale::En => "Add Folder…",
        Locale::De => "Ordner hinzufügen …",
        Locale::Es => "Añadir carpeta…",
        Locale::Fr => "Ajouter un dossier…",
        Locale::Ja => "フォルダを追加…",
    }
}

pub fn folders_empty_title() -> &'static str {
    match current() {
        Locale::En => "No shared folders yet",
        Locale::De => "Noch keine freigegebenen Ordner",
        Locale::Es => "Aún no hay carpetas compartidas",
        Locale::Fr => "Aucun dossier partagé",
        Locale::Ja => "共有フォルダがありません",
    }
}

pub fn folders_empty_hint() -> &'static str {
    match current() {
        Locale::En => "Add a folder of music or video to share it with devices on this network.",
        Locale::De => "Fügen Sie einen Ordner mit Musik oder Videos hinzu, um ihn für Geräte in diesem Netzwerk freizugeben.",
        Locale::Es => "Añade una carpeta de música o vídeo para compartirla con los dispositivos de esta red.",
        Locale::Fr => "Ajoutez un dossier de musique ou de vidéos pour le partager avec les appareils sur ce réseau.",
        Locale::Ja => "音楽やビデオのフォルダを追加すると、このネットワーク上のデバイスと共有できます。",
    }
}

pub fn folders_rename_title() -> &'static str {
    match current() {
        Locale::En => "Double-click to rename",
        Locale::De => "Doppelklicken zum Umbenennen",
        Locale::Es => "Doble clic para renombrar",
        Locale::Fr => "Double-cliquez pour renommer",
        Locale::Ja => "ダブルクリックで名前を変更",
    }
}

pub fn folders_folder_name_label() -> &'static str {
    match current() {
        Locale::En => "Folder name",
        Locale::De => "Ordnername",
        Locale::Es => "Nombre de la carpeta",
        Locale::Fr => "Nom du dossier",
        Locale::Ja => "フォルダ名",
    }
}

pub fn folders_actions_label() -> &'static str {
    match current() {
        Locale::En => "Folder actions",
        Locale::De => "Ordneraktionen",
        Locale::Es => "Acciones de la carpeta",
        Locale::Fr => "Actions du dossier",
        Locale::Ja => "フォルダの操作",
    }
}

pub fn folders_removable_drive() -> &'static str {
    match current() {
        Locale::En => "Removable drive",
        Locale::De => "Wechsellaufwerk",
        Locale::Es => "Unidad extraíble",
        Locale::Fr => "Disque amovible",
        Locale::Ja => "リムーバブルドライブ",
    }
}

pub fn folders_menu_rename() -> &'static str {
    match current() {
        Locale::En => "Rename",
        Locale::De => "Umbenennen",
        Locale::Es => "Renombrar",
        Locale::Fr => "Renommer",
        Locale::Ja => "名前を変更",
    }
}

pub fn folders_menu_rescan() -> &'static str {
    match current() {
        Locale::En => "Rescan",
        Locale::De => "Erneut scannen",
        Locale::Es => "Volver a escanear",
        Locale::Fr => "Réanalyser",
        Locale::Ja => "再スキャン",
    }
}

pub fn folders_menu_open_in_finder() -> &'static str {
    match current() {
        Locale::En => "Open in Finder",
        Locale::De => "Im Finder öffnen",
        Locale::Es => "Abrir en Finder",
        Locale::Fr => "Ouvrir dans le Finder",
        Locale::Ja => "Finderで開く",
    }
}

pub fn folders_menu_open_in_explorer() -> &'static str {
    match current() {
        Locale::En => "Open in File Explorer",
        Locale::De => "Im Explorer öffnen",
        Locale::Es => "Abrir en el Explorador de archivos",
        Locale::Fr => "Ouvrir dans l’Explorateur de fichiers",
        Locale::Ja => "エクスプローラーで開く",
    }
}

pub fn folders_menu_open_folder() -> &'static str {
    match current() {
        Locale::En => "Open Folder",
        Locale::De => "Ordner öffnen",
        Locale::Es => "Abrir carpeta",
        Locale::Fr => "Ouvrir le dossier",
        Locale::Ja => "フォルダを開く",
    }
}

pub fn folders_menu_stop_sharing() -> &'static str {
    match current() {
        Locale::En => "Stop Sharing…",
        Locale::De => "Freigabe beenden …",
        Locale::Es => "Dejar de compartir…",
        Locale::Fr => "Arrêter le partage…",
        Locale::Ja => "共有を停止…",
    }
}

pub fn folders_offline() -> &'static str {
    match current() {
        Locale::En => "Offline",
        Locale::De => "Offline",
        Locale::Es => "Sin conexión",
        Locale::Fr => "Hors ligne",
        Locale::Ja => "オフライン",
    }
}

pub fn folders_not_shared() -> &'static str {
    match current() {
        Locale::En => "Not shared",
        Locale::De => "Nicht freigegeben",
        Locale::Es => "No compartida",
        Locale::Fr => "Non partagé",
        Locale::Ja => "未共有",
    }
}

pub fn folders_not_shared_until_indexed() -> &'static str {
    match current() {
        Locale::En => "Not shared until indexed",
        Locale::De => "Erst nach Indizierung freigegeben",
        Locale::Es => "No se comparte hasta indexarse",
        Locale::Fr => "Non partagé avant indexation",
        Locale::Ja => "インデックス作成後に共有されます",
    }
}

pub fn folders_unknown_reason() -> &'static str {
    match current() {
        Locale::En => "Unknown reason",
        Locale::De => "Unbekannter Grund",
        Locale::Es => "Motivo desconocido",
        Locale::Fr => "Raison inconnue",
        Locale::Ja => "不明な理由",
    }
}

pub fn folders_unavailable_missing() -> &'static str {
    match current() {
        Locale::En => "Folder not found",
        Locale::De => "Ordner nicht gefunden",
        Locale::Es => "No se encontró la carpeta",
        Locale::Fr => "Dossier introuvable",
        Locale::Ja => "フォルダが見つかりません",
    }
}

pub fn folders_unavailable_unreadable(error: &str) -> String {
    match current() {
        Locale::En => format!("Can't read folder: {error}"),
        Locale::De => format!("Ordner kann nicht gelesen werden: {error}"),
        Locale::Es => format!("No se puede leer la carpeta: {error}"),
        Locale::Fr => format!("Impossible de lire le dossier : {error}"),
        Locale::Ja => format!("フォルダを読み取れません：{error}"),
    }
}

pub fn folders_unavailable_wrong_volume(expected: &str, found: &str) -> String {
    match current() {
        Locale::En => format!("Volume not mounted (expected {expected}, found {found})"),
        Locale::De => format!("Volume nicht aktiviert (erwartet {expected}, gefunden {found})"),
        Locale::Es => {
            format!("El volumen no está montado (esperado {expected}, encontrado {found})")
        }
        Locale::Fr => format!("Volume non monté (attendu {expected}, trouvé {found})"),
        Locale::Ja => {
            format!("ボリュームがマウントされていません（期待：{expected}、現在：{found}）")
        }
    }
}

pub fn folders_activity_reading_new_files() -> &'static str {
    match current() {
        Locale::En => "Reading new files",
        Locale::De => "Neue Dateien werden gelesen",
        Locale::Es => "Leyendo archivos nuevos",
        Locale::Fr => "Lecture des nouveaux fichiers",
        Locale::Ja => "新しいファイルを読み込み中",
    }
}

pub fn folders_activity_indexing() -> &'static str {
    match current() {
        Locale::En => "Indexing",
        Locale::De => "Indizierung",
        Locale::Es => "Indexando",
        Locale::Fr => "Indexation",
        Locale::Ja => "インデックス作成中",
    }
}

pub fn folders_activity_checking_for_changes() -> &'static str {
    match current() {
        Locale::En => "Checking for changes",
        Locale::De => "Auf Änderungen prüfen",
        Locale::Es => "Buscando cambios",
        Locale::Fr => "Recherche de modifications",
        Locale::Ja => "変更を確認中",
    }
}

pub fn folders_activity_listing_files() -> &'static str {
    match current() {
        Locale::En => "Listing files",
        Locale::De => "Dateien werden aufgelistet",
        Locale::Es => "Listando archivos",
        Locale::Fr => "Recensement des fichiers",
        Locale::Ja => "ファイル一覧を取得中",
    }
}

pub fn folders_activity_updating_metadata() -> &'static str {
    match current() {
        Locale::En => "Updating metadata",
        Locale::De => "Metadaten werden aktualisiert",
        Locale::Es => "Actualizando metadatos",
        Locale::Fr => "Mise à jour des métadonnées",
        Locale::Ja => "メタデータを更新中",
    }
}

pub fn folders_progress(done: &str, total: &str) -> String {
    match current() {
        Locale::En => format!("{done} of {total}"),
        Locale::De => format!("{done} von {total}"),
        Locale::Es => format!("{done} de {total}"),
        Locale::Fr => format!("{done} sur {total}"),
        Locale::Ja => format!("{done} / {total}"),
    }
}

pub fn folders_unreadable_metadata(_count: usize, formatted: &str) -> String {
    match current() {
        Locale::En => format!("{formatted} with unreadable metadata"),
        Locale::De => format!("{formatted} mit unlesbaren Metadaten"),
        Locale::Es => format!("{formatted} con metadatos ilegibles"),
        Locale::Fr => format!("{formatted} avec métadonnées illisibles"),
        Locale::Ja => format!("{formatted}件のメタデータが読み取れません"),
    }
}

pub fn folders_scan_errors_summary(count: usize, formatted: &str) -> String {
    match current() {
        Locale::En => {
            if count == 1 {
                format!("{formatted} item couldn't be read and isn't shared")
            } else {
                format!("{formatted} items couldn't be read and aren't shared")
            }
        }
        Locale::De => {
            if count == 1 {
                format!("{formatted} Objekt konnte nicht gelesen werden und wird nicht freigegeben")
            } else {
                format!(
                    "{formatted} Objekte konnten nicht gelesen werden und werden nicht freigegeben"
                )
            }
        }
        Locale::Es => {
            if count == 1 {
                format!("{formatted} elemento no se pudo leer y no se comparte")
            } else {
                format!("{formatted} elementos no se pudieron leer y no se comparten")
            }
        }
        Locale::Fr => {
            if count <= 1 {
                format!("{formatted} élément n’a pas pu être lu et n’est pas partagé")
            } else {
                format!("{formatted} éléments n’ont pas pu être lus et ne sont pas partagés")
            }
        }
        Locale::Ja => format!("{formatted}件の項目を読み取れなかったため共有されていません"),
    }
}

pub fn devices_section_title() -> &'static str {
    match current() {
        Locale::En => "Devices",
        Locale::De => "Geräte",
        Locale::Es => "Dispositivos",
        Locale::Fr => "Appareils",
        Locale::Ja => "デバイス",
    }
}

pub fn devices_require_pairing_title() -> &'static str {
    match current() {
        Locale::En => "Require a pairing code",
        Locale::De => "Kopplungscode anfordern",
        Locale::Es => "Solicitar un código de enlace",
        Locale::Fr => "Demander un code de jumelage",
        Locale::Ja => "ペアリングコードを要求",
    }
}

pub fn devices_require_pairing_hint() -> &'static str {
    match current() {
        Locale::En => "New devices must enter a code shown in this window.",
        Locale::De => {
            "Neue Geräte müssen einen Code eingeben, der in diesem Fenster angezeigt wird."
        }
        Locale::Es => {
            "Los dispositivos nuevos deben introducir un código que aparece en esta ventana."
        }
        Locale::Fr => "Les nouveaux appareils doivent saisir un code affiché dans cette fenêtre.",
        Locale::Ja => {
            "新しいデバイスは、このウインドウに表示されるコードを入力する必要があります。"
        }
    }
}

pub fn devices_paired_list_label() -> &'static str {
    match current() {
        Locale::En => "Paired devices",
        Locale::De => "Gekoppelte Geräte",
        Locale::Es => "Dispositivos enlazados",
        Locale::Fr => "Appareils jumelés",
        Locale::Ja => "ペアリング済みのデバイス",
    }
}

pub fn devices_empty_hint() -> &'static str {
    match current() {
        Locale::En => "No devices paired yet. When a device asks to connect, its code appears at the top of this window.",
        Locale::De => "Noch keine Geräte gekoppelt. Wenn ein Gerät eine Verbindung anfordert, erscheint dessen Code oben in diesem Fenster.",
        Locale::Es => "Aún no hay dispositivos enlazados. Cuando un dispositivo solicite conectarse, su código aparecerá en la parte superior de esta ventana.",
        Locale::Fr => "Aucun appareil jumelé pour l’instant. Lorsqu’un appareil demande à se connecter, son code s’affiche en haut de cette fenêtre.",
        Locale::Ja => "ペアリング済みのデバイスはまだありません。デバイスが接続を要求すると、このウインドウの上部にコードが表示されます。",
    }
}

pub fn devices_subtitle(app: &str, platform: &str, paired: &str) -> String {
    match current() {
        Locale::En => format!("{app} on {platform} · {paired}"),
        Locale::De => format!("{app} auf {platform} · {paired}"),
        Locale::Es => format!("{app} en {platform} · {paired}"),
        Locale::Fr => format!("{app} sur {platform} · {paired}"),
        Locale::Ja => format!("{app}（{platform}） · {paired}"),
    }
}

pub fn devices_paired_relative(when: &str) -> String {
    match current() {
        Locale::En => format!("Paired {when}"),
        Locale::De => format!("Gekoppelt: {when}"),
        Locale::Es => format!("Enlazado {when}"),
        Locale::Fr => format!("Jumelé {when}"),
        Locale::Ja => format!("ペアリング：{when}"),
    }
}

pub fn devices_paired_on_date(date: &str) -> String {
    match current() {
        Locale::En => format!("Paired {date}"),
        Locale::De => format!("Gekoppelt am {date}"),
        Locale::Es => format!("Enlazado el {date}"),
        Locale::Fr => format!("Jumelé le {date}"),
        Locale::Ja => format!("ペアリング：{date}"),
    }
}

pub fn devices_revoke() -> &'static str {
    match current() {
        Locale::En => "Revoke…",
        Locale::De => "Widerrufen …",
        Locale::Es => "Revocar…",
        Locale::Fr => "Révoquer…",
        Locale::Ja => "取り消す…",
    }
}

pub fn devices_revoke_aria_label(client_name: &str) -> String {
    match current() {
        Locale::En => format!("Revoke {client_name}…"),
        Locale::De => format!("Zugriff für {client_name} widerrufen …"),
        Locale::Es => format!("Revocar {client_name}…"),
        Locale::Fr => format!("Révoquer {client_name}…"),
        Locale::Ja => format!("{client_name}のアクセスを取り消す…"),
    }
}

pub fn server_section_title() -> &'static str {
    match current() {
        Locale::En => "This server",
        Locale::De => "Dieser Server",
        Locale::Es => "Este servidor",
        Locale::Fr => "Ce serveur",
        Locale::Ja => "このサーバ",
    }
}

pub fn server_name_label() -> &'static str {
    match current() {
        Locale::En => "Name shown to devices",
        Locale::De => "Name für Geräte",
        Locale::Es => "Nombre visible para los dispositivos",
        Locale::Fr => "Nom affiché aux appareils",
        Locale::Ja => "デバイスに表示される名前",
    }
}

pub fn server_name_hint() -> &'static str {
    match current() {
        Locale::En => "Leave blank to use this computer's name.",
        Locale::De => "Leer lassen, um den Namen dieses Computers zu verwenden.",
        Locale::Es => "Déjalo vacío para usar el nombre de este ordenador.",
        Locale::Fr => "Laissez vide pour utiliser le nom de cet ordinateur.",
        Locale::Ja => "空欄にすると、このコンピュータの名前が使われます。",
    }
}

pub fn server_keep_awake_title() -> &'static str {
    match current() {
        Locale::En => "Keep this computer awake",
        Locale::De => "Diesen Computer aktiv halten",
        Locale::Es => "Mantener este ordenador activo",
        Locale::Fr => "Maintenir cet ordinateur actif",
        Locale::Ja => "このコンピュータをスリープさせない",
    }
}

pub fn server_keep_awake_hint() -> &'static str {
    match current() {
        Locale::En => "Prevent sleep even when nothing is playing.",
        Locale::De => "Ruhezustand auch verhindern, wenn nichts wiedergegeben wird.",
        Locale::Es => "Evita el reposo incluso cuando no se esté reproduciendo nada.",
        Locale::Fr => "Empêche la mise en veille même lorsqu’aucune lecture n’est en cours.",
        Locale::Ja => "何も再生していないときも有効にします。",
    }
}

pub fn footer_rescan_all() -> &'static str {
    match current() {
        Locale::En => "Rescan all folders",
        Locale::De => "Alle Ordner erneut scannen",
        Locale::Es => "Volver a escanear todas las carpetas",
        Locale::Fr => "Réanalyser tous les dossiers",
        Locale::Ja => "すべてのフォルダを再スキャン",
    }
}

pub fn footer_rescan_all_title() -> &'static str {
    match current() {
        Locale::En => "Check all folders for changes now. Folders are watched automatically, so this is rarely needed.",
        Locale::De => "Alle Ordner jetzt auf Änderungen prüfen. Ordner werden automatisch überwacht, daher ist dies selten nötig.",
        Locale::Es => "Comprobar ahora si hay cambios en cada carpeta. Las carpetas se supervisan automáticamente, por lo que rara vez hace falta.",
        Locale::Fr => "Vérifier maintenant les modifications dans tous les dossiers. Les dossiers sont surveillés automatiquement, cela est donc rarement nécessaire.",
        Locale::Ja => "すべてのフォルダの変更を今すぐ確認します。フォルダは自動で監視されるため、通常は不要です。",
    }
}

pub fn footer_reindex_everything() -> &'static str {
    match current() {
        Locale::En => "Reindex everything",
        Locale::De => "Alles neu indizieren",
        Locale::Es => "Reindexar todo",
        Locale::Fr => "Tout réindexer",
        Locale::Ja => "すべて再インデックス",
    }
}

pub fn footer_reindex_everything_title() -> &'static str {
    match current() {
        Locale::En => "Re-read every file's tags and video details in the background.",
        Locale::De => "Tags und Videodetails jeder Datei im Hintergrund erneut einlesen.",
        Locale::Es => {
            "Volver a leer en segundo plano las etiquetas y los detalles de vídeo de cada archivo."
        }
        Locale::Fr => "Relire en arrière-plan les balises et les détails vidéo de chaque fichier.",
        Locale::Ja => "すべてのファイルのタグとビデオ情報をバックグラウンドで再読み込みします。",
    }
}

pub fn footer_reindexing_toast() -> &'static str {
    match current() {
        Locale::En => "Reindexing in the background…",
        Locale::De => "Neuindizierung im Hintergrund …",
        Locale::Es => "Reindexando en segundo plano…",
        Locale::Fr => "Réindexation en arrière-plan…",
        Locale::Ja => "バックグラウンドで再インデックス中…",
    }
}

pub fn footer_show_data_folder() -> &'static str {
    match current() {
        Locale::En => "Show data folder",
        Locale::De => "Datenordner anzeigen",
        Locale::Es => "Mostrar carpeta de datos",
        Locale::Fr => "Afficher le dossier de données",
        Locale::Ja => "データフォルダを表示",
    }
}

pub fn footer_show_data_folder_title(data_dir: &str) -> String {
    match current() {
        Locale::En => format!("Settings and index: {data_dir}"),
        Locale::De => format!("Einstellungen und Index: {data_dir}"),
        Locale::Es => format!("Ajustes e índice: {data_dir}"),
        Locale::Fr => format!("Réglages et index : {data_dir}"),
        Locale::Ja => format!("設定とインデックス：{data_dir}"),
    }
}

pub fn footer_check_for_updates() -> &'static str {
    match current() {
        Locale::En => "Check for updates",
        Locale::De => "Nach Updates suchen",
        Locale::Es => "Buscar actualizaciones",
        Locale::Fr => "Rechercher des mises à jour",
        Locale::Ja => "アップデートを確認",
    }
}

pub fn worker_unavailable() -> &'static str {
    match current() {
        Locale::En => "The server worker is unavailable.",
        Locale::De => "Der Serverprozess ist nicht verfügbar.",
        Locale::Es => "El proceso del servidor no está disponible.",
        Locale::Fr => "Le processus du serveur est indisponible.",
        Locale::Ja => "サーバの処理プロセスを利用できません。",
    }
}

pub fn updates_checking() -> &'static str {
    match current() {
        Locale::En => "Checking for updates…",
        Locale::De => "Nach Updates wird gesucht …",
        Locale::Es => "Buscando actualizaciones…",
        Locale::Fr => "Recherche de mises à jour…",
        Locale::Ja => "アップデートを確認中…",
    }
}

pub fn update_available(version: &str) -> String {
    match current() {
        Locale::En => format!("Version {version} is available."),
        Locale::De => format!("Version {version} ist verfügbar."),
        Locale::Es => format!("La versión {version} está disponible."),
        Locale::Fr => format!("La version {version} est disponible."),
        Locale::Ja => format!("バージョン{version}が利用可能です。"),
    }
}

pub fn view_release() -> &'static str {
    match current() {
        Locale::En => "View release",
        Locale::De => "Version ansehen",
        Locale::Es => "Ver versión",
        Locale::Fr => "Voir la version",
        Locale::Ja => "リリースを表示",
    }
}
