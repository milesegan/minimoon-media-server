import type { Messages } from "./en";

export const ja: Messages = {
  appName: "MiniMoon Media Server",
  windowTitle: (serverName) => `${serverName} – MiniMoon Media Server`,
  state: {
    starting: "起動中…",
    failed: "停止中",
    paused: "一時停止中",
    sharing: "このネットワークで共有中",
  },
  pauseSharing: "共有を一時停止",
  resumeSharing: "共有を再開",

  figures: {
    address: "アドレス",
    playingNow: "再生中",
    library: "ライブラリ",
    nothing: "なし",
    streams: (_count, formatted) => `${formatted}件のストリーム`,
    nothingShared: "共有なし",
    files: (_count, formatted) => `${formatted}件のファイル`,
    offWhilePaused: "一時停止中はオフ",
    notAvailable: "利用不可",
    copyAddressTitle: "サーバアドレスをコピー",
    copied: (address) => `${address} をコピーしました`,
    copyFailed: (error) => `アドレスをコピーできませんでした：${error}`,
  },

  banners: {
    startFailed: "サーバを起動できませんでした。",
    pausedTitle: "共有は一時停止中です。",
    pausedDetail:
      "共有を再開するまで、デバイスからはメディアの閲覧も再生もできません。",
  },

  pairing: {
    wantsToConnect: (clientName) => `${clientName}が接続を要求しています`,
    instruction: (app, platform) =>
      `${platform}の${app}でこのコードを入力してください。`,
    timeLeft: (time) => `残り ${time}`,
    dismiss: "閉じる",
    codeAriaLabel: (groupedCode) => `ペアリングコード ${groupedCode}`,
    codeTitle: "このコードをデバイスで入力してください",
  },

  folders: {
    sectionTitle: "共有フォルダ",
    addFolder: "フォルダを追加…",
    emptyTitle: "共有フォルダがありません",
    emptyHint:
      "音楽やビデオのフォルダを追加すると、このネットワーク上のデバイスと共有できます。",
    renameTitle: "ダブルクリックで名前を変更",
    folderNameLabel: "フォルダ名",
    actionsLabel: "フォルダの操作",
    removableDrive: "リムーバブルドライブ",
    menu: {
      rename: "名前を変更",
      rescan: "再スキャン",
      openInFinder: "Finderで開く",
      openInExplorer: "エクスプローラーで開く",
      openFolder: "フォルダを開く",
      stopSharing: "共有を停止…",
    },
    offline: "オフライン",
    notShared: "未共有",
    notSharedUntilIndexed: "インデックス作成後に共有されます",
    unknownReason: "不明な理由",
    unavailable: {
      missing: "フォルダが見つかりません",
      unreadable: (error) => `フォルダを読み取れません：${error}`,
      wrongVolume: (expected, found) =>
        `ボリュームがマウントされていません（期待：${expected}、現在：${found}）`,
    },
    activity: {
      readingNewFiles: "新しいファイルを読み込み中",
      indexing: "インデックス作成中",
      checkingForChanges: "変更を確認中",
      listingFiles: "ファイル一覧を取得中",
      updatingMetadata: "メタデータを更新中",
    },
    progress: (done, total) => `${done} / ${total}`,
    unreadableMetadata: (_count, formatted) =>
      `${formatted}件のメタデータが読み取れません`,
    scanErrorsSummary: (_count, formatted) =>
      `${formatted}件の項目を読み取れなかったため共有されていません`,
  },

  devices: {
    sectionTitle: "デバイス",
    requirePairingTitle: "ペアリングコードを要求",
    requirePairingHint:
      "新しいデバイスは、このウインドウに表示されるコードを入力する必要があります。",
    pairedListLabel: "ペアリング済みのデバイス",
    emptyHint:
      "ペアリング済みのデバイスはまだありません。デバイスが接続を要求すると、このウインドウの上部にコードが表示されます。",
    subtitle: (app, platform, paired) => `${app}（${platform}） · ${paired}`,
    pairedRelative: (when) => `ペアリング：${when}`,
    pairedOnDate: (date) => `ペアリング：${date}`,
    revoke: "取り消す…",
    revokeAriaLabel: (clientName) => `${clientName}のアクセスを取り消す…`,
  },

  server: {
    sectionTitle: "このサーバ",
    nameLabel: "デバイスに表示される名前",
    nameHint: "空欄にすると、このコンピュータの名前が使われます。",
    keepAwakeTitle: "このコンピュータをスリープさせない",
    keepAwakeHint: "何も再生していないときも有効にします。",
  },

  footer: {
    rescanAll: "すべてのフォルダを再スキャン",
    rescanAllTitle:
      "すべてのフォルダの変更を今すぐ確認します。フォルダは自動で監視されるため、通常は不要です。",
    reindexEverything: "すべて再インデックス",
    reindexEverythingTitle:
      "すべてのファイルのタグとビデオ情報をバックグラウンドで再読み込みします。",
    reindexingToast: "バックグラウンドで再インデックス中…",
    showDataFolder: "データフォルダを表示",
    showDataFolderTitle: (dataDir) => `設定とインデックス：${dataDir}`,
    checkForUpdates: "アップデートを確認",
  },

  updates: {
    checking: "アップデートを確認中…",
    downloading: (version) => `${version} をダウンロード中…`,
    downloadProgress: (downloaded, total) => `${downloaded} / ${total}`,
    installing: (version) => `${version} をインストール中…`,
    installingDetail: "準備ができ次第、サーバを再起動します。",
  },
};
