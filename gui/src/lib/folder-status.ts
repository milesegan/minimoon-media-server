// What a shared folder's row says on its right: two short lines, or an Offline pill and why.
// Healthy folders show only their size; anything unusual replaces or follows it.

import type {
  FolderActivity,
  FolderView,
  UnavailableReason,
} from "../backend/types";
import { getMessages, type Messages } from "../i18n";
import { formatFiles, formatNumber } from "./format";

/** How a line reads: plain, indigo for work in progress, amber for a problem, or muted. */
export type Tone = "plain" | "busy" | "warn" | "quiet";

export interface StatusLine {
  text: string;
  tone: Tone;
}

export type FolderStatus =
  | { kind: "offline"; reason: string }
  | { kind: "lines"; main: StatusLine; sub: StatusLine | null };

/** Whether the folder's disk or share can't be reached. */
export function isOffline(folder: FolderView): boolean {
  return !folder.shared && folder.issue?.kind === "offline";
}

/** Localizes a folder's current activity label. */
export function describeActivity(
  activity: FolderActivity,
  m: Messages = getMessages(),
): string {
  return m.folders.activity[activity];
}

/** Localizes a structured folder unavailability reason. */
export function describeUnavailableReason(
  reason: UnavailableReason,
  m: Messages = getMessages(),
): string {
  switch (reason.kind) {
    case "missing":
      return m.folders.unavailable.missing;
    case "unreadable":
      return m.folders.unavailable.unreadable(reason.error);
    case "wrongVolume":
      return m.folders.unavailable.wrongVolume(reason.expected, reason.found);
    case "other":
      return reason.message;
  }
}

export function describeFolder(
  folder: FolderView,
  m: Messages = getMessages(),
): FolderStatus {
  const files = formatFiles(folder.files);

  if (!folder.shared && folder.issue?.kind === "offline") {
    return {
      kind: "offline",
      reason: folder.issue.reason
        ? describeUnavailableReason(folder.issue.reason, m)
        : m.folders.unknownReason,
    };
  }

  if (folder.activity) {
    const main: StatusLine = {
      text: describeActivity(folder.activity, m),
      tone: "busy",
    };
    if (folder.progress) {
      const [done, total] = folder.progress;
      const text = m.folders.progress(formatNumber(done), formatNumber(total));
      return { kind: "lines", main, sub: { text, tone: "plain" } };
    }
    return {
      kind: "lines",
      main,
      sub: folder.files > 0 ? { text: files, tone: "plain" } : null,
    };
  }

  if (!folder.shared) {
    if (folder.issue?.kind === "notShared") {
      return {
        kind: "lines",
        main: { text: m.folders.notShared, tone: "warn" },
        sub: {
          text: describeUnavailableReason(folder.issue.reason, m),
          tone: "plain",
        },
      };
    }
    if (folder.issue?.kind === "notIndexed") {
      return {
        kind: "lines",
        main: { text: m.folders.notSharedUntilIndexed, tone: "quiet" },
        sub: null,
      };
    }
    return {
      kind: "lines",
      main: { text: m.folders.notShared, tone: "quiet" },
      sub: null,
    };
  }

  const unreadable =
    folder.unreadable > 0
      ? {
          text: m.folders.unreadableMetadata(
            folder.unreadable,
            formatNumber(folder.unreadable),
          ),
          tone: "warn" as const,
        }
      : null;
  return {
    kind: "lines",
    main: { text: files, tone: "plain" },
    sub: unreadable,
  };
}
