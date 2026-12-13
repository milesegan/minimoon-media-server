export interface Messages {
  appName: string;
  windowTitle: (serverName: string) => string;
  state: {
    starting: string;
    failed: string;
    paused: string;
    sharing: string;
  };
  pauseSharing: string;
  resumeSharing: string;

  figures: {
    address: string;
    playingNow: string;
    library: string;
    nothing: string;
    streams: (count: number, formatted: string) => string;
    nothingShared: string;
    files: (count: number, formatted: string) => string;
    offWhilePaused: string;
    notAvailable: string;
    copyAddressTitle: string;
    copied: (address: string) => string;
    copyFailed: (error: string) => string;
  };

  banners: {
    startFailed: string;
    pausedTitle: string;
    pausedDetail: string;
  };

  pairing: {
    wantsToConnect: (clientName: string) => string;
    instruction: (app: string, platform: string) => string;
    timeLeft: (time: string) => string;
    dismiss: string;
    codeAriaLabel: (groupedCode: string) => string;
    codeTitle: string;
  };

  folders: {
    sectionTitle: string;
    addFolder: string;
    emptyTitle: string;
    emptyHint: string;
    renameTitle: string;
    folderNameLabel: string;
    actionsLabel: string;
    removableDrive: string;
    menu: {
      rename: string;
      rescan: string;
      openInFinder: string;
      openInExplorer: string;
      openFolder: string;
      stopSharing: string;
    };
    offline: string;
    notShared: string;
    notSharedUntilIndexed: string;
    unknownReason: string;
    unavailable: {
      missing: string;
      unreadable: (error: string) => string;
      wrongVolume: (expected: string, found: string) => string;
    };
    activity: {
      readingNewFiles: string;
      indexing: string;
      checkingForChanges: string;
      listingFiles: string;
      updatingMetadata: string;
    };
    progress: (done: string, total: string) => string;
    unreadableMetadata: (count: number, formatted: string) => string;
    scanErrorsSummary: (count: number, formatted: string) => string;
  };

  devices: {
    sectionTitle: string;
    requirePairingTitle: string;
    requirePairingHint: string;
    pairedListLabel: string;
    emptyHint: string;
    subtitle: (app: string, platform: string, paired: string) => string;
    pairedRelative: (when: string) => string;
    pairedOnDate: (date: string) => string;
    revoke: string;
    revokeAriaLabel: (clientName: string) => string;
  };

  server: {
    sectionTitle: string;
    nameLabel: string;
    nameHint: string;
    keepAwakeTitle: string;
    keepAwakeHint: string;
  };

  footer: {
    rescanAll: string;
    rescanAllTitle: string;
    reindexEverything: string;
    reindexEverythingTitle: string;
    reindexingToast: string;
    showDataFolder: string;
    showDataFolderTitle: (dataDir: string) => string;
    checkForUpdates: string;
  };

  updates: {
    checking: string;
    downloading: (version: string) => string;
    downloadProgress: (downloaded: string, total: string) => string;
    installing: (version: string) => string;
    installingDetail: string;
  };
}

