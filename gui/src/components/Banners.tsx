import { useMessages } from "../i18n";
import { useStore } from "../store";

/** Why the server couldn't start, or that sharing is paused, under the band. */
export function Banners() {
  const status = useStore((state) => state.status);
  const m = useMessages();
  return (
    <>
      {status?.phase === "failed" && (
        <div className="banner failure">
          <strong>{m.banners.startFailed}</strong>
          <span className="selectable">{status.error}</span>
        </div>
      )}
      {status?.server?.paused && (
        <div className="banner paused">
          <strong>{m.banners.pausedTitle}</strong>
          <span>{m.banners.pausedDetail}</span>
        </div>
      )}
    </>
  );
}
