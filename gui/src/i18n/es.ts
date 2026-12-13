import type { Messages } from "./en";

export const es: Messages = {
  appName: "MiniMoon Media Server",
  windowTitle: (serverName) => `${serverName} – MiniMoon Media Server`,
  state: {
    starting: "Iniciando…",
    failed: "No está en ejecución",
    paused: "En pausa",
    sharing: "Compartiendo en esta red",
  },
  pauseSharing: "Pausar uso compartido",
  resumeSharing: "Reanudar uso compartido",

  figures: {
    address: "Dirección",
    playingNow: "Reproduciendo ahora",
    library: "Biblioteca",
    nothing: "Nada",
    streams: (count, formatted) =>
      `${formatted} ${count === 1 ? "reproducción" : "reproducciones"}`,
    nothingShared: "Nada compartido",
    files: (count, formatted) =>
      `${formatted} ${count === 1 ? "archivo" : "archivos"}`,
    offWhilePaused: "Desactivada en pausa",
    notAvailable: "No disponible",
    copyAddressTitle: "Copiar la dirección del servidor",
    copied: (address) => `Copiado: ${address}`,
    copyFailed: (error) => `No se pudo copiar la dirección: ${error}`,
  },

  banners: {
    startFailed: "No se pudo iniciar el servidor.",
    pausedTitle: "El uso compartido está en pausa.",
    pausedDetail:
      "Los dispositivos no pueden explorar ni reproducir tu contenido hasta que reanudes el uso compartido.",
  },

  pairing: {
    wantsToConnect: (clientName) => `${clientName} quiere conectarse`,
    instruction: (app, platform) =>
      `Introduce este código en ${app} (${platform}).`,
    timeLeft: (time) => `Quedan ${time}`,
    dismiss: "Descartar",
    codeAriaLabel: (groupedCode) => `Código de enlace ${groupedCode}`,
    codeTitle: "Introduce este código en el dispositivo",
  },

  folders: {
    sectionTitle: "Carpetas compartidas",
    addFolder: "Añadir carpeta…",
    emptyTitle: "Aún no hay carpetas compartidas",
    emptyHint:
      "Añade una carpeta de música o vídeo para compartirla con los dispositivos de esta red.",
    renameTitle: "Doble clic para renombrar",
    folderNameLabel: "Nombre de la carpeta",
    actionsLabel: "Acciones de la carpeta",
    removableDrive: "Unidad extraíble",
    menu: {
      rename: "Renombrar",
      rescan: "Volver a escanear",
      openInFinder: "Abrir en Finder",
      openInExplorer: "Abrir en el Explorador de archivos",
      openFolder: "Abrir carpeta",
      stopSharing: "Dejar de compartir…",
    },
    offline: "Sin conexión",
    notShared: "No compartida",
    notSharedUntilIndexed: "No se comparte hasta indexarse",
    unknownReason: "Motivo desconocido",
    unavailable: {
      missing: "No se encontró la carpeta",
      unreadable: (error) => `No se puede leer la carpeta: ${error}`,
      wrongVolume: (expected, found) =>
        `El volumen no está montado (esperado ${expected}, encontrado ${found})`,
    },
    activity: {
      readingNewFiles: "Leyendo archivos nuevos",
      indexing: "Indexando",
      checkingForChanges: "Buscando cambios",
      listingFiles: "Listando archivos",
      updatingMetadata: "Actualizando metadatos",
    },
    progress: (done, total) => `${done} de ${total}`,
    unreadableMetadata: (_count, formatted) =>
      `${formatted} con metadatos ilegibles`,
    scanErrorsSummary: (count, formatted) =>
      count === 1
        ? `${formatted} elemento no se pudo leer y no se comparte`
        : `${formatted} elementos no se pudieron leer y no se comparten`,
  },

  devices: {
    sectionTitle: "Dispositivos",
    requirePairingTitle: "Solicitar un código de enlace",
    requirePairingHint:
      "Los dispositivos nuevos deben introducir un código que aparece en esta ventana.",
    pairedListLabel: "Dispositivos enlazados",
    emptyHint:
      "Aún no hay dispositivos enlazados. Cuando un dispositivo solicite conectarse, su código aparecerá en la parte superior de esta ventana.",
    subtitle: (app, platform, paired) => `${app} en ${platform} · ${paired}`,
    pairedRelative: (when) => `Enlazado ${when}`,
    pairedOnDate: (date) => `Enlazado el ${date}`,
    revoke: "Revocar…",
    revokeAriaLabel: (clientName) => `Revocar ${clientName}…`,
  },

  server: {
    sectionTitle: "Este servidor",
    nameLabel: "Nombre visible para los dispositivos",
    nameHint: "Déjalo vacío para usar el nombre de este ordenador.",
    keepAwakeTitle: "Mantener este ordenador activo",
    keepAwakeHint:
      "Evita el reposo incluso cuando no se esté reproduciendo nada.",
  },

  footer: {
    rescanAll: "Volver a escanear todas las carpetas",
    rescanAllTitle:
      "Comprobar ahora si hay cambios en cada carpeta. Las carpetas se supervisan automáticamente, por lo que rara vez hace falta.",
    reindexEverything: "Reindexar todo",
    reindexEverythingTitle:
      "Volver a leer en segundo plano las etiquetas y los detalles de vídeo de cada archivo.",
    reindexingToast: "Reindexando en segundo plano…",
    showDataFolder: "Mostrar carpeta de datos",
    showDataFolderTitle: (dataDir) => `Ajustes e índice: ${dataDir}`,
    checkForUpdates: "Buscar actualizaciones",
  },

  updates: {
    checking: "Buscando actualizaciones…",
    downloading: (version) => `Descargando ${version}…`,
    downloadProgress: (downloaded, total) => `${downloaded} de ${total}`,
    installing: (version) => `Instalando ${version}…`,
    installingDetail: "El servidor se reiniciará cuando esté listo.",
  },
};
