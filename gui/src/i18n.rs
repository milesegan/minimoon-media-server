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
            Self::Es => "Descartar",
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
    pub fn folder_name_label(self) -> &'static str {
        match self {
            Self::En => "Folder name",
            Self::De => "Ordnername",
            Self::Es => "Nombre de la carpeta",
            Self::Fr => "Nom du dossier",
            Self::Ja => "フォルダ名",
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
    drop_here: "Drop a folder here", "Ordner hierher ziehen", "Suelta una carpeta", "Déposez un dossier", "フォルダをドロップ";
    or_choose: "or choose one", "oder auswählen", "o elige una", "ou choisissez-en un", "または選択";
    scan_changes: "Scan for changes", "Nach Änderungen suchen", "Buscar cambios", "Rechercher les changements", "変更を確認";
    stop_sharing: "Stop sharing", "Freigabe beenden", "Dejar de compartir", "Arrêter le partage", "共有を停止";
    folder_missing: "Folder not found", "Nicht gefunden", "No se encuentra", "Dossier introuvable", "見つかりません";
    folder_unreadable: "Can’t be opened", "Nicht zugänglich", "No se puede abrir", "Inaccessible", "開けません";
    unplugged: "Drive unplugged", "Laufwerk getrennt", "Sin conectar", "Disque débranché", "ドライブ未接続";
    looking: "Looking for files…", "Suche Dateien …", "Buscando archivos…", "Recherche…", "ファイルを検索中…";
    empty_folder: "No music or videos", "Keine Musik oder Videos", "Sin música ni vídeos", "Ni musique ni vidéos", "音楽・ビデオなし";
    files_stay: "Your files stay where they are.", "Ihre Dateien bleiben, wo sie sind.", "Tus archivos se quedan donde están.", "Vos fichiers restent où ils sont.", "ファイルは元の場所に残ります。";
    can_drop: "You can also drop a folder in this window.", "Sie können Ordner auch in dieses Fenster ziehen.", "También puedes soltar una carpeta en esta ventana.", "Vous pouvez aussi déposer un dossier ici.", "このウインドウにフォルダをドロップすることもできます。";
    undo: "Undo", "Rückgängig", "Deshacer", "Annuler", "元に戻す";
    done: "Done", "Fertig", "Listo", "Terminé", "完了";
    settings: "Settings", "Einstellungen", "Ajustes", "Réglages", "設定";
    connect_device: "Connect a device", "Gerät verbinden", "Conectar dispositivo", "Connecter un appareil", "デバイスを接続";
    paused: "Paused", "Pausiert", "En pausa", "En pause", "一時停止中";
    needs_new_code: "It needs a new code to come back.", "Es braucht dann einen neuen Code.", "Necesitará un código nuevo para volver.", "Il lui faudra un nouveau code pour revenir.", "再接続には新しいコードが必要です。";
    connects_without_code: "It can still connect without a code.", "Es kann sich weiter ohne Code verbinden.", "Aún podrá conectarse sin código.", "Il pourra toujours se connecter sans code.", "コードなしで引き続き接続できます。";
    connect_button: "Connect a device", "Verbinden", "Conectar", "Connecter", "接続";
    disconnect_ok: "Disconnect", "Trennen", "Desconectar", "Déconnecter", "接続を解除";
    disconnect: "Disconnect…", "Trennen …", "Desconectar…", "Déconnecter…", "接続を解除…";
    ask_code: "Ask new devices for a code", "Code von neuen Geräten verlangen", "Pedir un código a los nuevos", "Demander un code aux nouveaux", "新しいデバイスにコードを要求";
    code_shown_here: "You’ll see it in this window.", "Er erscheint in diesem Fenster.", "Aparecerá en esta ventana.", "Il s’affiche dans cette fenêtre.", "このウインドウに表示されます。";
    anyone_connects: "Anyone here can connect.", "Jeder hier kann sich verbinden.", "Cualquiera aquí puede conectarse.", "Tout le monde ici peut se connecter.", "誰でも接続できます。";
    step_open: "Open MiniMoon or Matinee", "MiniMoon oder Matinee öffnen", "Abre MiniMoon o Matinee", "Ouvrez MiniMoon ou Matinee", "MiniMoonかMatineeを開く";
    step_open_hint: "On a device on this network.", "Auf einem Gerät in diesem Netzwerk.", "En un dispositivo de esta red.", "Sur un appareil de ce réseau.", "このネットワーク上のデバイスで。";
    step_choose_hint: "It’s in the app’s list of servers.", "In der Serverliste der App.", "Está en la lista de servidores.", "Dans la liste des serveurs.", "アプリのサーバ一覧にあります。";
    step_code: "Enter the code", "Code eingeben", "Introduce el código", "Saisissez le code", "コードを入力";
    step_code_hint: "It appears in this window.", "Er erscheint in diesem Fenster.", "Aparece en esta ventana.", "Il s’affiche dans cette fenêtre.", "このウインドウに表示されます。";
    step_play: "Start playing", "Wiedergabe starten", "Empieza a reproducir", "Lancez la lecture", "再生を開始";
    step_play_hint: "You don’t need a code.", "Sie brauchen keinen Code.", "No necesitas un código.", "Aucun code nécessaire.", "コードは不要です。";
    type_this: "Not in the list? Type this in:", "Nicht in der Liste? Geben Sie ein:", "¿No está en la lista? Escribe:", "Absent de la liste ? Saisissez :", "一覧にない場合は入力：";
    copy: "Copy", "Kopieren", "Copiar", "Copier", "コピー";
    copied: "Copied", "Kopiert", "Copiado", "Copié", "コピー済み";
    not_yours: "Not one of yours?", "Nicht Ihr Gerät?", "¿No es tuyo?", "Pas le vôtre ?", "心当たりがない場合";
    dismiss_code: "Dismiss code", "Code verwerfen", "Descartar código", "Ignorer le code", "コードを閉じる";
    unreadable_file: "Shared, but its title and cover couldn’t be read.", "Freigegeben, aber Titel und Cover sind nicht lesbar.", "Se comparte, pero no se pudieron leer su título ni su carátula.", "Partagé, mais son titre et sa pochette sont illisibles.", "共有中ですが、タイトルとカバーを読み取れませんでした。";
    choose_what: "Choose what to share", "Was möchten Sie freigeben?", "Elige qué compartir", "Choisissez quoi partager", "共有するものを選択";
    music: "Music", "Musik", "Música", "Musique", "ミュージック";
    share: "Share", "Freigeben", "Compartir", "Partager", "共有";
    another_folder: "Another folder", "Anderer Ordner", "Otra carpeta", "Un autre dossier", "別のフォルダ";
    another_folder_hint: "Choose it, or drop it in this window.", "Auswählen oder in dieses Fenster ziehen.", "Elígela o suéltala en esta ventana.", "Choisissez-le ou déposez-le ici.", "選択するか、ここにドロップします。";
    choose: "Choose…", "Auswählen …", "Elegir…", "Choisir…", "選択…";
    files_stay_here: "Your files stay on this computer.", "Ihre Dateien bleiben auf diesem Computer.", "Tus archivos se quedan en este ordenador.", "Vos fichiers restent sur cet ordinateur.", "ファイルはこのコンピュータに残ります。";
    who_connects: "Who can connect?", "Wer darf sich verbinden?", "¿Quién puede conectarse?", "Qui peut se connecter ?", "接続できるデバイス";
    anyone: "Anyone on this network", "Jeder in diesem Netzwerk", "Cualquiera en esta red", "Tout le monde sur ce réseau", "このネットワークの全員";
    anyone_hint: "Devices connect without a code.", "Geräte verbinden sich ohne Code.", "Los dispositivos se conectan sin código.", "Les appareils se connectent sans code.", "コードなしで接続できます。";
    approved: "Only devices I approve", "Nur zugelassene Geräte", "Solo los que apruebe", "Seulement ceux que j’approuve", "許可したデバイスのみ";
    approved_hint: "Each enters a code once.", "Jedes gibt einmal einen Code ein.", "Cada uno introduce un código una vez.", "Chacun saisit un code une fois.", "最初に一度だけコードを入力します。";
    change_any_time: "You can change this at any time.", "Sie können dies jederzeit ändern.", "Puedes cambiarlo cuando quieras.", "Modifiable à tout moment.", "いつでも変更できます。";
    name: "Name", "Name", "Nombre", "Nom", "名前";
    name_hint: "Devices see this name.", "Geräte sehen diesen Namen.", "Los dispositivos ven este nombre.", "Les appareils voient ce nom.", "デバイスに表示される名前です。";
    at_login: "Start when I log in", "Bei der Anmeldung starten", "Abrir al iniciar sesión", "Lancer à l’ouverture de session", "ログイン時に起動";
    at_login_hint: "Sharing starts by itself.", "Die Freigabe beginnt von selbst.", "Se empieza a compartir automáticamente.", "Le partage démarre tout seul.", "自動的に共有を開始します。";
    approve_login: "Allow MiniMoon Media Server to open at login in your computer’s settings.", "Erlauben Sie MiniMoon Media Server in den Systemeinstellungen den Start bei der Anmeldung.", "Permite en los ajustes del sistema que MiniMoon Media Server se abra al iniciar sesión.", "Autorisez MiniMoon Media Server à s’ouvrir au démarrage dans les réglages système.", "システム設定で、MiniMoon Media Serverのログイン時の起動を許可してください。";
    never_sleep: "Never sleep", "Nie in den Ruhezustand", "No entrar en reposo", "Ne jamais mettre en veille", "スリープしない";
    never_sleep_hint: "It always stays awake while something plays.", "Bei der Wiedergabe bleibt der Computer immer wach.", "Siempre sigue activo mientras se reproduce algo.", "Il reste toujours actif pendant une lecture.", "再生中は常にスリープしません。";
    troubleshooting: "Troubleshooting", "Fehlerbehebung", "Solución de problemas", "Dépannage", "トラブルシューティング";
    cant_find: "A device can’t find it", "Ein Gerät findet ihn nicht", "Un dispositivo no lo encuentra", "Un appareil ne le trouve pas", "デバイスから見つからない";
    type_address: "Type this address into the app.", "Geben Sie diese Adresse in der App ein.", "Escribe esta dirección en la app.", "Saisissez cette adresse dans l’app.", "アプリにこのアドレスを入力します。";
    something_wrong: "Something’s missing or wrong", "Etwas fehlt oder stimmt nicht", "Falta algo o está mal", "Il manque quelque chose", "不足や間違いがある";
    something_wrong_hint: "Look for new files, or read every file again to fix titles and covers.", "Nach neuen Dateien suchen oder alle neu einlesen, um Titel und Cover zu korrigieren.", "Busca archivos nuevos o vuelve a leerlos todos para corregir títulos y carátulas.", "Cherchez les nouveaux fichiers ou relisez tout pour corriger titres et pochettes.", "新しいファイルを探すか、すべて読み直してタイトルとカバーを修正します。";
    look_for_new: "Look for new", "Neue suchen", "Buscar nuevos", "Nouveaux", "新規を検索";
    read_all: "Read all again", "Alle neu einlesen", "Leer todos", "Tout relire", "すべて再読込";
    not_running: "Not running", "Läuft nicht", "No está en marcha", "Arrêté", "停止しています";
    nothing_shared: "Nothing shared yet", "Noch nichts freigegeben", "Aún no compartes nada", "Rien n’est partagé", "まだ何も共有していません";
    paused_status: "Paused. Devices can’t play until you resume.", "Pausiert. Geräte können erst wieder abspielen, wenn Sie fortsetzen.", "En pausa. Los dispositivos no pueden reproducir hasta que reanudes.", "En pause. Reprenez pour que les appareils puissent lire.", "一時停止中。再開するまで再生できません。";
    sharing_status: "Sharing on this network", "Freigabe in diesem Netzwerk", "Compartiendo en esta red", "Partage sur ce réseau", "このネットワークで共有中";
    pause: "Pause", "Pausieren", "Pausar", "Pause", "一時停止";
    resume: "Resume", "Fortsetzen", "Reanudar", "Reprendre", "再開";
    open_window: "Open window", "Fenster öffnen", "Abrir ventana", "Ouvrir la fenêtre", "ウインドウを開く";
    quit: "Quit", "Beenden", "Salir", "Quitter", "終了";
    nothing_playing: "Nothing is playing.", "Zurzeit wird nichts abgespielt.", "No se está reproduciendo nada.", "Aucune lecture en cours.", "再生中のものはありません。";
    saved_note: "Your folders and paired devices are saved.", "Ihre Ordner und Geräte bleiben gespeichert.", "Tus carpetas y dispositivos están guardados.", "Vos dossiers et appareils sont enregistrés.", "フォルダとデバイスの設定は保存されています。";
    port: "Port", "Port", "Puerto", "Port", "ポート";
    error: "Error", "Fehler", "Error", "Erreur", "エラー";
    version: "Version", "Version", "Versión", "Version", "バージョン";
    then_retry: "Then choose Try again.", "Wählen Sie danach „Erneut versuchen“.", "Después, elige Volver a intentarlo.", "Puis choisissez Réessayer.", "その後「再試行」を選びます。";
    another_port: "Or use another port", "Oder einen anderen Port verwenden", "O usa otro puerto", "Ou utilisez un autre port", "または別のポートを使用";
    another_port_hint: "Devices will find it again by name.", "Geräte finden ihn über den Namen wieder.", "Los dispositivos lo encontrarán por su nombre.", "Les appareils le retrouveront par son nom.", "デバイスは名前で再び見つけます。";
    other_copy_hint: "If MiniMoon Media Server is already running, quit it.", "Falls MiniMoon Media Server schon läuft, beenden Sie es.", "Si MiniMoon Media Server ya está abierto, ciérralo.", "Si MiniMoon Media Server est déjà ouvert, quittez-le.", "すでに起動している場合は終了してください。";
    already_running: "MiniMoon Media Server is already running", "MiniMoon Media Server läuft bereits", "MiniMoon Media Server ya está abierto", "MiniMoon Media Server est déjà ouvert", "MiniMoon Media Serverはすでに起動しています";
    already_running_hint: "That copy is sharing your folders.", "Diese Kopie gibt Ihre Ordner frei.", "Esa copia ya comparte tus carpetas.", "Cette copie partage vos dossiers.", "そちらがフォルダを共有しています。";
    use_this_copy: "To use this window instead, quit that copy", "Um dieses Fenster zu nutzen, beenden Sie die andere Kopie", "Para usar esta ventana, cierra esa copia", "Pour utiliser cette fenêtre, quittez l’autre copie", "このウインドウを使うには、そちらを終了してください";
}