export const en: Messages = {
  appName: "MiniMoon Media Server",
  windowTitle: (serverName) => `${serverName} – MiniMoon Media Server`,
  state: {
    starting: "Starting…",
    failed: "Not running",
    paused: "Paused",
    sharing: "Sharing on this network",
  },
  pauseSharing: "Pause Sharing",
  resumeSharing: "Resume Sharing",

  figures: {
    address: "Address",
    playingNow: "Playing now",
    library: "Library",
    nothing: "Nothing",
    streams: (count, formatted) =>
      `${formatted} ${count === 1 ? "stream" : "streams"}`,
    nothingShared: "Nothing shared",
    files: (count, formatted) =>
      `${formatted} ${count === 1 ? "file" : "files"}`,
    offWhilePaused: "Off while paused",
    notAvailable: "Not available",
    copyAddressTitle: "Copy server address",
    copied: (address) => `Copied ${address}`,
    copyFailed: (error) => `Couldn't copy address: ${error}`,
  },

  banners: {
    startFailed: "The server couldn't start.",
    pausedTitle: "Sharing is paused.",
    pausedDetail:
      "Devices can't browse or play your media until you resume sharing.",
  },

  pairing: {
    wantsToConnect: (clientName) => `${clientName} wants to connect`,
    instruction: (app, platform) => `Enter this code in ${app} on ${platform}.`,
    timeLeft: (time) => `${time} left`,
    dismiss: "Dismiss",
    codeAriaLabel: (groupedCode) => `Pairing code ${groupedCode}`,
    codeTitle: "Enter this code on the device",
  },

  folders: {
    sectionTitle: "Shared folders",
    addFolder: "Add Folder…",
    emptyTitle: "No shared folders yet",
    emptyHint:
      "Add a folder of music or video to share it with devices on this network.",
    renameTitle: "Double-click to rename",
    folderNameLabel: "Folder name",
    actionsLabel: "Folder actions",
    removableDrive: "Removable drive",
    menu: {
      rename: "Rename",
      rescan: "Rescan",
      openInFinder: "Open in Finder",
      openInExplorer: "Open in File Explorer",
      openFolder: "Open Folder",
      stopSharing: "Stop Sharing…",
    },
    offline: "Offline",
    notShared: "Not shared",
    notSharedUntilIndexed: "Not shared until indexed",
    unknownReason: "Unknown reason",
    unavailable: {
      missing: "Folder not found",
      unreadable: (error) => `Can't read folder: ${error}`,
      wrongVolume: (expected, found) =>
        `Volume not mounted (expected ${expected}, found ${found})`,
    },
    activity: {
      readingNewFiles: "Reading new files",
      indexing: "Indexing",
      checkingForChanges: "Checking for changes",
      listingFiles: "Listing files",
      updatingMetadata: "Updating metadata",
    },
    progress: (done, total) => `${done} of ${total}`,
    unreadableMetadata: (_count, formatted) =>
      `${formatted} with unreadable metadata`,
    scanErrorsSummary: (count, formatted) =>
      count === 1
        ? `${formatted} item couldn't be read and isn't shared`
        : `${formatted} items couldn't be read and aren't shared`,
  },

  devices: {
    sectionTitle: "Devices",
    requirePairingTitle: "Require a pairing code",
    requirePairingHint: "New devices must enter a code shown in this window.",
    pairedListLabel: "Paired devices",
    emptyHint:
      "No devices paired yet. When a device asks to connect, its code appears at the top of this window.",
    subtitle: (app, platform, paired) => `${app} on ${platform} · ${paired}`,
    pairedRelative: (when) => `Paired ${when}`,
    pairedOnDate: (date) => `Paired ${date}`,
    revoke: "Revoke…",
    revokeAriaLabel: (clientName) => `Revoke ${clientName}…`,
  },

  server: {
    sectionTitle: "This server",
    nameLabel: "Name shown to devices",
    nameHint: "Leave blank to use this computer's name.",
    keepAwakeTitle: "Keep this computer awake",
    keepAwakeHint: "Prevent sleep even when nothing is playing.",
  },

  footer: {
    rescanAll: "Rescan all folders",
    rescanAllTitle:
      "Check all folders for changes now. Folders are watched automatically, so this is rarely needed.",
    reindexEverything: "Reindex everything",
    reindexEverythingTitle:
      "Re-read every file's tags and video details in the background.",
    reindexingToast: "Reindexing in the background…",
    showDataFolder: "Show data folder",
    showDataFolderTitle: (dataDir) => `Settings and index: ${dataDir}`,
    checkForUpdates: "Check for updates",
  },

  updates: {
    checking: "Checking for updates…",
    downloading: (version) => `Downloading ${version}…`,
    downloadProgress: (downloaded, total) => `${downloaded} of ${total}`,
    installing: (version) => `Installing ${version}…`,
    installingDetail: "The server will restart when ready.",
  },
};
