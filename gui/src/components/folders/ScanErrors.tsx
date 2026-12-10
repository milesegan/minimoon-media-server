import { useMessages } from "../../i18n";
import { formatNumber } from "../../lib/format";
import { ChevronIcon } from "../icons";

/**
 * The items a folder's last scan couldn't read, behind a disclosure under its row. It's left
 * uncontrolled, so the status poll re-rendering the row doesn't close it.
 */
export function ScanErrors({ errors }: { errors: string[] }) {
  const m = useMessages();
  if (errors.length === 0) return null;
  const count = errors.length;
  return (
    <details className="errors">
      <summary>
        <ChevronIcon />
        <span>{m.folders.scanErrorsSummary(count, formatNumber(count))}</span>
      </summary>
      <ul>
        {errors.map((error, index) => (
          <li key={index}>{error}</li>
        ))}
      </ul>
    </details>
  );
}
