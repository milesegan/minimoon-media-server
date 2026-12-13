// Numbers, counts and dates as the window shows them, in the active UI locale.

import { getIntlLocale, getMessages } from "../i18n";

interface Formatters {
  tag: string;
  numbers: Intl.NumberFormat;
  bytes: Intl.NumberFormat;
  dates: Intl.DateTimeFormat;
  relative: Intl.RelativeTimeFormat;
}

let cached: Formatters | null = null;

function formatters(): Formatters {
  const tag = getIntlLocale();
  if (cached && cached.tag === tag) return cached;
  cached = {
    tag,
    numbers: new Intl.NumberFormat(tag),
    bytes: new Intl.NumberFormat(tag, { maximumFractionDigits: 1 }),
    dates: new Intl.DateTimeFormat(tag, { dateStyle: "medium" }),
    relative: new Intl.RelativeTimeFormat(tag, { numeric: "auto" }),
  };
  return cached;
}

/** "48,213" (in en-US), "48.213" (in de), etc. */
export function formatNumber(value: number): string {
  return formatters().numbers.format(value);
}

/** "1 file", "48,213 files", localized. */
export function formatFiles(count: number): string {
  return getMessages().figures.files(count, formatNumber(count));
}

/** "1 stream", "2 streams", localized. */
export function formatStreams(count: number): string {
  return getMessages().figures.streams(count, formatNumber(count));
}

/** "Aug 17, 2026". `time` is milliseconds since the Unix epoch. */
export function formatDate(time: number): string {
  return formatters().dates.format(new Date(time));
}

/** "Paired today", "Paired 3 days ago", or the date once it's a month or more ago. */
export function pairedText(pairedAt: number): string {
  const days = Math.max(0, Math.floor((Date.now() - pairedAt) / 86_400_000));
  const m = getMessages();
  return days < 30
    ? m.devices.pairedRelative(formatters().relative.format(-days, "day"))
    : m.devices.pairedOnDate(formatDate(pairedAt));
}

/** "1:34", for a countdown. */
export function formatTimeLeft(seconds: number): string {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/** "4.5 MB", "820 KB", etc. using decimal units, localized. */
export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB"];
  let value = Math.max(0, bytes);
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit++;
  }
  const formatted =
    unit === 0
      ? formatters().numbers.format(Math.round(value))
      : formatters().bytes.format(value);
  return `${formatted} ${units[unit]}`;
}
