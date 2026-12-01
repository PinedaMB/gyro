export type ChangelogCategory = "new" | "improved" | "fixed";

export interface LocalizedText {
  es: string;
  en: string;
}

export interface ChangelogItem {
  category: ChangelogCategory;
  title: LocalizedText;
  description: LocalizedText;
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
    version: "1.2.2",
    items: [
      {
        category: "improved",
        title: {
          es: "Modo Fiesta y portadas de artista más limpios en móvil",
          en: "Cleaner mobile Party Mode & artist banners",
        },
        description: {
          es: "Barra superior unificada de una sola fila en Modo Fiesta, portadas de artista sin recorte excesivo ni corte inferior y legibilidad completa en modo claro.",
          en: "Single-row mobile Party Mode header, uncropped artist banners with a smooth bottom fade, and crisp readability in light mode.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Drawers unificados y suaves en Android",
          en: "Unified, smoother mobile drawers",
        },
        description: {
          es: "SPIN, Novedades y Opciones de letra ahora comparten la misma animación deslizada y portal en primer plano, además de botón de cierre en el menú de canciones y escala corregida en Android.",
          en: "SPIN, What's New, and Lyrics Options now share the same smooth slide-up drawer animation and top-level portal, plus a close button in the track menu and normalized Android WebView scaling.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Portadas animadas siempre en HD y controles visibles",
          en: "Consistent HD animated covers & Party Mode controls",
        },
        description: {
          es: "Corregida la caída de calidad al reiniciar el loop HLS en Android y Modo Fiesta, los controles inferiores ocultos bajo el fondo animado y el error de poster en WebView.",
          en: "Fixed HLS quality drops on loop restart in Android and Party Mode, restored mobile playback controls above the animated backdrop, and silenced the WebView video poster CORS error.",
        },
      },
    ],
  },
  {
    version: "1.2.1",
    items: [
      {
        category: "improved",
        title: {
          es: "Salto notable en fluidez y velocidad",
          en: "Major smoothness & responsiveness upgrade",
        },
        description: {
          es: "Ventana opaca optimizada para Linux, menor carga reactiva durante la reproducción, barras de progreso aceleradas por GPU, karaoke más ligero e iconos divididos por vista.",
          en: "Opaque desktop window for faster Linux compositing, dramatically fewer reactive updates during playback, GPU-accelerated progress bars, lighter karaoke rendering, and lazy-split icons.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Interfaz más pulida en SPIN, Artista, Novedades y notificaciones",
          en: "Polished SPIN, Artist hero, What's New & toast notifications",
        },
        description: {
          es: "Modal SPIN más compacto y claro, portada de artista más alta en móvil, tarjetas de «En repetición» limpias, notificaciones con iconos y cierre manual, y botón «Fondo animado» claro en móvil (desactivado por defecto).",
          en: "Cleaner, more compact SPIN modal, taller mobile artist hero banner, uncluttered On Repeat cards, upgraded icon toasts with dismiss, and a clearer mobile Party Mode background toggle (off by default).",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Portadas animadas sin cortes ni parpadeos",
          en: "Reliable animated cover looping & rendering",
        },
        description: {
          es: "Corregido el reinicio a mitad de la animación en Modo Fiesta, los reintentos de red en streams HLS y el fallo de pantalla negra o invertida al abrir Ajustes.",
          en: "Fixed mid-animation restarts in Party Mode, added HLS network/media retries, and resolved black or flipped cover frames when opening Settings.",
        },
      },
    ],
  },
  {
    version: "1.2.0",
    items: [
      {
        category: "new",
        title: {
          es: "Portadas animadas de Apple Music",
          en: "Apple Music animated artwork",
        },
        description: {
          es: "Portadas cuadradas y verticales a pantalla completa con desvanecimiento adaptativo en el reproductor y Modo Fiesta, con control en Ajustes y en la barra de Modo Fiesta.",
          en: "Square and full-bleed vertical animated covers with adaptive fade in the player and Party Mode, with toggles in Settings and the Party Mode bar.",
        },
      },
      {
        category: "new",
        title: {
          es: "Voces de fondo en karaoke",
          en: "Karaoke background vocals",
        },
        description: {
          es: "Visualización diferenciada para coros y líneas secundarias, junto con mejoras de interacción en letras sincronizadas.",
          en: "Dedicated styling for backing vocals and secondary lines, plus smoother synced lyrics interactions.",
        },
      },
      {
        category: "new",
        title: {
          es: "Panel de «Novedades»",
          en: "In-app \"What's New\" changelog",
        },
        description: {
          es: "Consulta los cambios de cada actualización al abrir la app o en cualquier momento desde Ajustes → Acerca de.",
          en: "See what changed after each update or anytime from Settings → About.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Interfaz mucho más fluida",
          en: "Smoother, snappier interface",
        },
        description: {
          es: "Scroll más suave, menor consumo de CPU y GPU en segundo plano y Modo Fiesta, y menú contextual limitado solo a pistas y campos de texto.",
          en: "Smoother scrolling, lower CPU and GPU usage in the background and Party Mode, and a cleaner context menu scoped to tracks and text inputs.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Estabilidad en Android",
          en: "Android idle stability",
        },
        description: {
          es: "Solucionado el cierre inesperado en Android al dejar la app abierta sin reproducir audio.",
          en: "Fixed an issue on Android where the app could close when left idle without active playback.",
        },
      },
    ],
  },
  {
    version: "1.1.1",
    items: [
      {
        category: "improved",
        title: {
          es: "Motor de audio de escritorio renovado",
          en: "Upgraded desktop audio engine",
        },
        description: {
          es: "Reproducción sin micro-cortes, decodificación nativa de Opus a 48 kHz y normalización automática de volumen.",
          en: "Dropout-free playback, native 48 kHz Opus decoding, and automatic volume normalization.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Tarjetas de letras y scrobbling",
          en: "Lyrics cards & scrobbling",
        },
        description: {
          es: "Animación karaoke letra por letra, traducciones en tarjetas compartibles y mejor coincidencia en ListenBrainz y Last.fm.",
          en: "Letter-by-letter karaoke wave animations, translations on shareable lyrics cards, and better ListenBrainz/Last.fm matching.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Sincronización de letras",
          en: "Lyrics sync fixes",
        },
        description: {
          es: "Ajustes en la velocidad de barrido de letras sincronizadas y en el indicador de fuente activa.",
          en: "Fixed line-sync sweep timing and active lyrics source indicator.",
        },
      },
    ],
  },
  {
    version: "1.1.0",
    items: [
      {
        category: "new",
        title: {
          es: "Ecualizador, crossfade y paletas",
          en: "Equalizer, crossfade & themes",
        },
        description: {
          es: "Ecualizador de 5 bandas, transiciones con crossfade, SponsorBlock, importador de Spotify y 7 paletas de tema.",
          en: "5-band EQ, smooth crossfade, SponsorBlock, Spotify playlist importer, and 7 curated theme palettes.",
        },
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
