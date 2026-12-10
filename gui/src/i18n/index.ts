// UI localization for the five supported languages (en, de, es, fr, ja).
//
// Follows `navigator.languages` by default and keeps `<html lang>` and `Intl` formatting in sync
// with the chosen language. `setLocale` lets tests switch languages without touching `navigator`.

import { useSyncExternalStore } from "react";
import { de } from "./de";
import { en, type Messages } from "./en";
import { es } from "./es";
import { fr } from "./fr";
import { ja } from "./ja";

declare global {
  interface Window {
    /** Injected by Tauri before page scripts so the webview matches native OS/per-app languages. */
    __MINIMOON_LANGUAGES__?: readonly string[];
  }
}

export const LOCALES = ["en", "de", "es", "fr", "ja"] as const;
export type Locale = (typeof LOCALES)[number];
export type { Messages };

const CATALOGS: Record<Locale, Messages> = { en, de, es, fr, ja };

export interface ResolvedLocale {
  locale: Locale;
  /** BCP 47 tag for `Intl.*` formatters, preserving region when it matches `locale`. */
  intlLocale: string;
}

/** Picks the first supported language from a list of BCP 47 or POSIX locale tags. */
export function resolveLocale(tags: readonly string[]): ResolvedLocale {
  for (const raw of tags) {
    const cleaned = raw.trim().split(/[.@]/)[0]?.replace(/_/g, "-") ?? "";
    const primary = cleaned.split("-")[0]?.toLowerCase();
    if (isLocale(primary)) {
      return { locale: primary, intlLocale: cleaned || primary };
    }
  }
  return { locale: "en", intlLocale: "en" };
}

function isLocale(value: string | undefined): value is Locale {
  return value !== undefined && (LOCALES as readonly string[]).includes(value);
}

function detectLocale(): ResolvedLocale {
  if (
    typeof window !== "undefined" &&
    Array.isArray(window.__MINIMOON_LANGUAGES__) &&
    window.__MINIMOON_LANGUAGES__.length > 0
  ) {
    return resolveLocale(window.__MINIMOON_LANGUAGES__);
  }
  if (typeof navigator === "undefined") {
    return { locale: "en", intlLocale: "en" };
  }
  const tags =
    navigator.languages && navigator.languages.length > 0
      ? navigator.languages
      : navigator.language
        ? [navigator.language]
        : [];
  return resolveLocale(tags);
}

let current: ResolvedLocale = detectLocale();
let override: ResolvedLocale | null = null;
const listeners = new Set<() => void>();

function syncDocumentLang() {
  if (typeof document !== "undefined") {
    document.documentElement.lang = current.locale;
  }
}

function notify() {
  syncDocumentLang();
  for (const listener of listeners) listener();
}

syncDocumentLang();

if (typeof window !== "undefined") {
  window.addEventListener("languagechange", () => {
    if (override !== null) return;
    const next = detectLocale();
    if (
      next.locale !== current.locale ||
      next.intlLocale !== current.intlLocale
    ) {
      current = next;
      notify();
    }
  });
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function getSnapshot(): ResolvedLocale {
  return current;
}

/** The active UI language. */
export function getLocale(): Locale {
  return current.locale;
}

/** The BCP 47 tag to pass to `Intl.*` formatters so they agree with the UI language. */
export function getIntlLocale(): string {
  return current.intlLocale;
}

/** The active message catalog. */
export function getMessages(): Messages {
  return CATALOGS[current.locale];
}

/**
 * Overrides the active locale (for tests), or passes `null` to return to `navigator.languages`.
 */
export function setLocale(locale: Locale | null, intlLocale?: string): void {
  if (locale === null) {
    override = null;
    current = detectLocale();
  } else {
    override = { locale, intlLocale: intlLocale ?? locale };
    current = override;
  }
  notify();
}

/** Subscribes a component to the active locale. */
export function useLocale(): Locale {
  return useSyncExternalStore(subscribe, getSnapshot).locale;
}

/** Subscribes a component to the active message catalog. */
export function useMessages(): Messages {
  return CATALOGS[useSyncExternalStore(subscribe, getSnapshot).locale];
}
