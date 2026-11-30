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
    version: "1.2.0",
    items: [
      {
        category: "new",
        es: "Portadas animadas de Apple Music (cuadradas y verticales a pantalla completa con desvanecimiento adaptativo) en el reproductor y Modo Fiesta, con interruptores en Ajustes y en la barra de Modo Fiesta.",
        en: "Apple Music animated album covers (square and full-bleed tall artwork with adaptive fade) in the player and Party Mode, with toggles in Settings and the Party Mode bar.",
      },
      {
        category: "new",
        es: "Soporte para voces de fondo (background vocals) y mejoras de interacción y visualización en letras karaoke.",
        en: "Support for background vocals and improved karaoke lyrics display and interaction.",
      },
      {
        category: "new",
        es: "Modal de «Novedades» al actualizar, disponible en cualquier momento desde Ajustes → Acerca de.",
        en: "Automatic \"What's New\" changelog modal on update, accessible anytime from Settings → About.",
      },
      {
        category: "improved",
        es: "Mayor fluidez general: scroll en hilo compositor, pausa automática de animaciones en segundo plano, reordenamiento de listas sin reflows y menor carga GPU en Modo Fiesta.",
        en: "Smoother overall performance: compositor-threaded scrolling, automatic background animation pausing, reflow-free list drag reordering, and lower GPU overhead in Party Mode.",
      },
      {
        category: "improved",
        es: "Menú contextual limitado únicamente a pistas y campos de texto para una navegación más limpia.",
        en: "Context menu scoped strictly to tracks and text inputs for cleaner navigation.",
      },
    ],
  },
  {
    version: "1.1.1",
    items: [
      {
        category: "improved",
        es: "Motor de audio nativo en Rust mejorado con buffer circular lock-free, decodificación Opus 48 kHz, resampling Cubic Hermite y normalización loudnessDb.",
        en: "Upgraded native Rust audio engine with lock-free ring buffer, 48 kHz Opus decoding, Cubic Hermite resampling, and loudnessDb normalization.",
      },
      {
        category: "improved",
        es: "Animación karaoke letra por letra, tarjetas de letras con traducciones y mejor normalización de scrobbles en ListenBrainz/Last.fm.",
        en: "Letter-by-letter karaoke wave animations, enhanced lyrics cards with translations, and improved ListenBrainz/Last.fm scrobble normalization.",
      },
      {
        category: "fixed",
        es: "Corrección de micro-cortes de audio, velocidad de barrido en letras sincronizadas e indicador de fuente de letra activa.",
        en: "Fixed audio underruns, line-sync sweep speed, and active lyrics source indicator.",
      },
    ],
  },
  {
    version: "1.1.0",
    items: [
      {
        category: "new",
        es: "Motor de audio nativo en Rust con ecualizador de 5 bandas, normalización de volumen y crossfade.",
        en: "Native Rust audio engine with 5-band EQ, volume normalization, and crossfade.",
      },
      {
        category: "new",
        es: "SponsorBlock, importador de playlists de Spotify, Discord Rich Presence, ListenBrainz/Last.fm y 7 paletas de tema.",
        en: "SponsorBlock, Spotify playlist importer, Discord Rich Presence, ListenBrainz/Last.fm, and 7 curated theme palettes.",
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
