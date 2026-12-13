import type { Messages } from "./en";

export const fr: Messages = {
  appName: "MiniMoon Media Server",
  windowTitle: (serverName) => `${serverName} – MiniMoon Media Server`,
  state: {
    starting: "Démarrage…",
    failed: "Arrêté",
    paused: "En pause",
    sharing: "Partage actif sur ce réseau",
  },
  pauseSharing: "Suspendre le partage",
  resumeSharing: "Reprendre le partage",

  figures: {
    address: "Adresse",
    playingNow: "Lecture en cours",
    library: "Bibliothèque",
    nothing: "Aucune",
    streams: (_count, formatted) => `${formatted} flux`,
    nothingShared: "Aucun partage",
    files: (count, formatted) =>
      `${formatted} ${count <= 1 ? "fichier" : "fichiers"}`,
    offWhilePaused: "Désactivée en pause",
    notAvailable: "Indisponible",
    copyAddressTitle: "Copier l’adresse du serveur",
    copied: (address) => `${address} copié`,
    copyFailed: (error) => `Impossible de copier l’adresse\u00a0: ${error}`,
  },

  banners: {
    startFailed: "Impossible de démarrer le serveur.",
    pausedTitle: "Le partage est suspendu.",
    pausedDetail:
      "Les appareils ne peuvent ni parcourir ni lire vos médias tant que vous ne reprenez pas le partage.",
  },

  pairing: {
    wantsToConnect: (clientName) => `${clientName} souhaite se connecter`,
    instruction: (app, platform) =>
      `Saisissez ce code dans ${app} sur ${platform}.`,
    timeLeft: (time) => `${time} restant`,
    dismiss: "Fermer",
    codeAriaLabel: (groupedCode) => `Code de jumelage ${groupedCode}`,
    codeTitle: "Saisissez ce code sur l’appareil",
  },

  folders: {
    sectionTitle: "Dossiers partagés",
    addFolder: "Ajouter un dossier…",
    emptyTitle: "Aucun dossier partagé",
    emptyHint:
      "Ajoutez un dossier de musique ou de vidéos pour le partager avec les appareils sur ce réseau.",
    renameTitle: "Double-cliquez pour renommer",
    folderNameLabel: "Nom du dossier",
    actionsLabel: "Actions du dossier",
    removableDrive: "Disque amovible",
    menu: {
      rename: "Renommer",
      rescan: "Réanalyser",
      openInFinder: "Ouvrir dans le Finder",
      openInExplorer: "Ouvrir dans l’Explorateur de fichiers",
      openFolder: "Ouvrir le dossier",
      stopSharing: "Arrêter le partage…",
    },
    offline: "Hors ligne",
    notShared: "Non partagé",
    notSharedUntilIndexed: "Non partagé avant indexation",
    unknownReason: "Raison inconnue",
    unavailable: {
      missing: "Dossier introuvable",
      unreadable: (error) => `Impossible de lire le dossier\u00a0: ${error}`,
      wrongVolume: (expected, found) =>
        `Volume non monté (attendu ${expected}, trouvé ${found})`,
    },
    activity: {
      readingNewFiles: "Lecture des nouveaux fichiers",
      indexing: "Indexation",
      checkingForChanges: "Recherche de modifications",
      listingFiles: "Recensement des fichiers",
      updatingMetadata: "Mise à jour des métadonnées",
    },
    progress: (done, total) => `${done} sur ${total}`,
    unreadableMetadata: (_count, formatted) =>
      `${formatted} avec métadonnées illisibles`,
    scanErrorsSummary: (count, formatted) =>
      count <= 1
        ? `${formatted} élément n’a pas pu être lu et n’est pas partagé`
        : `${formatted} éléments n’ont pas pu être lus et ne sont pas partagés`,
  },

  devices: {
    sectionTitle: "Appareils",
    requirePairingTitle: "Demander un code de jumelage",
    requirePairingHint:
      "Les nouveaux appareils doivent saisir un code affiché dans cette fenêtre.",
    pairedListLabel: "Appareils jumelés",
    emptyHint:
      "Aucun appareil jumelé pour l’instant. Lorsqu’un appareil demande à se connecter, son code s’affiche en haut de cette fenêtre.",
    subtitle: (app, platform, paired) => `${app} sur ${platform} · ${paired}`,
    pairedRelative: (when) => `Jumelé ${when}`,
    pairedOnDate: (date) => `Jumelé le ${date}`,
    revoke: "Révoquer…",
    revokeAriaLabel: (clientName) => `Révoquer ${clientName}…`,
  },

  server: {
    sectionTitle: "Ce serveur",
    nameLabel: "Nom affiché aux appareils",
    nameHint: "Laissez vide pour utiliser le nom de cet ordinateur.",
    keepAwakeTitle: "Maintenir cet ordinateur actif",
    keepAwakeHint:
      "Empêche la mise en veille même lorsqu’aucune lecture n’est en cours.",
  },

  footer: {
    rescanAll: "Réanalyser tous les dossiers",
    rescanAllTitle:
      "Vérifier maintenant les modifications dans tous les dossiers. Les dossiers sont surveillés automatiquement, cela est donc rarement nécessaire.",
    reindexEverything: "Tout réindexer",
    reindexEverythingTitle:
      "Relire en arrière-plan les balises et les détails vidéo de chaque fichier.",
    reindexingToast: "Réindexation en arrière-plan…",
    showDataFolder: "Afficher le dossier de données",
    showDataFolderTitle: (dataDir) => `Réglages et index\u00a0: ${dataDir}`,
    checkForUpdates: "Rechercher des mises à jour",
  },

  updates: {
    checking: "Recherche de mises à jour…",
    downloading: (version) => `Téléchargement de ${version}…`,
    downloadProgress: (downloaded, total) => `${downloaded} sur ${total}`,
    installing: (version) => `Installation de ${version}…`,
    installingDetail: "Le serveur redémarrera une fois terminé.",
  },
};
