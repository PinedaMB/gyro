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

export const CHANGELOG: ReleaseChangelog[] = [
  {
    version: "1.5.2",
    items: [
      {
        category: "new",
        title: {
          es: "Menú del reproductor como drawer en móvil",
          en: "Mobile player menu bottom drawer",
        },
        description: {
          es: "El menú de opciones del reproductor ahora se abre como un drawer deslizable en pantallas móviles, y los botones de la cabecera del reproductor usan fondo opaco para mejorar su legibilidad.",
          en: "The player options menu now opens as a slide-up drawer on mobile screens, and player header buttons use an opaque background for clearer legibility.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Contraste en temas claros y paleta pulida",
          en: "Light theme contrast & palette polish",
        },
        description: {
          es: "Se mejoró el contraste de texto secundario, rellenos claros con tinta oscura sobre acentos, neutros propios por paleta, brillo ambiental alineado con el acento e insignia de calidad y web de invitados SPIN consistentes.",
          en: "Improved secondary text contrast, light fills with dark ink on light accents, palette-specific neutrals, accent-matched ambient glow, and consistent accent ink on buttons, quality badges, and the SPIN guest web app.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Letras más rápidas y seguras con Unicode",
          en: "Faster lyrics caching & Unicode-safe matching",
        },
        description: {
          es: "Ahora se cachean los resultados de letras evitando consultas a mirrors redundantes, y la limpieza de artistas invitados respeta correctamente títulos con caracteres Unicode.",
          en: "Lyrics lookups are now cached while skipping redundant mirrors, and stripping featured artists safely preserves Unicode titles.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Estabilidad del motor de audio, streaming y seguridad en SPIN",
          en: "Audio engine, streaming stability & SPIN LAN security",
        },
        description: {
          es: "Se exigió token de sesión y validación de origen en el jukebox LAN de SPIN (con enlaces de invitación sin depender de cookies), se hicieron cancelables las esperas de datos y recuperación de seeks en audio nativo, se rechazaron rangos HTTP inválidos, se acotó la espera inicial de yt-dlp y se validó la resolución real de base.js de YouTube.",
          en: "Required session tokens and origin checks on the SPIN LAN jukebox (with cookie-free invite links), made native-audio buffer waits cancellable with seek recovery, rejected invalid HTTP byte ranges, bounded yt-dlp startup with stderr draining, and validated real YouTube base.js resolution.",
        },
      },
    ],
  },
  {
    version: "1.5.1",
    items: [
      {
        category: "new",
        title: {
          es: "Controles multimedia nativos en Windows (SMTC)",
          en: "Native Windows media controls (SMTC)",
        },
        description: {
          es: "Gyro ahora se registra en el panel multimedia de Windows con portada, metadatos y barra de progreso, permitiendo pausar, reanudar y cambiar canciones desde audífonos y teclas multimedia.",
          en: "Gyro now registers with Windows System Media Transport Controls with artwork, metadata, and timeline, enabling headphones and media keys to control playback.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Audio Focus y ducking suave en Android",
          en: "Android Audio Focus & smooth ducking",
        },
        description: {
          es: "Gestión nativa de Audio Focus para pausar y reanudar con fade en llamadas telefónicas, y bajar/recuperar el volumen suavemente ante notificaciones sin cortes bruscos.",
          en: "Native Audio Focus handling to smoothly pause/resume on phone calls and ease volume down and back up on notifications without abrupt drops.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Reproductor flotante, búsqueda móvil y tarjetas de géneros",
          en: "Floating player tabs, mobile search & mood/genre cards",
        },
        description: {
          es: "Barra flotante uniforme de 3 pestañas (Reproductor, Letra, Cola) con fondo dinámico persistente sin parpadeos, búsqueda móvil integrada en la barra inferior con header flotante y pills ligadas, tarjetas renovadas de Estados de ánimo y Géneros, y skeleton loaders con shimmer.",
          en: "Uniform 3-tab floating player capsule (Player, Lyrics, Queue) with flicker-free persistent dynamic backdrop, mobile Search tab with floating blur header and attached filter pills, redesigned Moods & Genres cards, and shimmer skeleton loaders.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Reproducción sin restricción de catálogo, estabilidad y detalles",
          en: "Unrestricted playback, stability & polish fixes",
        },
        description: {
          es: "Eliminada la restricción exclusiva del catálogo ATV de YouTube Music, corregido el panic de QuickJS en hilos Tokio, arreglado el doble clic/arrastre de la barra superior en escritorio, habilitadas sugerencias de cola para invitados en SPIN, y corregida la separación de artistas con '&'.",
          en: "Removed the YouTube Music ATV-only playback restriction, fixed a QuickJS panic on Tokio worker threads, fixed desktop titlebar double-click/drag conflicts, enabled queue suggestions for SPIN guests, and fixed splitting of artist names containing '&'.",
        },
      },
    ],
  },
  {
    version: "1.5.0",
    items: [
      {
        category: "new",
        title: {
          es: "Nueva identidad visual Pulse y tipografía editorial",
          en: "Pulse visual identity & editorial typography",
        },
        description: {
          es: "Rediseño visual completo con superficies tonales Obsidian (oscuro) y Alabaster (claro) sin bordes innecesarios, acentos Emerald Jade, Ruby Crimson y Warm Gold, y fuentes autoalojadas Rubik, Plus Jakarta Sans y Spline Sans Mono.",
          en: "Complete visual refresh with borderless Obsidian (dark) and Alabaster (light) tonal surfaces, Emerald Jade, Ruby Crimson, and Warm Gold accents, plus self-hosted Rubik, Plus Jakarta Sans, and Spline Sans Mono typography.",
        },
      },
      {
        category: "new",
        title: {
          es: "Reproductor lateral rediseñado y mini-reproductor flotante móvil",
          en: "Redesigned sidebar player & floating mobile mini-player",
        },
        description: {
          es: "Eliminadas las pestañas inferiores del reproductor: ahora integra el selector Canción/Video y menú de acciones en la cabecera, metadatos asimétricos y una tarjeta inferior expandible con vista previa en vivo de Letra, Cola y Similares, además de una card flotante con barra de progreso en móvil.",
          en: "Removed bottom player tabs in favor of a header Song/Video toggle, overflow actions menu, asymmetric metadata, and a live expandable Peek Card for Lyrics, Queue, and Related tracks, alongside a floating mobile mini-player card.",
        },
      },
      {
        category: "new",
        title: {
          es: "Discografía completa de artistas y vista de álbum enriquecida",
          en: "Complete artist discography & enriched album view",
        },
        description: {
          es: "Los artistas ahora cargan todos sus álbumes, sencillos y EPs con una página dedicada de discografía completa (filtros y ordenación); las vistas de álbum incorporan año, descripción expandible, Otras versiones y Lanzamientos para ti.",
          en: "Artist pages now fetch all studio albums, singles, and EPs with a dedicated discography grid (tabs and sorting), while album pages add release year, expandable description, Other Versions, and Releases for You carousels.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Audio nativo en Windows y persistencia fiable de la cola",
          en: "Windows native audio stability & reliable queue persistence",
        },
        description: {
          es: "Estabilizado el motor WASAPI en Windows (buffer de 100 ms, prioridad Pro Audio, cola sin bloqueos y crossfade preciso) y corregida la pérdida de la cola al abrir o cerrar la app mediante respaldo síncrono y guardado serializado.",
          en: "Stabilized Windows WASAPI playback (100ms buffer, Pro Audio priority, lock-free command queue, and accurate crossfade) and fixed queue loss across app restarts with synchronous backup and serialized session saves.",
        },
      },
    ],
  },
  {
    version: "1.4.1",
    items: [
      {
        category: "fixed",
        title: {
          es: "Reproducción continua en segundo plano en Android",
          en: "Seamless background track transitions on Android",
        },
        description: {
          es: "Se evitó que Chromium suspenda el WebView al pasar a segundo plano durante la reproducción, se mantiene activo el servicio en primer plano entre cambios de canción y se mejoraron los reintentos de reproducción para que la siguiente pista arranque sola sin quedarse pausada.",
          en: "Prevented Chromium from hiding/suspending the WebView while music is playing in the background, kept the foreground service and wake lock active across track transitions, and improved playback retries so the next song starts automatically without stalling paused.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Etiqueta del anfitrión en la cola de modo SPIN",
          en: "Host attribution in the SPIN queue",
        },
        description: {
          es: "Ahora las canciones que agrega manualmente el anfitrión en modo SPIN también muestran «Por {nombre}» en la cola (tanto en la app como en la web de invitados Wi-Fi), sin aplicarse a las canciones añadidas automáticamente por autoplay o radio.",
          en: "Songs manually added by the host in SPIN mode now display a “By {name}” badge in both the app queue and the Wi-Fi web guest queue, while automatically queued autoplay and radio tracks remain unlabeled.",
        },
      },
    ],
  },
  {
    version: "1.4.0",
    items: [
      {
        category: "new",
        title: {
          es: "Motor de letras a 60 FPS, Better Lyrics TTML y alineación inteligente",
          en: "60 FPS lyrics engine, Better Lyrics TTML & smart vocal alignment",
        },
        description: {
          es: "Nuevo renderizado imperativo acelerado por GPU sin re-renders por frame, interpolación de reloj monotónico, soporte TTML de Better Lyrics (agentes vocales, secciones, romanización y traducción) y posicionamiento automático izquierda / centro / derecha.",
          en: "New imperative GPU-composited karaoke renderer with zero per-frame re-renders, monotonic clock interpolation, Better Lyrics TTML support (vocal agents, song parts, romanization & translations), and automatic left / center / right vocal alignment.",
        },
      },
      {
        category: "new",
        title: {
          es: "Estudio de tarjetas compartibles y exportación PNG nativa",
          en: "Redesigned Share Studio & native PNG export",
        },
        description: {
          es: "Nueva vista de estudio en 2 columnas para escritorio, portadas con esquinas redondeadas estándar, guardado directo en PNG para escritorio y Android, hoja de compartir nativa y copia al portapapeles.",
          en: "New 2-column desktop Share Studio, standard rounded album corners, direct PNG save on desktop and Android, native share sheet / Web Share integration, and clipboard copy.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Portadas animadas en MP4 directo y navegación renovada",
          en: "Direct MP4 animated covers & refreshed navigation",
        },
        description: {
          es: "Las portadas animadas ahora priorizan MP4 directo sin cargar hls.js cuando está disponible; además se unificaron las filas de canciones con ecualizador EqBars, se movió Ajustes al pie del panel lateral y se fijaron cabeceras en modales con scroll.",
          en: "Animated covers now prioritize direct MP4 streams without loading hls.js when available, alongside unified TrackRow rows with live EqBars, Settings in the sidebar footer, and pinned headers on scrollable modals.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Actualizador, perfil SPIN y estabilidad en móvil",
          en: "Updater error handling, SPIN profile saving & mobile polish",
        },
        description: {
          es: "Mensajes claros de error en el actualizador, botón explícito de Guardar para el perfil SPIN y correcciones de enfoque/escala en WebView móvil.",
          en: "Clearer error reporting in the updater, an explicit Save flow for SPIN profile edits, and mobile WebView focus and scaling fixes.",
        },
      },
    ],
  },
  {
    version: "1.3.0",
    items: [
      {
        category: "new",
        title: {
          es: "Modo SPIN renovado con perfiles, avatares y tarjeta compartible",
          en: "Revamped SPIN Mode with profiles, avatars & shareable cards",
        },
        description: {
          es: "Protocolo SPIN v2 con sincronización por reloj, perfil propio con recortador de foto, barra en vivo, lista de participantes con búsqueda, exclusión mutua con Jukebox Wi-Fi y nueva tarjeta visual (9:16, 4:5 y 1:1) para compartir lo que estás escuchando juntos.",
          en: "SPIN protocol v2 with clock sync, custom profile & photo cropper, live status bar, searchable participants list, mutual exclusion with Wi-Fi Jukebox, and new shareable session cards (9:16, 4:5 & 1:1) to show what you are listening to together.",
        },
      },
      {
        category: "new",
        title: {
          es: "Ajustes rediseñados y adaptativos",
          en: "Redesigned adaptive Settings",
        },
        description: {
          es: "Nueva navegación por secciones (Índice en móvil y panel maestro-detalle en escritorio) con apartados claros para Perfil SPIN, Apariencia, Audio y Almacenamiento.",
          en: "New section-based navigation (index view on mobile and master-detail layout on desktop) with dedicated sections for SPIN Profile, Appearance, Audio, and Storage.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Cola limpia para canciones individuales",
          en: "Clean queue for standalone tracks",
        },
        description: {
          es: "Al iniciar una canción suelta desde Inicio, Búsqueda, Artista o Recientes se agrega sola a la cola y las similares aparecen en «Sugerencias a continuación»; solo álbumes, playlists, favoritos y «Reproducir todo» cargan la lista completa.",
          en: "Playing a standalone track from Home, Search, Artist, or Recents queues only that song while similar tracks stay in Up Next Suggestions; only albums, playlists, favorites, and Play All load full lists.",
        },
      },
      {
        category: "improved",
        title: {
          es: "Arranque mucho más ligero (-58% de JS inicial)",
          en: "Much lighter startup (-58% initial JS)",
        },
        description: {
          es: "Carga diferida del reproductor lateral y subpaneles, idioma bajo demanda, eliminación de comentarios duplicados en iconos, arranque IPC escalonado y content-visibility en listas largas.",
          en: "Lazy-loaded player sidebar and sub-panes, on-demand locale loading, stripped duplicate icon comments, staggered startup IPC, and content-visibility for long track lists.",
        },
      },
      {
        category: "fixed",
        title: {
          es: "Reproducción fiable al iniciar en Windows y desconexión limpia en SPIN",
          en: "Reliable Windows startup playback & clean SPIN disconnect",
        },
        description: {
          es: "Renovación automática de visitorData si YouTube rechaza el token inicial (evitando errores falsos de yt-dlp en Windows), manejo limpio al cerrar sesión el anfitrión en SPIN y filas compactas legibles en la cola lateral.",
          en: "Automatic visitorData refresh when YouTube rejects the initial token (preventing false yt-dlp errors on Windows), graceful host shutdown handling in SPIN, and readable compact rows in the sidebar queue.",
        },
      },
    ],
  },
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
