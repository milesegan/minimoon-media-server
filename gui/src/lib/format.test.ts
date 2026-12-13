import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { setLocale } from "../i18n";
import {
  formatBytes,
  formatDate,
  formatFiles,
  formatNumber,
  formatStreams,
  formatTimeLeft,
  pairedText,
} from "./format";

const DAY = 86_400_000;

test("formatNumber groups thousands according to the active locale", () => {
  expect(formatNumber(48213)).toBe("48,213");
  expect(formatNumber(0)).toBe("0");

  setLocale("de");
  expect(formatNumber(48213)).toBe("48.213");
});

describe("counts", () => {
  test("formatFiles handles singular and plural across locales", () => {
    expect(formatFiles(1)).toBe("1 file");
    expect(formatFiles(0)).toBe("0 files");
    expect(formatFiles(48213)).toBe("48,213 files");

    setLocale("fr");
    expect(formatFiles(0)).toBe("0 fichier");
    expect(formatFiles(1)).toBe("1 fichier");
    expect(formatFiles(2)).toBe("2 fichiers");

    setLocale("ja");
    expect(formatFiles(1200)).toBe("1,200件のファイル");
  });

  test("formatStreams handles singular and plural", () => {
    expect(formatStreams(1)).toBe("1 stream");
    expect(formatStreams(2)).toBe("2 streams");

    setLocale("es");
    expect(formatStreams(1)).toBe("1 reproducción");
    expect(formatStreams(2)).toBe("2 reproducciones");
  });
});

test("formatDate is the medium date style", () => {
  expect(formatDate(Date.UTC(2026, 7, 17, 12))).toBe("Aug 17, 2026");
});

describe("pairedText", () => {
  const now = Date.UTC(2026, 10, 15, 12);
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(now);
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  test("is relative for the first month", () => {
    expect(pairedText(now - 1000)).toBe("Paired today");
    expect(pairedText(now - DAY)).toBe("Paired yesterday");
    expect(pairedText(now - 3 * DAY)).toBe("Paired 3 days ago");
    expect(pairedText(now - 29 * DAY)).toBe("Paired 29 days ago");
  });

  test("is the date from 30 days on", () => {
    expect(pairedText(now - 30 * DAY)).toBe("Paired Oct 16, 2026");
  });

  test("localizes relative and absolute paired dates", () => {
    setLocale("de");
    expect(pairedText(now - 1000)).toBe("Gekoppelt: heute");
    expect(pairedText(now - 3 * DAY)).toBe("Gekoppelt: vor 3 Tagen");
    expect(pairedText(now - 30 * DAY)).toBe("Gekoppelt am 16.10.2026");

    setLocale("fr");
    expect(pairedText(now - 1000)).toBe("Jumelé aujourd’hui");
    expect(pairedText(now - 30 * DAY)).toBe("Jumelé le 16 oct. 2026");
  });
});

test("formatTimeLeft is minutes and two-digit seconds", () => {
  expect(formatTimeLeft(0)).toBe("0:00");
  expect(formatTimeLeft(9)).toBe("0:09");
  expect(formatTimeLeft(94)).toBe("1:34");
  expect(formatTimeLeft(600)).toBe("10:00");
});

test("formatBytes uses decimal units in the active locale", () => {
  expect(formatBytes(0)).toBe("0 B");
  expect(formatBytes(512)).toBe("512 B");
  expect(formatBytes(4_500_000)).toBe("4.5 MB");
  expect(formatBytes(18_000_000)).toBe("18 MB");

  setLocale("de");
  expect(formatBytes(4_500_000)).toBe("4,5 MB");
});
