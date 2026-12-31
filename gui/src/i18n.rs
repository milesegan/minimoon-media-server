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
    let system = *CURRENT.get_or_init(|| resolve_locale(&preferred_languages()));
    #[cfg(test)]
    let system = tests::LOCALE.get().unwrap_or(system);
    system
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
            Self::En => format!("Couldn’t run {opener}."),
            Self::De => format!("{opener} konnte nicht ausgeführt werden."),
            Self::Es => format!("No se pudo ejecutar {opener}."),
            Self::Fr => format!("Impossible d’exécuter {opener}."),
            Self::Ja => format!("{opener}を実行できませんでした。"),
        }
    }

    pub fn cant_open_path(self, path: &str) -> String {
        match self {
            Self::En => format!("Couldn’t open {path}."),
            Self::De => format!("{path} konnte nicht geöffnet werden."),
            Self::Es => format!("No se pudo abrir {path}."),
            Self::Fr => format!("Impossible d’ouvrir {path}."),
            Self::Ja => format!("{path}を開けませんでした。"),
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
            Self::En => "Ollumo Media Server couldn’t start",
            Self::De => "Ollumo Media Server konnte nicht gestartet werden",
            Self::Es => "No se pudo iniciar Ollumo Media Server",
            Self::Fr => "Ollumo Media Server n’a pas pu démarrer",
            Self::Ja => "Ollumo Media Serverを起動できませんでした",
        }
    }
    pub fn pause_sharing(self) -> &'static str {
        match self {
            Self::En => "Pause sharing",
            Self::De => "Freigabe pausieren",
            Self::Es => "Pausar uso compartido",
            Self::Fr => "Suspendre le partage",
            Self::Ja => "共有を一時停止",
        }
    }
    pub fn resume_sharing(self) -> &'static str {
        match self {
            Self::En => "Resume sharing",
            Self::De => "Freigabe fortsetzen",
            Self::Es => "Reanudar uso compartido",
            Self::Fr => "Reprendre le partage",
            Self::Ja => "共有を再開",
        }
    }
    pub fn dismiss(self) -> &'static str {
        match self {
            Self::En => "Dismiss",
            Self::De => "Schließen",
            Self::Es => "Cerrar",
            Self::Fr => "Fermer",
            Self::Ja => "閉じる",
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
    pub fn rename(self) -> &'static str {
        match self {
            Self::En => "Rename",
            Self::De => "Umbenennen",
            Self::Es => "Renombrar",
            Self::Fr => "Renommer",
            Self::Ja => "名前を変更",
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
    pub fn check_for_updates_menu(self) -> &'static str {
        match self {
            Self::En => "Check for updates…",
            Self::De => "Nach Updates suchen …",
            Self::Es => "Buscar actualizaciones…",
            Self::Fr => "Rechercher des mises à jour…",
            Self::Ja => "アップデートを確認…",
        }
    }
}
impl Locale {
    pub fn number(self, n: usize) -> String {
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
    fn is_singular(self, n: usize) -> bool {
        n == 1 || (self == Self::Fr && n == 0)
    }
    pub fn files(self, n: usize) -> String {
        let (one, many) = match self {
            Self::En => ("file", "files"),
            Self::De => ("Datei", "Dateien"),
            Self::Es => ("archivo", "archivos"),
            Self::Fr => ("fichier", "fichiers"),
            Self::Ja => return format!("{}件のファイル", self.number(n)),
        };
        format!(
            "{} {}",
            self.number(n),
            if self.is_singular(n) { one } else { many }
        )
    }
}

impl Locale {
    pub fn up_to_date(self) -> &'static str {
        match self {
            Self::En => "Ollumo Media Server is up to date.",
            Self::De => "Ollumo Media Server ist auf dem neuesten Stand.",
            Self::Es => "Ollumo Media Server está actualizado.",
            Self::Fr => "Ollumo Media Server est à jour.",
            Self::Ja => "Ollumo Media Serverは最新です。",
        }
    }

