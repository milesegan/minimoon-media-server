import { screen } from "@testing-library/react";
import { describe, expect, test } from "vitest";
import { useStore } from "../store";
import { device, folder, pairingRequest, running } from "../test/backend";
import { renderApp } from "../test/render";
import {
  LOCALES,
  getLocale,
  resolveLocale,
  setLocale,
  type Locale,
} from "./index";

describe("resolveLocale", () => {
  test("matches regional and POSIX tags to supported locales", () => {
    expect(resolveLocale(["de-AT", "en-US"])).toEqual({
      locale: "de",
      intlLocale: "de-AT",
    });
    expect(resolveLocale(["es_MX.UTF-8"])).toEqual({
      locale: "es",
      intlLocale: "es-MX",
    });
    expect(resolveLocale(["fr-CA"])).toEqual({
      locale: "fr",
      intlLocale: "fr-CA",
    });
    expect(resolveLocale(["ja-JP"])).toEqual({
      locale: "ja",
      intlLocale: "ja-JP",
    });
    expect(resolveLocale(["en-GB"])).toEqual({
      locale: "en",
      intlLocale: "en-GB",
    });
  });

  test("skips unsupported languages and falls back to English", () => {
    expect(resolveLocale(["pt-BR", "fr-FR", "en-US"])).toEqual({
      locale: "fr",
      intlLocale: "fr-FR",
    });
    expect(resolveLocale(["zh-Hans", "ko-KR"])).toEqual({
      locale: "en",
      intlLocale: "en",
    });
    expect(resolveLocale([])).toEqual({
      locale: "en",
      intlLocale: "en",
    });
  });
});

describe("setLocale", () => {
  test("updates the active locale and <html lang>", () => {
    setLocale("ja");
    expect(getLocale()).toBe("ja");
    expect(document.documentElement.lang).toBe("ja");

    setLocale(null);
    expect(getLocale()).toBe("en");
    expect(document.documentElement.lang).toBe("en");
  });
  test("prefers Tauri-injected OS languages when resetting to auto", () => {
    window.__MINIMOON_LANGUAGES__ = ["de-AT", "en-US"];
    try {
      setLocale(null);
      expect(getLocale()).toBe("de");
      expect(document.documentElement.lang).toBe("de");
    } finally {
      delete window.__MINIMOON_LANGUAGES__;
      setLocale(null);
    }
  });
});

describe("localized UI rendering", () => {
  const expectations: Record<
    Locale,
    {
      sharing: string;
      pause: string;
      folders: string;
      devices: string;
      server: string;
      rescanAll: string;
      revoke: string;
    }
  > = {
    en: {
      sharing: "Sharing on this network",
      pause: "Pause Sharing",
      folders: "Shared folders",
      devices: "Devices",
      server: "This server",
      rescanAll: "Rescan all folders",
      revoke: "Revoke…",
    },
    de: {
      sharing: "In diesem Netzwerk freigegeben",
      pause: "Freigabe pausieren",
      folders: "Freigegebene Ordner",
      devices: "Geräte",
      server: "Dieser Server",
      rescanAll: "Alle Ordner erneut scannen",
      revoke: "Widerrufen …",
    },
    es: {
      sharing: "Compartiendo en esta red",
      pause: "Pausar uso compartido",
      folders: "Carpetas compartidas",
      devices: "Dispositivos",
      server: "Este servidor",
      rescanAll: "Volver a escanear todas las carpetas",
      revoke: "Revocar…",
    },
    fr: {
      sharing: "Partage actif sur ce réseau",
      pause: "Suspendre le partage",
      folders: "Dossiers partagés",
      devices: "Appareils",
      server: "Ce serveur",
      rescanAll: "Réanalyser tous les dossiers",
      revoke: "Révoquer…",
    },
    ja: {
      sharing: "このネットワークで共有中",
      pause: "共有を一時停止",
      folders: "共有フォルダ",
      devices: "デバイス",
      server: "このサーバ",
      rescanAll: "すべてのフォルダを再スキャン",
      revoke: "取り消す…",
    },
  };

  test.each(LOCALES)("renders main window sections in %s", async (locale) => {
    setLocale(locale);
    const expected = expectations[locale];
    useStore.getState().addPairing(pairingRequest());

    await renderApp(
      running({
        folders: [
          folder({
            scanErrors: ["a.flac: bad header"],
          }),
        ],
        devices: [device()],
      }),
    );

    expect(screen.getByText(expected.sharing)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: expected.pause }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("region", { name: expected.folders }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("region", { name: expected.devices }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("region", { name: expected.server }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: expected.rescanAll }),
    ).toBeInTheDocument();
    expect(screen.getByText(expected.revoke)).toBeInTheDocument();
  });
});
