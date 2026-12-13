import { useEffect } from "react";
import { onUpdateProgress } from "../backend/commands";
import { useMessages } from "../i18n";
import { formatBytes } from "../lib/format";
import { useStore } from "../store";

/**
 * Progress banner shown under the band while manually checking for updates or downloading and
 * installing an update.
 */
export function UpdateBanner() {
  const update = useStore((state) => state.update);
  const setUpdate = useStore((state) => state.setUpdate);
  const m = useMessages();

  useEffect(() => {
    const unlisten = onUpdateProgress(setUpdate);
    return () => {
      unlisten.then((stop) => stop());
    };
  }, [setUpdate]);

  if (!update) return null;

  let title: string;
  let percent: number | null = null;
  let indeterminate = false;
  let detail: string | null = null;

  switch (update.kind) {
    case "checking":
      title = m.updates.checking;
      indeterminate = true;
      break;
    case "downloading":
      title = m.updates.downloading(update.version);
      if (update.total && update.total > 0) {
        percent = Math.min(
          100,
          Math.floor((update.downloaded / update.total) * 100),
        );
        detail = m.updates.downloadProgress(
          formatBytes(update.downloaded),
          formatBytes(update.total),
        );
      } else {
        indeterminate = true;
        if (update.downloaded > 0) detail = formatBytes(update.downloaded);
      }
      break;
    case "installing":
      title = m.updates.installing(update.version);
      percent = 100;
      detail = m.updates.installingDetail;
      break;
  }

  return (
    <div className="banner update">
      <div className="update-head">
        <strong aria-live="polite">{title}</strong>
        {percent !== null && update.kind === "downloading" && (
          <span className="update-percent">{percent}%</span>
        )}
      </div>
      <div
        className={indeterminate ? "progress indeterminate" : "progress"}
        role="progressbar"
        aria-label={title}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={indeterminate ? undefined : (percent ?? undefined)}
      >
        <div
          className="bar"
          style={
            !indeterminate && percent !== null
              ? { width: `${percent}%` }
              : undefined
          }
        />
      </div>
      {detail && <span className="update-detail">{detail}</span>}
    </div>
  );
}