    pub fn check_updates_failed(self, error: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Couldn’t check for updates.\n{error}"),
            Self::De => format!("Es konnte nicht nach Updates gesucht werden.\n{error}"),
            Self::Es => format!("No se pudieron buscar actualizaciones.\n{error}"),
            Self::Fr => format!("Impossible de rechercher des mises à jour.\n{error}"),
            Self::Ja => format!("アップデートを確認できませんでした。\n{error}"),
        }
    }
    pub fn releases(self) -> &'static str {
        match self {
            Self::En => "View release",
            Self::De => "Version ansehen",
            Self::Es => "Ver versión",
            Self::Fr => "Voir la version",
            Self::Ja => "リリースを表示",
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
                "Another copy of Ollumo Media Server may be running. Quit the other copy or stop the app using this port, then try again.",
            ),
            (ErrorKind::AddrInUse, Self::De) => (
                format!("Port {port} wird bereits verwendet"),
                "Möglicherweise läuft Ollumo Media Server bereits. Beenden Sie die andere Kopie oder die App, die diesen Port verwendet, und versuchen Sie es erneut.",
            ),
            (ErrorKind::AddrInUse, Self::Es) => (
                format!("El puerto {port} ya está en uso"),
                "Es posible que Ollumo Media Server ya esté abierto. Cierra la otra copia o la app que usa este puerto y vuelve a intentarlo.",
            ),
            (ErrorKind::AddrInUse, Self::Fr) => (
                format!("Le port {port} est déjà utilisé"),
                "Ollumo Media Server est peut-être déjà ouvert. Quittez l’autre copie ou l’app qui utilise ce port, puis réessayez.",
            ),
            (ErrorKind::AddrInUse, Self::Ja) => (
                format!("ポート{port}はすでに使用中です"),
                "Ollumo Media Serverがすでに起動している可能性があります。別のコピーまたはこのポートを使用中のアプリを終了し、再試行してください。",
            ),
            (ErrorKind::PermissionDenied, Self::En) => (
                format!("Access to port {port} was denied"),
                "This computer doesn’t allow the app to use this port. Check your security settings, then choose Try again.",
            ),
            (ErrorKind::PermissionDenied, Self::De) => (
                format!("Zugriff auf Port {port} verweigert"),
                "Dieser Computer erlaubt der App nicht, diesen Port zu verwenden. Prüfen Sie die Sicherheitseinstellungen und wählen Sie dann „Erneut versuchen“.",
            ),
            (ErrorKind::PermissionDenied, Self::Es) => (
                format!("Acceso denegado al puerto {port}"),
                "Este ordenador no permite que la app use este puerto. Comprueba los ajustes de seguridad y elige «Volver a intentarlo».",
            ),
            (ErrorKind::PermissionDenied, Self::Fr) => (
                format!("Accès au port {port} refusé"),
                "Cet ordinateur n’autorise pas l’app à utiliser ce port. Vérifiez les réglages de sécurité, puis choisissez «\u{00a0}Réessayer\u{00a0}».",
            ),
            (ErrorKind::PermissionDenied, Self::Ja) => (
                format!("ポート{port}へのアクセスが拒否されました"),
                "このコンピュータでは、アプリによるこのポートの使用が許可されていません。セキュリティ設定を確認してから「再試行」を選んでください。",
            ),
            (_, Self::En) => (
                format!("Can’t open port {port}"),
                "Check your network settings, then choose Try again. See Technical details for the system error.",
            ),
            (_, Self::De) => (
                format!("Port {port} kann nicht geöffnet werden"),
                "Prüfen Sie die Netzwerkeinstellungen und wählen Sie dann „Erneut versuchen“. Den Systemfehler finden Sie unter „Technische Details“.",
            ),
            (_, Self::Es) => (
                format!("No se puede abrir el puerto {port}"),
                "Comprueba los ajustes de red y elige «Volver a intentarlo». Consulta el error del sistema en «Detalles técnicos».",
            ),
            (_, Self::Fr) => (
                format!("Impossible d’ouvrir le port {port}"),
                "Vérifiez les réglages réseau, puis choisissez «\u{00a0}Réessayer\u{00a0}». L’erreur système figure dans «\u{00a0}Détails techniques\u{00a0}».",
            ),
            (_, Self::Ja) => (
                format!("ポート{port}を開けません"),
                "ネットワーク設定を確認してから「再試行」を選んでください。システムエラーは「技術情報」に表示されます。",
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

/// Fixed strings, in the order English, German, Spanish, French, Japanese.
macro_rules! words {
    ($($name:ident: $en:expr, $de:expr, $es:expr, $fr:expr, $ja:expr;)*) => {
        impl Locale {
            $(pub fn $name(self) -> &'static str {
                match self {
                    Self::En => $en,
                    Self::De => $de,
                    Self::Es => $es,
                    Self::Fr => $fr,
                    Self::Ja => $ja,
                }
            })*
        }
    };
}