// Where the desktop shows small icons, and what it calls its file manager and video folder.
#[cfg(target_os = "macos")]
words! {
    look_for_copy: "Look for another copy in the menu bar", "In der Menüleiste nach einer anderen Kopie suchen", "Busca otra copia en la barra de menús", "Cherchez une autre copie dans la barre des menus", "メニューバーで別のコピーを探す";
    show_in_files: "Show in Finder", "Im Finder zeigen", "Mostrar en el Finder", "Afficher dans le Finder", "Finderに表示";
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
    plug_in(drive): "Plug in “{drive}”", "„{drive}“ anschließen", "Conecta «{drive}»", "Branchez « {drive} »", "「{drive}」を接続";
    drive_unplugged(name): "The drive with {name} is unplugged", "Das Laufwerk mit {name} ist getrennt", "La unidad con {name} está desconectada", "Le disque contenant {name} est débranché", "{name}のドライブが未接続です";
    folder_unavailable(name): "{name} isn’t available", "{name} ist nicht verfügbar", "{name} no está disponible", "{name} n’est pas disponible", "{name}は利用できません";
    read_of(done, total): "{done} of {total} read", "{done} von {total} gelesen", "{done} de {total} leídos", "{done} sur {total} lus", "{total}件中{done}件";
    stopped_sharing(name): "Stopped sharing {name}.", "{name} wird nicht mehr freigegeben.", "{name} ya no se comparte.", "{name} n’est plus partagé.", "{name}の共有を停止しました。";
    playing(title): "Playing {title}", "Spielt {title}", "Reproduce {title}", "Lit {title}", "{title}を再生中";
    count_of(done, total): "{done} of {total}", "{done} von {total}", "{done} de {total}", "{done} sur {total}", "{total}件中{done}件";
    unreadable_count(n): "{n} unreadable", "{n} unlesbar", "{n} ilegibles", "{n} illisibles", "{n}件読み取り不可";
    playing_on(device): "Playing on {device}", "Wiedergabe auf {device}", "Se reproduce en {device}", "Lecture sur {device}", "{device}で再生中";
    app_on(app, platform): "{app} on {platform}", "{app} auf {platform}", "{app} en {platform}", "{app} sur {platform}", "{platform}の{app}";
    device_at(address): "Device at {address}", "Gerät {address}", "Dispositivo {address}", "Appareil {address}", "デバイス {address}";
    disconnect_title(name): "Disconnect {name}?", "{name} trennen?", "¿Desconectar {name}?", "Déconnecter {name} ?", "{name}の接続を解除しますか？";
    choose_server(name): "Choose {name}", "{name} auswählen", "Elige {name}", "Choisissez {name}", "{name}を選ぶ";
    wants_to_connect(name): "{name} wants to connect", "{name} möchte sich verbinden", "{name} quiere conectarse", "{name} veut se connecter", "{name}が接続を求めています";
    enter_code_in(app): "Enter this code in {app}.", "Geben Sie diesen Code in {app} ein.", "Introduce este código en {app}.", "Saisissez ce code dans {app}.", "{app}にこのコードを入力してください。";
    code_label(code): "Code {code}", "Code {code}", "Código {code}", "Code {code}", "コード {code}";
    time_left(time): "{time} left", "Noch {time}", "Quedan {time}", "Encore {time}", "残り{time}";
    rest_is_shared(name): "Everything else in {name} is shared.", "Alles andere in {name} ist freigegeben.", "Todo lo demás de {name} se comparte.", "Tout le reste de {name} est partagé.", "{name}のその他はすべて共有されています。";
    rename_title(name): "Rename {name}", "{name} umbenennen", "Renombrar {name}", "Renommer {name}", "{name}の名前を変更";
    options_for(name): "Options for {name}", "Optionen für {name}", "Opciones de {name}", "Options de {name}", "{name}のオプション";
    quit_port_app(port): "Quit any other app using port {port}", "Andere App beenden, die Port {port} verwendet", "Cierra cualquier otra app que use el puerto {port}", "Quittez toute autre app utilisant le port {port}", "ポート{port}を使用中のアプリを終了";
    use_port(port): "Use {port}", "{port} verwenden", "Usar {port}", "Utiliser {port}", "{port}を使用";
    this_version(version): "Version {version}", "Version {version}", "Versión {version}", "Version {version}", "バージョン {version}";
    update_ready(version): "Version {version} is available.", "Version {version} ist verfügbar.", "La versión {version} está disponible.", "La version {version} est disponible.", "バージョン{version}を利用できます。";
}

