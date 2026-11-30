export type ChangelogCategory = "new" | "improved" | "fixed";

export interface ChangelogItem {
  category: ChangelogCategory;
  es: string;
  en: string;
}

export interface ReleaseChangelog {
  version: string;
  items: ChangelogItem[];
}

/**
 * Curated, bilingual release notes shown once automatically when Gyro updates
 * to a new version and accessible anytime from Settings -> About.
 * Keep the newest version first.
 */
export const CHANGELOG: ReleaseChangelog[] = [
  {
    version: "1.1.1",
    items: [
      {
        category: "new",
        es: "Portadas animadas de Apple Music (cuadradas y verticales a pantalla completa) en el reproductor y Modo Fiesta, con interruptor en Ajustes.",
        en: "Apple Music animated album covers (square and full-bleed tall artwork) in the player and Party Mode, with a toggle in Settings.",
      },
      {
        category: "new",
        es: "Soporte para voces de fondo (background vocals) y mejor sincronización en letras karaoke.",
        en: "Support for background vocals and improved synchronization in karaoke lyrics.",
      },
      {
        category: "improved",
        es: "Mayor fluidez general: scroll en hilo compositor, pausa automática de animaciones en segundo plano y mejor rendimiento GPU en Modo Fiesta.",
        en: "Smoother overall performance: compositor-threaded scrolling, automatic background animation pausing, and lower GPU overhead in Party Mode.",
      },
      {
        category: "improved",
        es: "Menú contextual limitado únicamente a pistas y campos de texto para una navegación más limpia.",
        en: "Context menu scoped strictly to tracks and text inputs for cleaner navigation.",
      },
      {
        category: "fixed",
        es: "Corrección de cortes de audio, velocidad de barrido en letras sincronizadas e indicador de fuente de letra activa.",
        en: "Fixed audio underruns, line-sync sweep speed, and active lyrics source indicator.",
      },
    ],
  },
  {
    version: "1.1.0",
    items: [
      {
        category: "new",
        es: "Motor de audio nativo en Rust con buffer circular lock-free y normalización de volumen (loudness).",
        en: "Native Rust audio engine with lock-free ring buffer and loudness normalization.",
      },
      {
        category: "new",
        es: "Modo SPIN (LAN y remoto), descargas sin conexión y tarjetas compartibles de letras.",
        en: "SPIN Mode (LAN & remote), offline downloads, and shareable lyrics cards.",
      },
    ],
  },
];

export function normalizeVersion(version: string): string {
  return version.trim().replace(/^v/i, "");
}

export function getChangelogForVersion(version: string): ReleaseChangelog | null {
  const norm = normalizeVersion(version);
  return CHANGELOG.find((entry) => normalizeVersion(entry.version) === norm) ?? null;
}