/// Strings built around names and numbers, in the same order. Each names its arguments.
macro_rules! phrases {
    ($($name:ident($($arg:ident),+): $en:literal, $de:literal, $es:literal, $fr:literal, $ja:literal;)*) => {
        impl Locale {
            $(pub fn $name(self, $($arg: impl std::fmt::Display),+) -> String {
                match self {
                    Self::En => format!($en),
                    Self::De => format!($de),
                    Self::Es => format!($es),
                    Self::Fr => format!($fr),
                    Self::Ja => format!($ja),
                }
            })*
        }
    };
}

words! {
    folders: "Folders", "Ordner", "Carpetas", "Dossiers", "フォルダ";
    add_folder: "Add folder", "Hinzufügen", "Añadir", "Ajouter", "追加";
    drop_here: "Drop a folder here", "Ordner hierher ziehen", "Suelta una carpeta aquí", "Déposez un dossier ici", "ここにフォルダをドロップ";
    or_drop: "or drop one here", "oder hierher ziehen", "o suelta una aquí", "ou déposez-en un ici", "またはここにドロップ";
    scan_changes: "Scan for changes", "Nach Änderungen suchen", "Buscar cambios", "Rechercher les modifications", "変更を確認";
    stop_sharing: "Stop sharing", "Freigabe beenden", "Dejar de compartir", "Arrêter le partage", "共有を停止";
    folder_missing: "Folder not found", "Ordner nicht gefunden", "Carpeta no encontrada", "Dossier introuvable", "フォルダが見つかりません";
    folder_unreadable: "Can’t be opened", "Nicht zugänglich", "No se puede abrir", "Inaccessible", "開けません";
    unplugged: "Drive unplugged", "Laufwerk getrennt", "Unidad desconectada", "Disque débranché", "ドライブ未接続";
    looking: "Looking for files…", "Suche nach Dateien …", "Buscando archivos…", "Recherche de fichiers…", "ファイルを検索中…";
    empty_folder: "No music or videos", "Keine Musik oder Videos", "Sin música ni vídeos", "Aucune musique ni vidéo", "音楽・ビデオなし";
    files_stay: "Your files stay where they are.", "Ihre Dateien bleiben, wo sie sind.", "Tus archivos se quedan donde están.", "Vos fichiers restent où ils sont.", "ファイルは元の場所に残ります。";
    can_drop: "You can also drop a folder in this window.", "Sie können Ordner auch in dieses Fenster ziehen.", "También puedes soltar una carpeta en esta ventana.", "Vous pouvez aussi déposer un dossier dans cette fenêtre.", "このウインドウにフォルダをドロップすることもできます。";
    undo: "Undo", "Rückgängig", "Deshacer", "Annuler", "元に戻す";
    done: "Done", "Fertig", "Listo", "Terminé", "完了";
    settings: "Settings", "Einstellungen", "Ajustes", "Réglages", "設定";
    connect_device: "Connect a device", "Gerät verbinden", "Conectar dispositivo", "Connecter un appareil", "デバイスを接続";
    paused: "Paused", "Pausiert", "En pausa", "En pause", "一時停止中";
    needs_new_code: "It’ll need a new code to reconnect.", "Für eine erneute Verbindung ist ein neuer Code nötig.", "Necesitará un código nuevo para volver a conectarse.", "Un nouveau code sera nécessaire pour se reconnecter.", "再接続には新しいコードが必要です。";
    connects_without_code: "It can still connect without a code.", "Dieses Gerät kann sich weiterhin ohne Code verbinden.", "Podrá seguir conectándose sin código.", "Cet appareil pourra toujours se connecter sans code.", "コードなしで引き続き接続できます。";
    disconnect_ok: "Disconnect", "Trennen", "Desconectar", "Déconnecter", "接続を解除";
    disconnect: "Disconnect…", "Trennen …", "Desconectar…", "Déconnecter…", "接続を解除…";
    ask_code: "Ask new devices for a code", "Code von neuen Geräten verlangen", "Pedir código a dispositivos nuevos", "Demander un code aux nouveaux appareils", "新しいデバイスにコードを要求";
    code_shown_here: "You’ll see it in this window.", "Er erscheint in diesem Fenster.", "Aparecerá en esta ventana.", "Il s’affiche dans cette fenêtre.", "このウインドウに表示されます。";
    anyone_connects: "Anyone on this network can connect.", "Jeder in diesem Netzwerk kann sich verbinden.", "Cualquiera en esta red puede conectarse.", "Tout le monde sur ce réseau peut se connecter.", "このネットワーク上の誰でも接続できます。";
    step_open: "Open MiniMoon or Ollumo", "MiniMoon oder Ollumo öffnen", "Abre MiniMoon u Ollumo", "Ouvrez MiniMoon ou Ollumo", "MiniMoonまたはOllumoを開く";
    step_open_hint: "On a device on this network.", "Auf einem Gerät in diesem Netzwerk.", "En un dispositivo de esta red.", "Sur un appareil de ce réseau.", "このネットワーク上のデバイスで開きます。";
    step_choose_hint: "It’s in the app’s list of servers.", "In der Serverliste der App.", "Está en la lista de servidores.", "Dans la liste des serveurs.", "アプリのサーバ一覧にあります。";
    step_code: "Enter the code", "Code eingeben", "Introduce el código", "Saisissez le code", "コードを入力";
    step_code_hint: "It appears in this window.", "Er erscheint in diesem Fenster.", "Aparece en esta ventana.", "Il s’affiche dans cette fenêtre.", "このウインドウに表示されます。";
    step_play: "Start playing", "Wiedergabe starten", "Empieza a reproducir", "Lancez la lecture", "再生を開始";
    step_play_hint: "You don’t need a code.", "Sie brauchen keinen Code.", "No necesitas un código.", "Aucun code nécessaire.", "コードは不要です。";
    type_this: "Not in the list? Type this in:", "Nicht in der Liste? Geben Sie diese Adresse ein:", "¿No está en la lista? Escribe esta dirección:", "Absent de la liste\u{00a0}? Saisissez cette adresse\u{00a0}:", "一覧にない場合はこちらを入力：";
    copy: "Copy", "Kopieren", "Copiar", "Copier", "コピー";
    copied: "Copied", "Kopiert", "Copiado", "Copié", "コピー済み";
    not_yours: "Not one of yours?", "Nicht Ihr Gerät?", "¿No es tuyo?", "Pas le vôtre\u{00a0}?", "心当たりがない場合";
    dismiss_code: "Dismiss code", "Code verwerfen", "Descartar código", "Ignorer le code", "コードを閉じる";
    unreadable_file: "Shared, but its title and cover couldn’t be read.", "Freigegeben, aber Titel und Cover konnten nicht gelesen werden.", "Se comparte, pero no se pudieron leer el título ni la carátula.", "Partagé, mais le titre et la pochette sont illisibles.", "共有中ですが、タイトルとカバーを読み取れませんでした。";
    choose_what: "Choose what to share", "Was möchten Sie freigeben?", "Elige qué compartir", "Que souhaitez-vous partager\u{00a0}?", "共有するフォルダを選択";
    music: "Music", "Musik", "Música", "Musique", "ミュージック";
    share: "Share", "Freigeben", "Compartir", "Partager", "共有";
    another_folder: "Another folder", "Anderer Ordner", "Otra carpeta", "Autre dossier", "別のフォルダ";
    another_folder_hint: "Choose one, or drop it in this window.", "Auswählen oder hierher ziehen.", "Elige una o suéltala en esta ventana.", "Choisissez-en un ou déposez-le ici.", "選択するか、ここにドロップします。";
    choose: "Choose…", "Auswählen …", "Elegir…", "Choisir…", "選択…";
    files_stay_here: "Your files stay on this computer.", "Ihre Dateien bleiben auf diesem Computer.", "Tus archivos se quedan en este ordenador.", "Vos fichiers restent sur cet ordinateur.", "ファイルはこのコンピュータに残ります。";
    who_connects: "Who can connect?", "Wer darf sich verbinden?", "¿Quién puede conectarse?", "Qui peut se connecter\u{00a0}?", "接続できるデバイス";
    anyone: "Anyone on this network", "Jeder in diesem Netzwerk", "Cualquiera en esta red", "Tout le monde sur ce réseau", "このネットワーク上の全員";
    anyone_hint: "Devices connect without a code.", "Geräte verbinden sich ohne Code.", "Los dispositivos se conectan sin código.", "Les appareils se connectent sans code.", "コードなしで接続できます。";
    approved: "Only devices I approve", "Nur zugelassene Geräte", "Solo los dispositivos que apruebe", "Seulement les appareils que j’approuve", "許可したデバイスのみ";
    approved_hint: "Each device enters a code once.", "Jedes Gerät gibt einmal einen Code ein.", "Cada dispositivo introduce un código una vez.", "Chaque appareil saisit un code une fois.", "各デバイスで一度だけコードを入力します。";
    change_any_time: "You can change this at any time.", "Sie können dies jederzeit ändern.", "Puedes cambiarlo cuando quieras.", "Modifiable à tout moment.", "いつでも変更できます。";
    name: "Name", "Name", "Nombre", "Nom", "名前";
    name_hint: "Devices see this name.", "Geräte sehen diesen Namen.", "Los dispositivos ven este nombre.", "Les appareils voient ce nom.", "デバイスに表示される名前です。";
    at_login: "Start when I log in", "Bei der Anmeldung starten", "Abrir al iniciar sesión", "Lancer à l’ouverture de session", "ログイン時に起動";
    at_login_hint: "Sharing starts automatically.", "Die Freigabe startet automatisch.", "Empieza a compartir automáticamente.", "Le partage démarre automatiquement.", "自動的に共有を開始します。";
    approve_login: "Allow Ollumo Media Server to open at login in your computer’s settings.", "Erlauben Sie Ollumo Media Server in den Systemeinstellungen den Start bei der Anmeldung.", "Permite en los ajustes del sistema que Ollumo Media Server se abra al iniciar sesión.", "Autorisez Ollumo Media Server à s’ouvrir à l’ouverture de session dans les réglages système.", "システム設定で、Ollumo Media Serverのログイン時の起動を許可してください。";
    never_sleep: "Never sleep", "Nie in den Ruhezustand", "No entrar en reposo", "Ne jamais mettre en veille", "スリープしない";
    never_sleep_hint: "This computer already stays awake while something plays.", "Während der Wiedergabe bleibt der Computer ohnehin wach.", "Este ordenador ya sigue activo mientras se reproduce algo.", "Cet ordinateur reste déjà actif pendant la lecture.", "再生中はオフでもスリープしません。";
    troubleshooting: "Troubleshooting", "Fehlerbehebung", "Solución de problemas", "Dépannage", "トラブルシューティング";
    cant_find: "A device can’t find this server", "Ein Gerät findet diesen Server nicht", "Un dispositivo no encuentra el servidor", "Un appareil ne trouve pas le serveur", "デバイスからサーバが見つからない";
    type_address: "Type this address into the app.", "Geben Sie diese Adresse in der App ein.", "Escribe esta dirección en la app.", "Saisissez cette adresse dans l’app.", "アプリにこのアドレスを入力します。";
    something_wrong: "Something’s missing or wrong", "Etwas fehlt oder stimmt nicht", "Falta algo o hay un error", "Fichiers manquants ou incorrects", "不足や情報の誤りがある";
    something_wrong_hint: "Look for new files, or read every file again to fix titles and covers.", "Nach neuen Dateien suchen oder alle neu einlesen, um Titel und Cover zu korrigieren.", "Busca archivos nuevos o vuelve a leerlos todos para corregir títulos y carátulas.", "Recherchez les nouveaux fichiers ou relisez tout pour corriger les titres et pochettes.", "新しいファイルを探すか、すべて読み直してタイトルとカバーを修正します。";
    look_for_new: "Look for new files", "Neue Dateien suchen", "Buscar archivos nuevos", "Chercher de nouveaux fichiers", "新しいファイルを検索";
    read_all: "Read all again", "Alle neu einlesen", "Releer todos", "Tout relire", "すべて再読み込み";
    not_running: "Not running", "Läuft nicht", "No está en marcha", "Arrêté", "停止中";
    nothing_shared: "Nothing shared yet", "Noch nichts freigegeben", "Aún no compartes nada", "Rien n’est encore partagé", "まだ何も共有していません";
    paused_status: "Paused. Devices can’t play until you resume.", "Pausiert. Geräte können erst wieder abspielen, wenn Sie fortsetzen.", "En pausa. Reanuda para que los dispositivos puedan reproducir.", "En pause. Reprenez le partage pour permettre la lecture.", "一時停止中。再開するまで再生できません。";
    pause: "Pause", "Pausieren", "Pausar", "Pause", "一時停止";
    enter_code: "Enter this code on that device.", "Code auf dem Gerät eingeben.", "Usa este código en ese dispositivo.", "Saisissez ce code sur cet appareil.", "このコードをデバイスに入力します。";
    resume: "Resume", "Fortsetzen", "Reanudar", "Reprendre", "再開";
    open_window: "Open window", "Fenster öffnen", "Abrir ventana", "Ouvrir la fenêtre", "ウインドウを開く";
    quit: "Quit", "Beenden", "Salir", "Quitter", "終了";
    saved_note: "Your folders and paired devices are saved.", "Ihre Ordner und Geräte bleiben gespeichert.", "Tus carpetas y dispositivos siguen guardados.", "Vos dossiers et appareils restent enregistrés.", "フォルダとデバイスの設定は保存されています。";
    port: "Port", "Port", "Puerto", "Port", "ポート";
    error: "Error", "Fehler", "Error", "Erreur", "エラー";
    version: "Version", "Version", "Versión", "Version", "バージョン";
    then_retry: "Then choose Try again.", "Wählen Sie danach „Erneut versuchen“.", "Después, elige «Volver a intentarlo».", "Puis choisissez «\u{00a0}Réessayer\u{00a0}».", "その後、「再試行」を選びます。";
    another_port: "Or use another port", "Oder einen anderen Port verwenden", "O usa otro puerto", "Ou utilisez un autre port", "または別のポートを使用";
    another_port_hint: "Devices will still find this server by name.", "Geräte finden den Server über den Namen wieder.", "Los dispositivos seguirán encontrando el servidor por su nombre.", "Les appareils retrouveront le serveur par son nom.", "デバイスは名前で再びサーバを見つけます。";
    other_copy_hint: "If Ollumo Media Server is already running, quit it.", "Falls Ollumo Media Server bereits läuft, beenden Sie die andere Kopie.", "Si Ollumo Media Server ya está abierto, ciérralo.", "Si Ollumo Media Server est déjà ouvert, quittez-le.", "Ollumo Media Serverがすでに起動している場合は終了してください。";
    already_running: "Ollumo Media Server is already running", "Ollumo Media Server läuft bereits", "Ollumo Media Server ya está abierto", "Ollumo Media Server est déjà ouvert", "Ollumo Media Serverはすでに起動しています";
    already_running_hint: "That copy is sharing your folders.", "Die andere Kopie gibt Ihre Ordner frei.", "Esa copia ya comparte tus carpetas.", "L’autre copie partage vos dossiers.", "別のコピーがフォルダを共有しています。";
    use_this_copy: "To use this window instead, quit that copy", "Um dieses Fenster zu nutzen, beenden Sie die andere Kopie", "Para usar esta ventana, cierra esa copia", "Pour utiliser cette fenêtre, quittez l’autre copie", "このウインドウを使うには、別のコピーを終了してください";
}

