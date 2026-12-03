import type enCatalog from "./i18n/en.json";
import type { AppLanguage } from "./types";

export type TranslationKey = keyof typeof enCatalog;
export type ResolvedLocale = "en" | "es";

const LANGUAGE_STORAGE_KEY = "gyrotube.language";

function readCachedLanguage(): AppLanguage {
  if (typeof localStorage === "undefined") return "Auto";
  const raw = localStorage.getItem(LANGUAGE_STORAGE_KEY);
  return raw === "Es" || raw === "En" ? raw : "Auto";
}

function resolveForLanguage(lang: AppLanguage): ResolvedLocale {
  if (lang === "Es") return "es";
  if (lang === "En") return "en";
  if (typeof navigator !== "undefined") {
    const nav = (navigator.language || "en").toLowerCase();
    if (nav.startsWith("es")) return "es";
  }
  return "en";
}

const initialLanguage = readCachedLanguage();
let activeLanguage = $state<AppLanguage>(initialLanguage);
const catalogs = $state<Partial<Record<ResolvedLocale, Record<TranslationKey, string>>>>({});
const inflight = new Map<ResolvedLocale, Promise<void>>();

export function ensureLocaleLoaded(locale: ResolvedLocale): Promise<void> {
  if (catalogs[locale]) return Promise.resolve();
  const existing = inflight.get(locale);
  if (existing) return existing;
  const loader =
    locale === "es"
      ? import("./i18n/es.json").then((m) => {
          catalogs.es = m.default as Record<TranslationKey, string>;
        })
      : import("./i18n/en.json").then((m) => {
          catalogs.en = m.default as Record<TranslationKey, string>;
        });
  const tracked = loader.finally(() => {
    inflight.delete(locale);
  });
  inflight.set(locale, tracked);
  return tracked;
}

function syncDocumentLang(locale: ResolvedLocale): void {
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale;
  }
}

export function setI18nLanguage(lang: AppLanguage): void {
  activeLanguage = lang;
  if (typeof localStorage !== "undefined") {
    try {
      localStorage.setItem(LANGUAGE_STORAGE_KEY, lang);
    } catch {
      // Ignore storage quota errors
    }
  }
  const locale = resolveForLanguage(lang);
  syncDocumentLang(locale);
  void ensureLocaleLoaded(locale);
}

export function resolveLocale(): ResolvedLocale {
  return resolveForLanguage(activeLanguage);
}

// Preload only the active locale before first render so UI never flashes raw keys.
const initialLocale = resolveForLanguage(initialLanguage);
syncDocumentLang(initialLocale);
await ensureLocaleLoaded(initialLocale);

/**
 * Reactive translation helper for Svelte 5 templates.
 * Automatically re-evaluates whenever `activeLanguage` or `catalogs` updates.
 */
export function t(key: TranslationKey, params?: Record<string, string | number>): string {
  const locale = resolveLocale();
  const active = catalogs[locale];
  const fallback = catalogs.en ?? catalogs.es;
  let text = active?.[key] ?? fallback?.[key] ?? key;
  if (params) {
    for (const [k, v] of Object.entries(params)) {
      text = text.replaceAll(`{${k}}`, String(v));
    }
  }
  return text;
}
