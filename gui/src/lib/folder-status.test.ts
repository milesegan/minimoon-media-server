import { describe, expect, test } from "vitest";
import { setLocale } from "../i18n";
import { folder } from "../test/backend";
import { describeFolder, isOffline } from "./folder-status";

describe("isOffline", () => {
  test("is true for an unshared folder whose issue is offline", () => {
    expect(
      isOffline(
        folder({
          shared: false,
          issue: {
            kind: "offline",
            reason: { kind: "other", message: "disk not mounted" },
          },
        }),
      ),
    ).toBe(true);
  });

  test("ignores the issue while the folder is shared", () => {
    expect(
      isOffline(
        folder({ shared: true, issue: { kind: "offline", reason: null } }),
      ),
    ).toBe(false);
  });

  test("is false for other reasons it isn't shared", () => {
    expect(
      isOffline(
        folder({
          shared: false,
          issue: {
            kind: "notShared",
            reason: { kind: "unreadable", error: "no access" },
          },
        }),
      ),
    ).toBe(false);
    expect(isOffline(folder({ shared: false, issue: null }))).toBe(false);
  });
});

describe("describeFolder", () => {
  test("a healthy folder shows only its file count", () => {
    expect(describeFolder(folder({ files: 1200 }))).toEqual({
      kind: "lines",
      main: { text: "1,200 files", tone: "plain" },
      sub: null,
    });
  });

  test("unreadable files follow the count as a warning", () => {
    expect(describeFolder(folder({ files: 1, unreadable: 3 }))).toEqual({
      kind: "lines",
      main: { text: "1 file", tone: "plain" },
      sub: { text: "3 with unreadable metadata", tone: "warn" },
    });
  });

  test("offline shows the localized reason or unknown", () => {
    expect(
      describeFolder(
        folder({
          shared: false,
          issue: {
            kind: "offline",
            reason: {
              kind: "wrongVolume",
              expected: "/Volumes/Media",
              found: "/",
            },
          },
        }),
      ),
    ).toEqual({
      kind: "offline",
      reason: "Volume not mounted (expected /Volumes/Media, found /)",
    });
    expect(
      describeFolder(
        folder({ shared: false, issue: { kind: "offline", reason: null } }),
      ),
    ).toEqual({
      kind: "offline",
      reason: "Unknown reason",
    });
  });

  test("offline wins over activity", () => {
    const status = describeFolder(
      folder({
        shared: false,
        issue: { kind: "offline", reason: { kind: "missing" } },
        activity: "listingFiles",
      }),
    );
    expect(status.kind).toBe("offline");
  });

  test("countable activity shows done of total", () => {
    expect(
      describeFolder(
        folder({ activity: "readingNewFiles", progress: [1500, 48213] }),
      ),
    ).toEqual({
      kind: "lines",
      main: { text: "Reading new files", tone: "busy" },
      sub: { text: "1,500 of 48,213", tone: "plain" },
    });
  });

  test("uncountable activity shows the files so far, if any", () => {
    expect(
      describeFolder(folder({ activity: "checkingForChanges", files: 12 })),
    ).toEqual({
      kind: "lines",
      main: { text: "Checking for changes", tone: "busy" },
      sub: { text: "12 files", tone: "plain" },
    });
    expect(
      describeFolder(folder({ activity: "listingFiles", files: 0 })),
    ).toEqual({
      kind: "lines",
      main: { text: "Listing files", tone: "busy" },
      sub: null,
    });
  });

  test("notShared is a warning split over two lines", () => {
    expect(
      describeFolder(
        folder({
          shared: false,
          issue: {
            kind: "notShared",
            reason: { kind: "unreadable", error: "permission denied" },
          },
        }),
      ),
    ).toEqual({
      kind: "lines",
      main: { text: "Not shared", tone: "warn" },
      sub: {
        text: "Can't read folder: permission denied",
        tone: "plain",
      },
    });
  });

  test("waiting to be indexed is quiet, not a warning", () => {
    expect(
      describeFolder(folder({ shared: false, issue: { kind: "notIndexed" } })),
    ).toEqual({
      kind: "lines",
      main: { text: "Not shared until indexed", tone: "quiet" },
      sub: null,
    });
    expect(describeFolder(folder({ shared: false, issue: null }))).toEqual({
      kind: "lines",
      main: { text: "Not shared", tone: "quiet" },
      sub: null,
    });
  });

  test("localizes activities and issues", () => {
    setLocale("ja");
    expect(
      describeFolder(
        folder({ activity: "readingNewFiles", progress: [1500, 48213] }),
      ),
    ).toEqual({
      kind: "lines",
      main: { text: "新しいファイルを読み込み中", tone: "busy" },
      sub: { text: "1,500 / 48,213", tone: "plain" },
    });
    expect(
      describeFolder(
        folder({
          shared: false,
          issue: { kind: "offline", reason: { kind: "missing" } },
        }),
      ),
    ).toEqual({
      kind: "offline",
      reason: "フォルダが見つかりません",
    });
  });
});