// Where the desktop shows small icons, and what it calls its file manager and video folder.
#[cfg(target_os = "macos")]
words! {
    look_for_copy: "Look for another copy in the menu bar", "In der Menüleiste nach einer anderen Kopie suchen", "Busca otra copia en la barra de menús", "Cherchez une autre copie dans la barre des menus", "メニューバーで別のコピーを探す";
    show_in_files: "Show in Finder", "Im Finder anzeigen", "Mostrar en el Finder", "Afficher dans le Finder", "Finderに表示";
    videos_folder: "Movies", "Filme", "Películas", "Vidéos", "ムービー";
}
#[cfg(windows)]
words! {
    look_for_copy: "Look for another copy near the clock", "Neben der Uhr nach einer anderen Kopie suchen", "Busca otra copia junto al reloj", "Cherchez une autre copie près de l’horloge", "時計の近くで別のコピーを探す";
    show_in_files: "Show in Explorer", "Im Explorer anzeigen", "Mostrar en el Explorador", "Afficher dans l’Explorateur", "エクスプローラーで表示";
    videos_folder: "Videos", "Videos", "Vídeos", "Vidéos", "ビデオ";
}
#[cfg(not(any(target_os = "macos", windows)))]
words! {
    look_for_copy: "Look for another copy", "Nach einer anderen Kopie suchen", "Busca otra copia", "Cherchez une autre copie", "別のコピーを探す";
    show_in_files: "Show in Files", "In Dateien anzeigen", "Mostrar en Archivos", "Afficher dans Fichiers", "ファイルで表示";
    videos_folder: "Videos", "Videos", "Vídeos", "Vidéos", "ビデオ";
}

