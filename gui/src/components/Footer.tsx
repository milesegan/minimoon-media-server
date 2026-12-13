import * as commands from "../backend/commands";
import { useMessages } from "../i18n";
import { FAILED, selectReady, useStore } from "../store";

/**
 * Maintenance that's rarely needed, as quiet links: rescanning and reindexing while the server
 * runs, opening the data folder at any time, and checking for updates on Windows (where there
 * is no macOS Help menu).
 */
export function Footer() {
  const status = useStore((state) => state.status);
  const update = useStore((state) => state.update);
  const ready = useStore(selectReady);
  const run = useStore((state) => state.run);
  const showToast = useStore((state) => state.showToast);
  const m = useMessages();
  const isWindows = /Windows/.test(navigator.userAgent);

  async function reindex() {
    if ((await run(commands.reindexEverything)) !== FAILED)
      showToast(m.footer.reindexingToast);
  }

  // Not run through `run`: it shouldn't wait on the server or disable anything, since after a
  // failed start the data folder is where to look.
  async function showDataFolder() {
    try {
      await commands.showDataFolder();
    } catch (error) {
      showToast(String(error), { error: true });
    }
  }

  async function checkForUpdates() {
    try {
      await commands.checkForUpdates();
    } catch (error) {
      showToast(String(error), { error: true });
    }
  }

  return (
    <footer>
      {status?.server && (
        <div className="maintenance">
          <button
            className="text-button"
            title={m.footer.rescanAllTitle}
            disabled={!ready}
            onClick={() => run(commands.rescan, null)}
          >
            {m.footer.rescanAll}
          </button>
          <span className="separator" aria-hidden="true">
            ·
          </span>
          <button
            className="text-button"
            title={m.footer.reindexEverythingTitle}
            disabled={!ready}
            onClick={reindex}
          >
            {m.footer.reindexEverything}
          </button>
        </div>
      )}
      {(status?.dataDir || isWindows) && (
        <div className="footer-right">
          {isWindows && (
            <button
              className="text-button"
              disabled={update !== null}
              onClick={checkForUpdates}
            >
              {m.footer.checkForUpdates}
            </button>
          )}
          {isWindows && status?.dataDir && (
            <span className="separator" aria-hidden="true">
              ·
            </span>
          )}
          {status?.dataDir && (
            <button
              className="text-button"
              title={m.footer.showDataFolderTitle(status.dataDir)}
              onClick={showDataFolder}
            >
              {m.footer.showDataFolder}
            </button>
          )}
        </div>
      )}
    </footer>
  );
}
