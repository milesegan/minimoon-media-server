import type { Messages } from "./en";

export const de: Messages = {
  appName: "MiniMoon Media Server",
  windowTitle: (serverName) => `${serverName} – MiniMoon Media Server`,
  state: {
    starting: "Wird gestartet …",
    failed: "Nicht aktiv",
    paused: "Pausiert",
    sharing: "In diesem Netzwerk freigegeben",
  },
  pauseSharing: "Freigabe pausieren",
  resumeSharing: "Freigabe fortsetzen",

  figures: {
    address: "Adresse",
    playingNow: "Aktuelle Wiedergabe",
    library: "Mediathek",
    nothing: "Nichts",
    streams: (count, formatted) =>
      `${formatted} ${count === 1 ? "Stream" : "Streams"}`,
    nothingShared: "Nichts freigegeben",
    files: (count, formatted) =>
      `${formatted} ${count === 1 ? "Datei" : "Dateien"}`,
    offWhilePaused: "Bei Pause aus",
    notAvailable: "Nicht verfügbar",
    copyAddressTitle: "Serveradresse kopieren",
    copied: (address) => `${address} kopiert`,
    copyFailed: (error) => `Adresse konnte nicht kopiert werden: ${error}`,
  },

  banners: {
    startFailed: "Der Server konnte nicht gestartet werden.",
    pausedTitle: "Freigabe ist pausiert.",
    pausedDetail:
      "Geräte können Ihre Medien erst wieder durchsuchen oder wiedergeben, wenn Sie die Freigabe fortsetzen.",
  },

  pairing: {
    wantsToConnect: (clientName) => `${clientName} möchte sich verbinden`,
    instruction: (app, platform) =>
      `Geben Sie diesen Code in ${app} auf ${platform} ein.`,
    timeLeft: (time) => `Noch ${time}`,
    dismiss: "Schließen",
    codeAriaLabel: (groupedCode) => `Kopplungscode ${groupedCode}`,
    codeTitle: "Geben Sie diesen Code auf dem Gerät ein",
  },

  folders: {
    sectionTitle: "Freigegebene Ordner",
    addFolder: "Ordner hinzufügen …",
    emptyTitle: "Noch keine freigegebenen Ordner",
    emptyHint:
      "Fügen Sie einen Ordner mit Musik oder Videos hinzu, um ihn für Geräte in diesem Netzwerk freizugeben.",
    renameTitle: "Doppelklicken zum Umbenennen",
    folderNameLabel: "Ordnername",
    actionsLabel: "Ordneraktionen",
    removableDrive: "Wechsellaufwerk",
    menu: {
      rename: "Umbenennen",
      rescan: "Erneut scannen",
      openInFinder: "Im Finder öffnen",
      openInExplorer: "Im Explorer öffnen",
      openFolder: "Ordner öffnen",
      stopSharing: "Freigabe beenden …",
    },
    offline: "Offline",
    notShared: "Nicht freigegeben",
    notSharedUntilIndexed: "Erst nach Indizierung freigegeben",
    unknownReason: "Unbekannter Grund",
    unavailable: {
      missing: "Ordner nicht gefunden",
      unreadable: (error) => `Ordner kann nicht gelesen werden: ${error}`,
      wrongVolume: (expected, found) =>
        `Volume nicht aktiviert (erwartet ${expected}, gefunden ${found})`,
    },
    activity: {
      readingNewFiles: "Neue Dateien werden gelesen",
      indexing: "Indizierung",
      checkingForChanges: "Auf Änderungen prüfen",
      listingFiles: "Dateien werden aufgelistet",
      updatingMetadata: "Metadaten werden aktualisiert",
    },
    progress: (done, total) => `${done} von ${total}`,
    unreadableMetadata: (_count, formatted) =>
      `${formatted} mit unlesbaren Metadaten`,
    scanErrorsSummary: (count, formatted) =>
      count === 1
        ? `${formatted} Objekt konnte nicht gelesen werden und wird nicht freigegeben`
        : `${formatted} Objekte konnten nicht gelesen werden und werden nicht freigegeben`,
  },

  devices: {
    sectionTitle: "Geräte",
    requirePairingTitle: "Kopplungscode anfordern",
    requirePairingHint:
      "Neue Geräte müssen einen Code eingeben, der in diesem Fenster angezeigt wird.",
    pairedListLabel: "Gekoppelte Geräte",
    emptyHint:
      "Noch keine Geräte gekoppelt. Wenn ein Gerät eine Verbindung anfordert, erscheint dessen Code oben in diesem Fenster.",
    subtitle: (app, platform, paired) => `${app} auf ${platform} · ${paired}`,
    pairedRelative: (when) => `Gekoppelt: ${when}`,
    pairedOnDate: (date) => `Gekoppelt am ${date}`,
    revoke: "Widerrufen …",
    revokeAriaLabel: (clientName) => `Zugriff für ${clientName} widerrufen …`,
  },

  server: {
    sectionTitle: "Dieser Server",
    nameLabel: "Name für Geräte",
    nameHint: "Leer lassen, um den Namen dieses Computers zu verwenden.",
    keepAwakeTitle: "Diesen Computer aktiv halten",
    keepAwakeHint:
      "Ruhezustand auch verhindern, wenn nichts wiedergegeben wird.",
  },

  footer: {
    rescanAll: "Alle Ordner erneut scannen",
    rescanAllTitle:
      "Alle Ordner jetzt auf Änderungen prüfen. Ordner werden automatisch überwacht, daher ist dies selten nötig.",
    reindexEverything: "Alles neu indizieren",
    reindexEverythingTitle:
      "Tags und Videodetails jeder Datei im Hintergrund erneut einlesen.",
    reindexingToast: "Neuindizierung im Hintergrund …",
    showDataFolder: "Datenordner anzeigen",
    showDataFolderTitle: (dataDir) => `Einstellungen und Index: ${dataDir}`,
    checkForUpdates: "Nach Updates suchen",
  },

  updates: {
    checking: "Suche nach Updates …",
    downloading: (version) => `Version ${version} wird geladen …`,
    downloadProgress: (downloaded, total) => `${downloaded} von ${total}`,
    installing: (version) => `Version ${version} wird installiert …`,
    installingDetail: "Der Server wird anschließend neu gestartet.",
  },
};