phrases! {
    plug_in(drive): "Plug in “{drive}”", "„{drive}“ anschließen", "Conecta «{drive}»", "Branchez «\u{00a0}{drive}\u{00a0}»", "「{drive}」を接続";
    drive_unplugged(name): "The drive with {name} is unplugged", "Das Laufwerk mit {name} ist getrennt", "La unidad con {name} está desconectada", "Le disque contenant {name} est débranché", "{name}のドライブが未接続です";
    folder_unavailable(name): "{name} isn’t available", "{name} ist nicht verfügbar", "{name} no está disponible", "{name} n’est pas disponible", "{name}は利用できません";
    read_of(done, total): "{done} of {total} read", "{done} von {total} gelesen", "{done} de {total} leídos", "{done} sur {total} lus", "{total}件中{done}件を読み込み済み";
    stopped_sharing(name): "Stopped sharing {name}.", "{name} wird nicht mehr freigegeben.", "{name} ya no se comparte.", "{name} n’est plus partagé.", "{name}の共有を停止しました。";
    playing(title): "Playing {title}", "Spielt {title}", "Reproduciendo {title}", "Lecture\u{00a0}: {title}", "{title}を再生中";
    count_of(done, total): "{done} of {total}", "{done} von {total}", "{done} de {total}", "{done} sur {total}", "{total}件中{done}件";
    unreadable_count(n): "{n} unreadable", "{n} unlesbar", "{n} ilegibles", "{n} illisibles", "{n}件読み取り不可";
    playing_on(device): "Playing on {device}", "Wiedergabe auf {device}", "Reproduciendo en {device}", "Lecture sur {device}", "{device}で再生中";
    app_on(app, platform): "{app} on {platform}", "{app} auf {platform}", "{app} en {platform}", "{app} sur {platform}", "{platform}の{app}";
    device_at(address): "Device at {address}", "Gerät {address}", "Dispositivo {address}", "Appareil {address}", "デバイス {address}";
    disconnect_title(name): "Disconnect {name}?", "{name} trennen?", "¿Desconectar {name}?", "Déconnecter {name}\u{00a0}?", "{name}の接続を解除しますか？";
    choose_server(name): "Choose {name}", "{name} auswählen", "Elige {name}", "Choisissez {name}", "{name}を選ぶ";
    wants_to_connect(name): "{name} wants to connect", "{name} möchte sich verbinden", "{name} quiere conectarse", "{name} veut se connecter", "{name}が接続しようとしています";
    code_label(code): "Code {code}", "Code {code}", "Código {code}", "Code {code}", "コード {code}";
    time_left(time): "{time} left", "Noch {time}", "Quedan {time}", "Encore {time}", "残り{time}";
    rest_is_shared(name): "Everything else in {name} is shared.", "Alles andere in {name} ist freigegeben.", "Todo lo demás en {name} se comparte.", "Tout le reste dans {name} est partagé.", "{name}のその他のファイルはすべて共有されています。";
    rename_title(name): "Rename {name}", "{name} umbenennen", "Renombrar {name}", "Renommer {name}", "{name}の名前を変更";
    options_for(name): "Options for {name}", "Optionen für {name}", "Opciones de {name}", "Options pour {name}", "{name}のオプション";
    share_folder(name): "Share {name}", "{name} freigeben", "Compartir {name}", "Partager {name}", "{name}を共有";
    quit_port_app(port): "Quit any other app using port {port}", "Andere App beenden, die Port {port} verwendet", "Cierra cualquier otra app que use el puerto {port}", "Quittez toute autre app utilisant le port {port}", "ポート{port}を使用中の他のアプリを終了";
    use_port(port): "Use {port}", "{port} verwenden", "Usar {port}", "Utiliser {port}", "{port}を使用";
    this_version(version): "Version {version}", "Version {version}", "Versión {version}", "Version {version}", "バージョン {version}";
    update_ready(version): "Version {version} is available.", "Version {version} ist verfügbar.", "La versión {version} está disponible.", "La version {version} est disponible.", "バージョン{version}を利用できます。";
}