impl Locale {
    fn count(self, n: usize, [one, many]: [&str; 2]) -> String {
        match self {
            Self::Ja => format!("{}{many}", self.number(n)),
            _ => format!("{} {}", self.number(n), if n == 1 { one } else { many }),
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
            Self::Fr if n == 1 => format!("{files} n’a pas pu être lu"),
            Self::Fr => format!("{files} n’ont pas pu être lus"),
            Self::Ja => format!("{files}を読み取れませんでした"),
        }
    }
    pub fn devices_playing(self, n: usize) -> String {
        match self {
            Self::En if n == 1 => "Sharing, 1 device playing".into(),
            Self::En => format!("Sharing, {n} devices playing"),
            Self::De if n == 1 => "Freigabe aktiv, 1 Gerät spielt ab".into(),
            Self::De => format!("Freigabe aktiv, {n} Geräte spielen ab"),
            Self::Es if n == 1 => "Compartiendo, 1 dispositivo reproduce".into(),
            Self::Es => format!("Compartiendo, {n} dispositivos reproducen"),
            Self::Fr if n == 1 => "Partage actif, 1 appareil en lecture".into(),
            Self::Fr => format!("Partage actif, {n} appareils en lecture"),
            Self::Ja => format!("共有中、{n}台で再生中"),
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
pub mod tests {
    use super::*;

    thread_local! {
        /// Tests read English unless they choose another language.
        pub static LOCALE: std::cell::Cell<Option<Locale>> =
            const { std::cell::Cell::new(Some(Locale::En)) };
    }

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
