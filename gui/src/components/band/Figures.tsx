import type { ServerView } from "../../backend/types";
import { useMessages } from "../../i18n";
import { formatFiles, formatStreams } from "../../lib/format";
import { useStore } from "../../store";
import { CopyIcon } from "../icons";

/** The band's three figures: the address (click to copy), what's playing, and what's shared. */
export function Figures({ server }: { server: ServerView }) {
  const m = useMessages();
  const downloads = server.paused ? 0 : server.downloads;
  const shared = server.folders.filter((folder) => folder.shared);
  const files = shared.reduce((sum, folder) => sum + folder.files, 0);

  return (
    <dl className="figures">
      <div className="figure">
        <dt>{m.figures.address}</dt>
        <dd className="address-figure">
          <Address server={server} />
        </dd>
      </div>
      <div className="figure">
        <dt>{m.figures.playingNow}</dt>
        <dd className={downloads === 0 ? "none" : undefined}>
          {downloads === 0 ? m.figures.nothing : formatStreams(downloads)}
        </dd>
      </div>
      <div className="figure">
        <dt>{m.figures.library}</dt>
        <dd className={shared.length === 0 ? "none" : undefined}>
          {shared.length === 0 ? m.figures.nothingShared : formatFiles(files)}
        </dd>
      </div>
    </dl>
  );
}

/** The server's address without its scheme, as a button that copies the whole URL. */
function Address({ server }: { server: ServerView }) {
  const showToast = useStore((state) => state.showToast);
  const m = useMessages();
  const address = server.address;

  // Pausing closes the listener, so there's no address until sharing resumes.
  if (!address) {
    return (
      <span className="figure-none">
        {server.paused ? m.figures.offWhilePaused : m.figures.notAvailable}
      </span>
    );
  }

  async function copy(address: string) {
    try {
      await navigator.clipboard.writeText(address);
      showToast(m.figures.copied(address));
    } catch (error) {
      showToast(m.figures.copyFailed(String(error)), { error: true });
    }
  }

  return (
    <button
      className="address"
      title={m.figures.copyAddressTitle}
      onClick={() => copy(address)}
    >
      <span className="address-text">
        {address.replace(/^https?:\/\//, "")}
      </span>
      <CopyIcon />
    </button>
  );
}