impl Locale {
    fn count(self, n: usize, [one, many]: [&str; 2]) -> String {
        match self {
            Self::Ja => format!("{}{many}", self.number(n)),
            _ => format!(
                "{} {}",
                self.number(n),
                if self.is_singular(n) { one } else { many }
            ),
        }
    }
    pub fn songs(self, n: usize) -> String {
        self.count(
            n,
            match self {
                Self::En => ["song", "songs"],
                Self::De => ["Titel", "Titel"],
                Self::Es => ["canción", "canciones"],
                Self::Fr => ["morceau", "morceaux"],
                Self::Ja => ["", "曲"],
            },
        )
    }
    /// Songs and videos, counted together.
    pub fn both(self, songs: String, videos: String) -> String {
        match self {
            Self::En => format!("{songs} and {videos}"),
            Self::De => format!("{songs} und {videos}"),
            Self::Es => format!("{songs} y {videos}"),
            Self::Fr => format!("{songs} et {videos}"),
            Self::Ja => format!("{songs}、{videos}"),
        }
    }

    pub fn videos(self, n: usize) -> String {
        self.count(
            n,
            match self {
                Self::En => ["video", "videos"],
                Self::De => ["Video", "Videos"],
                Self::Es => ["vídeo", "vídeos"],
                Self::Fr => ["vidéo", "vidéos"],
                Self::Ja => ["", "本のビデオ"],
            },
        )
    }
    pub fn unreadable_files(self, n: usize) -> String {
        self.count(
            n,
            match self {
                Self::En => ["unreadable file", "unreadable files"],
                Self::De => ["unlesbare Datei", "unlesbare Dateien"],
                Self::Es => ["archivo ilegible", "archivos ilegibles"],
                Self::Fr => ["fichier illisible", "fichiers illisibles"],
                Self::Ja => ["", "件が読み取り不可"],
            },
        )
    }
    pub fn couldnt_read(self, n: usize) -> String {
        let files = self.files(n);
        match self {
            Self::En => format!("{files} couldn’t be read"),
            Self::De if n == 1 => format!("{files} konnte nicht gelesen werden"),
            Self::De => format!("{files} konnten nicht gelesen werden"),
            Self::Es if n == 1 => format!("No se pudo leer {files}"),
            Self::Es => format!("No se pudieron leer {files}"),
            Self::Fr if n <= 1 => format!("{files} n’a pas pu être lu"),
            Self::Fr => format!("{files} n’ont pas pu être lus"),
            Self::Ja => format!("{files}を読み取れませんでした"),
        }
    }
    pub fn sharing_folders(self, n: usize) -> String {
        let count = self.number(n);
        match self {
            Self::En if n == 1 => "Sharing 1 folder".into(),
            Self::En => format!("Sharing {count} folders"),
            Self::De => format!("{count} Ordner freigegeben"),
            Self::Es if n == 1 => "Compartiendo 1 carpeta".into(),
            Self::Es => format!("Compartiendo {count} carpetas"),
            Self::Fr if self.is_singular(n) => format!("{count} dossier partagé"),
            Self::Fr => format!("{count} dossiers partagés"),
            Self::Ja => format!("{count}個のフォルダを共有中"),
        }
    }
    pub fn devices_playing(self, n: usize) -> String {
        let count = self.number(n);
        match self {
            Self::En if n == 1 => "Playing on 1 device".into(),
            Self::En => format!("Playing on {count} devices"),
            Self::De if n == 1 => "Wiedergabe auf 1 Gerät".into(),
            Self::De => format!("Wiedergabe auf {count} Geräten"),
            Self::Es if n == 1 => "Reproduciendo en 1 dispositivo".into(),
            Self::Es => format!("Reproduciendo en {count} dispositivos"),
            Self::Fr if n == 1 => "Lecture sur 1 appareil".into(),
            Self::Fr => format!("Lecture sur {count} appareils"),
            Self::Ja => format!("{count}台で再生中"),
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
            Self::De => "Wird installiert …",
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
            Self::De => "Warten auf Ende der Wiedergabe",
            Self::Es => "Esperando a que termine la reproducción",
            Self::Fr => "En attente de la fin de la lecture",
            Self::Ja => "再生の終了を待っています",
        }
    }
    pub fn install_failed(self, error: &dyn std::fmt::Display) -> String {
        let message = match self {
            Self::En => "Couldn’t install the update.",
            Self::De => "Das Update konnte nicht installiert werden.",
            Self::Es => "No se pudo instalar la actualización.",
            Self::Fr => "Impossible d’installer la mise à jour.",
            Self::Ja => "アップデートをインストールできませんでした。",
        };
        format!("{message}\n{error}")
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    thread_local! {
        /// Tests read English unless they choose another language.
        pub static LOCALE: std::cell::Cell<Option<Locale>> =
            const { std::cell::Cell::new(Some(Locale::En)) };
    }

    #[test]
    fn groups_large_file_counts() {
        assert_eq!(Locale::En.files(0), "0 files");
        assert_eq!(Locale::En.files(1), "1 file");
        assert_eq!(Locale::En.files(1234567), "1,234,567 files");
        assert_eq!(Locale::De.files(1234), "1.234 Dateien");
        assert_eq!(Locale::Fr.files(0), "0 fichier");
        assert_eq!(Locale::Fr.files(1), "1 fichier");
        assert_eq!(Locale::Fr.files(2), "2 fichiers");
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
