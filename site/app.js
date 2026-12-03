const REPO = "PinedaMB/gyro";
const FALLBACK_VERSION = "v1.2.2";

const TRANSLATIONS = {
  es: {
    metaTitle: "Gyro — Tu reproductor nativo de música, sin distracciones",
    metaDesc:
      "Reproductor nativo de YouTube Music en Rust y Tauri v2. Sin anuncios, sin cuentas, con karaoke palabra por palabra, EQ de 5 bandas, descargas offline y Modo SPIN.",
    skipLink: "Saltar al contenido",
    navPrimaryLabel: "Principal",
    navModes: "Modos",
    navCapabilities: "Capacidades",
    navParty: "Modo Fiesta",
    navDownload: "Descargar",
    navGetGyro: "Obtener Gyro",
    heroLine1: "Eleva tu",
    heroLine2Light: "forma de",
    heroLine2Bold: "Escuchar",
    heroExplore: "EXPLORAR",
    heroSub:
      "Reproductor nativo de YouTube Music en Rust y Tauri v2. Sin anuncios, sin cuentas, con audio Opus 48 kHz, letras karaoke sincronizadas y Modo SPIN.",
    heroStatSub: "Linux, Windows, macOS y Android",
    dockHomeTitle: "Inicio — Modo Oscuro",
    dockHomeLightTitle: "Inicio — Modo Claro",
    dockHomeSub: "Opus 48 kHz · EQ 5 Bandas · Crossfade",
    dockSwitchLight: "Ver Claro",
    dockSwitchDark: "Ver Oscuro",
    ctaPrimaryGeneric: "Descargar Gratis",
    ctaPrimaryLinux: "Descargar para Linux",
    ctaPrimaryWindows: "Descargar para Windows",
    ctaPrimaryMac: "Descargar para macOS",
    ctaPrimaryAndroid: "Descargar para Android",
    ctaFreeMeta: "Open Source MIT",
    modesTitleBold: "Modos",
    modesTitleLight: "del Reproductor",
    modesSeeAll: "VER GALERÍA",
    mode1Title: "Inicio Inteligente",
    mode1Sub: "Mixes, historial y modo claro/oscuro",
    mode2Title: "Modo Fiesta",
    mode2Sub: "Karaoke palabra por palabra",
    mode3Title: "Modo SPIN",
    mode3Sub: "Jukebox Wi-Fi con QR y salas P2P",
    mode4Title: "Playlists & Offline",
    mode4Sub: "Descargas completas e importador Spotify",
    capTitleBold: "Capacidades",
    capTitleLight: "del Motor",
    capIntro:
      "Diseñado desde cero en Rust para reproducir música al instante, sin bloqueos, sin anuncios y con control total sobre tu sonido.",
    cap1Title: "Audio Nativo en Rust",
    cap1Meta: "Opus 48 kHz · EQ 5 Bandas",
    cap1Desc:
      "Decodificación directa Opus 48 kHz, precarga de pistas, crossfade configurable (0–10 s), normalización de volumen, ecualizador de 5 bandas y SponsorBlock automático para saltar partes no musicales.",
    cap2Title: "Letras Karaoke Sincronizadas",
    cap2Meta: "Palabra por palabra · Traducción",
    cap2Desc:
      "Sigue cada sílaba en tiempo real, traduce al español o inglés, activa romanización para coreano, japonés, cirílico o griego y exporta tus versos favoritos como tarjetas PNG listas para compartir.",
    cap3Title: "Modo SPIN Colaborativo",
    cap3Meta: "Jukebox Wi-Fi QR · Salas P2P",
    cap3Desc:
      "Abre una sala local y muestra un código QR para que tus amigos agreguen canciones desde el navegador de su celular sin instalar apps, o escucha en sincronía remota con código de invitación.",
    cap4Title: "Biblioteca Offline y Privada",
    cap4Meta: "0 Cuentas · Spotify Import",
    cap4Desc:
      "Descarga favoritos y playlists completas (audio, portadas y letras) para escuchar sin internet. Importa playlists desde Spotify o CSV, guarda respaldos JSON y conecta opcionalmente Discord, Last.fm o ListenBrainz.",
    cap5Title: "7 Temas y Multiplataforma",
    cap5Meta: "Oscuro · Claro · Atajos",
    cap5Desc:
      "Alterna entre modo oscuro, claro y sistema con 7 paletas (Gyro, AMOLED, Catppuccin, Nord, Naomi Bloom, Tokyo Night, Gruvbox), controles multimedia del sistema y atajos de teclado instantáneos.",
    capPreviewSettings: "Ver ajustes de audio →",
    capPreviewParty: "Ver Modo Fiesta →",
    capPreviewSpin: "Ver Modo SPIN →",
    capPreviewPlaylist: "Ver biblioteca →",
    capPreviewSearch: "Ver búsqueda y temas →",
    partyTitleBold: "Disfruta el",
    partyTitleLight: "Modo Fiesta en Vivo",
    partyOpenFull: "PANTALLA COMPLETA",
    partyLyric1: "Iluminación dinámica desde la portada",
    partyLyric2: "Sincronización palabra por palabra en vivo",
    partyLyric3: "Traducción, romanización y tarjetas PNG",
    partyCardTitle: "Karaoke a Pantalla Completa",
    partyCardSub:
      "Convierte cualquier pantalla en un escenario con letras palabra por palabra, fondo reactivo a la carátula y tarjetas compartibles.",
    keySearch: "Buscar",
    keyPlay: "Play / Pausa",
    keySeek: "±5 seg",
    keyNext: "Siguiente",
    keyMute: "Silenciar",
    dlTitleLight: "Escucha Gyro en",
    dlTitleBold: "todos tus dispositivos",
    dlSub:
      "Instaladores oficiales compilados automáticamente en GitHub Releases. Gratis, sin anuncios y de código abierto.",
    recommended: "Recomendado",
    linuxDesc: "AppImage universal, paquetes .rpm y .deb para Fedora, Ubuntu, Arch y SteamOS.",
    windowsDesc: "Instalador nativo y ligero para Windows 10 y Windows 11 (x64).",
    macDesc: "Paquete .dmg para Apple Silicon e Intel. Incluye nota rápida para Gatekeeper.",
    macTipBtn: "Nota Gatekeeper",
    androidDesc: "APK nativo ARM64 para Android 8.0+ con reproducción en segundo plano y Modo Fiesta.",
    allReleases: "Ver todas las versiones y checksums en GitHub",
    footerTagline: "Tu música, sin distracciones, en cada dispositivo. Código abierto bajo licencia MIT.",
    footerColPlayer: "Reproductor",
    footerColPlatforms: "Plataformas",
    footerColProject: "Proyecto",
    footerRepo: "Repositorio",
    footerReleases: "Releases",
    footerIssues: "Reportar problema",
    footerNote: "Hecho por PinedaMB · No afiliado con YouTube ni Google.",
    tabHome: "Inicio",
    tabHomeLight: "Modo Claro",
    tabParty: "Modo Fiesta",
    tabSpin: "Modo SPIN",
    tabSearch: "Búsqueda",
    tabPlaylist: "Playlists",
    tabSettings: "Ajustes",
    shotHomeTitle: "Inicio — Modo Oscuro",
    shotHomeDesc: "Mixes personalizados, historial local y controles nativos en modo Obsidian Jade.",
    shotHomeLightTitle: "Inicio — Modo Claro",
    shotHomeLightDesc: "Paleta Pearl Jade de alto contraste diseñada para entornos iluminados.",
    shotPartyTitle: "Modo Fiesta — Karaoke en Vivo",
    shotPartyDesc: "Letras sincronizadas palabra por palabra con iluminación dinámica de la carátula.",
    shotSpinTitle: "Modo SPIN — Jukebox Colaborativo",
    shotSpinDesc: "Comparte un QR en tu Wi-Fi o un código de sala P2P para armar la cola entre amigos.",
    shotSearchTitle: "Búsqueda Instantánea",
    shotSearchDesc: "Encuentra canciones, álbumes, artistas y playlists al instante con Ctrl+K.",
    shotPlaylistTitle: "Playlists y Modo Offline",
    shotPlaylistDesc: "Descarga audio, portadas y letras para escuchar sin conexión o importa desde Spotify.",
    shotSettingsTitle: "Ajustes y Motor de Audio",
    shotSettingsDesc: "Ecualizador de 5 bandas, crossfade, 7 paletas de color, caché y respaldos JSON.",
    macModalTitle: "Instalación en macOS",
    macModalDesc:
      "Las compilaciones .dmg de macOS están firmadas ad-hoc. Si Gatekeeper indica que GyroTube está dañado, arrastra GyroTube.app a Aplicaciones y ejecuta este comando en Terminal:",
    copyBtn: "Copiar",
    copiedBtn: "¡Copiado!",
    wavePauseLabel: "Pausar animación de audio",
    wavePlayLabel: "Reanudar animación de audio",
  },
  en: {
    metaTitle: "Gyro — Your native, distraction-free music player",
    metaDesc:
      "Native YouTube Music client built with Rust and Tauri v2. Ad-free, no accounts, word-by-word karaoke lyrics, 5-band EQ, offline downloads, and SPIN Mode.",
    skipLink: "Skip to content",
    navPrimaryLabel: "Primary",
    navModes: "Modes",
    navCapabilities: "Capabilities",
    navParty: "Party Mode",
    navDownload: "Download",
    navGetGyro: "Get Gyro",
    heroLine1: "Elevate your",
    heroLine2Light: "way of",
    heroLine2Bold: "Listening",
    heroExplore: "EXPLORE",
    heroSub:
      "Native YouTube Music player built with Rust and Tauri v2. No ads, no accounts — just 48 kHz Opus audio, synced karaoke lyrics, and collaborative SPIN Mode.",
    heroStatSub: "Linux, Windows, macOS & Android",
    dockHomeTitle: "Home — Dark Mode",
    dockHomeLightTitle: "Home — Light Mode",
    dockHomeSub: "48 kHz Opus · 5-Band EQ · Crossfade",
    dockSwitchLight: "Light Mode",
    dockSwitchDark: "Dark Mode",
    ctaPrimaryGeneric: "Download Free",
    ctaPrimaryLinux: "Download for Linux",
    ctaPrimaryWindows: "Download for Windows",
    ctaPrimaryMac: "Download for macOS",
    ctaPrimaryAndroid: "Download for Android",
    ctaFreeMeta: "MIT Open Source",
    modesTitleBold: "Player",
    modesTitleLight: "Modes",
    modesSeeAll: "VIEW GALLERY",
    mode1Title: "Smart Home",
    mode1Sub: "Mixes, history & light/dark themes",
    mode2Title: "Party Mode",
    mode2Sub: "Word-by-word synced karaoke",
    mode3Title: "SPIN Mode",
    mode3Sub: "Wi-Fi QR jukebox & P2P rooms",
    mode4Title: "Playlists & Offline",
    mode4Sub: "Full downloads & Spotify import",
    capTitleBold: "Engine",
    capTitleLight: "Capabilities",
    capIntro:
      "Built from scratch in Rust for instant, glitch-free playback with zero ads and complete control over your sound.",
    cap1Title: "Pure-Rust Audio Engine",
    cap1Meta: "48 kHz Opus · 5-Band EQ",
    cap1Desc:
      "Native 48 kHz Opus decoding, gapless preloading, configurable crossfade (0–10 s), volume normalization, 5-band equalizer, and optional SponsorBlock to skip non-music segments.",
    cap2Title: "Synced Karaoke Lyrics",
    cap2Meta: "Word-by-word · Translation",
    cap2Desc:
      "Follow every syllable in real time, translate between English and Spanish, view romanized pronunciation for Korean, Japanese, Cyrillic, or Greek, and export shareable PNG lyric cards.",
    cap3Title: "Collaborative SPIN Mode",
    cap3Meta: "Wi-Fi QR Jukebox · P2P Rooms",
    cap3Desc:
      "Open a local room and show a QR code so guests can queue tracks from their phone browser with no app needed, or listen in sync remotely with an invite code.",
    cap4Title: "Private Offline Library",
    cap4Meta: "No Accounts · Spotify Import",
    cap4Desc:
      "Download favorites and full playlists (audio, artwork, and lyrics) for offline listening. Import Spotify or CSV playlists, keep JSON backups, and optionally connect Discord, Last.fm, or ListenBrainz.",
    cap5Title: "7 Themes & Cross-Platform",
    cap5Meta: "Dark · Light · Shortcuts",
    cap5Desc:
      "Switch between Dark, Light, and System modes across 7 curated palettes (Gyro, AMOLED, Catppuccin, Nord, Naomi Bloom, Tokyo Night, Gruvbox), with system media controls and keyboard shortcuts.",
    capPreviewSettings: "View audio settings →",
    capPreviewParty: "View Party Mode →",
    capPreviewSpin: "View SPIN Mode →",
    capPreviewPlaylist: "View library →",
    capPreviewSearch: "View search & themes →",
    partyTitleBold: "Enjoy",
    partyTitleLight: "Party Mode Live",
    partyOpenFull: "FULLSCREEN VIEW",
    partyLyric1: "Dynamic ambient lighting from cover art",
    partyLyric2: "Live word-by-word karaoke sync",
    partyLyric3: "Translation, romanization & PNG cards",
    partyCardTitle: "Fullscreen Karaoke Stage",
    partyCardSub:
      "Turn any display into a live karaoke stage with word-by-word synced lyrics, cover-reactive lighting, and shareable lyric cards.",
    keySearch: "Search",
    keyPlay: "Play / Pause",
    keySeek: "±5 sec",
    keyNext: "Next track",
    keyMute: "Mute",
    dlTitleLight: "Listen with Gyro on",
    dlTitleBold: "every device",
    dlSub: "Official installers automatically built on GitHub Releases. Free, ad-free, and open source.",
    recommended: "Recommended",
    linuxDesc: "Universal AppImage, .rpm and .deb packages for Fedora, Ubuntu, Arch, and SteamOS.",
    windowsDesc: "Fast native installer for Windows 10 and Windows 11 (x64).",
    macDesc: "Native .dmg package for Apple Silicon and Intel. Includes quick Gatekeeper note.",
    macTipBtn: "Gatekeeper Note",
    androidDesc: "Native ARM64 APK for Android 8.0+ with background playback and Party Mode.",
    allReleases: "Browse all releases & checksums on GitHub",
    footerTagline: "Your music, without distractions, on every device. Open source under MIT.",
    footerColPlayer: "Player",
    footerColPlatforms: "Platforms",
    footerColProject: "Project",
    footerRepo: "Repository",
    footerReleases: "Releases",
    footerIssues: "Report an issue",
    footerNote: "Created by PinedaMB · Not affiliated with YouTube or Google.",
    tabHome: "Home",
    tabHomeLight: "Light Mode",
    tabParty: "Party Mode",
    tabSpin: "SPIN Mode",
    tabSearch: "Search",
    tabPlaylist: "Playlists",
    tabSettings: "Settings",
    shotHomeTitle: "Home — Dark Mode",
    shotHomeDesc: "Custom mixes, local listening history, and native controls in Obsidian Jade.",
    shotHomeLightTitle: "Home — Light Mode",
    shotHomeLightDesc: "High-contrast Pearl Jade palette crafted for bright environments.",
    shotPartyTitle: "Party Mode — Live Karaoke",
    shotPartyDesc: "Word-by-word synced lyrics with dynamic cover-art ambient lighting.",
    shotSpinTitle: "SPIN Mode — Collaborative Jukebox",
    shotSpinDesc: "Share a Wi-Fi QR code or remote P2P room code to build the queue together.",
    shotSearchTitle: "Instant Search",
    shotSearchDesc: "Find tracks, albums, artists, and playlists instantly with Ctrl+K.",
    shotPlaylistTitle: "Playlists & Offline Mode",
    shotPlaylistDesc: "Save audio, artwork, and lyrics offline or import playlists from Spotify.",
    shotSettingsTitle: "Settings & Audio Engine",
    shotSettingsDesc: "5-band EQ, crossfade, 7 color palettes, smart cache, and JSON backups.",
    macModalTitle: "macOS Installation Note",
    macModalDesc:
      "Pre-built macOS .dmg releases are ad-hoc signed. If Gatekeeper reports GyroTube is damaged, drag GyroTube.app to Applications and run this command in Terminal:",
    copyBtn: "Copy",
    copiedBtn: "Copied!",
    wavePauseLabel: "Pause audio animation",
    wavePlayLabel: "Resume audio animation",
  },
};

const LIGHTBOX_SHOTS = {
  home: { src: "assets/screenshots/home-dark.png", titleKey: "shotHomeTitle", descKey: "shotHomeDesc" },
  homeLight: { src: "assets/screenshots/home-light.png", titleKey: "shotHomeLightTitle", descKey: "shotHomeLightDesc" },
  party: { src: "assets/screenshots/party-mode.png", titleKey: "shotPartyTitle", descKey: "shotPartyDesc" },
  spin: { src: "assets/screenshots/SPIN-mode.png", titleKey: "shotSpinTitle", descKey: "shotSpinDesc" },
  search: { src: "assets/screenshots/search-dark.png", titleKey: "shotSearchTitle", descKey: "shotSearchDesc" },
  playlist: { src: "assets/screenshots/playlist.png", titleKey: "shotPlaylistTitle", descKey: "shotPlaylistDesc" },
  settings: { src: "assets/screenshots/settings.png", titleKey: "shotSettingsTitle", descKey: "shotSettingsDesc" },
};

function prefersReducedMotion() {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function detectLanguage() {
  const saved = localStorage.getItem("gyro.site.lang");
  if (saved === "es" || saved === "en") return saved;
  return (navigator.language || "en").toLowerCase().startsWith("es") ? "es" : "en";
}

function detectOS() {
  const ua = navigator.userAgent.toLowerCase();
  if (ua.includes("android")) return "android";
  if (ua.includes("win")) return "windows";
  if (ua.includes("mac os") || ua.includes("macintosh")) return "macos";
  if (ua.includes("linux")) return "linux";
  return "other";
}

let currentLang = detectLanguage();
let currentShot = "home";
let heroLightPreview = false;
let motionPlaying = !prefersReducedMotion();
let lyricIndex = 0;
const visitorOS = detectOS();

function t(key) {
  return TRANSLATIONS[currentLang][key] ?? TRANSLATIONS.en[key] ?? key;
}

function updateHeroPreview() {
  const img = document.getElementById("hero-player-img");
  const title = document.getElementById("dock-mode-title");
  const btn = document.getElementById("hero-theme-toggle");
  if (img) {
    img.src = heroLightPreview ? "assets/screenshots/home-light.png" : "assets/screenshots/home-dark.png";
    img.alt = t(heroLightPreview ? "dockHomeLightTitle" : "dockHomeTitle");
  }
  if (title) {
    title.textContent = t(heroLightPreview ? "dockHomeLightTitle" : "dockHomeTitle");
  }
  if (btn) {
    btn.setAttribute("aria-pressed", String(heroLightPreview));
    btn.textContent = t(heroLightPreview ? "dockSwitchDark" : "dockSwitchLight");
  }
}

function updateWaveButtonLabel() {
  const wavePill = document.getElementById("wave-pill");
  const waveBtn = document.getElementById("wave-toggle");
  if (wavePill) wavePill.setAttribute("data-playing", String(motionPlaying));
  if (waveBtn) waveBtn.setAttribute("aria-label", t(motionPlaying ? "wavePauseLabel" : "wavePlayLabel"));
  document.body.setAttribute("data-motion-paused", String(!motionPlaying));
}

function applyLanguage(lang) {
  currentLang = lang;
  localStorage.setItem("gyro.site.lang", lang);
  document.documentElement.lang = lang;
  document.title = t("metaTitle");
  const desc = document.querySelector('meta[name="description"]');
  if (desc) desc.setAttribute("content", t("metaDesc"));

  const primaryNav = document.getElementById("primary-nav");
  if (primaryNav) primaryNav.setAttribute("aria-label", t("navPrimaryLabel"));

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  });

  document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
    btn.setAttribute("aria-pressed", String(btn.getAttribute("data-lang-btn") === lang));
  });

  const ctaLabel = document.getElementById("hero-cta-label");
  if (ctaLabel) {
    if (visitorOS === "linux") ctaLabel.textContent = t("ctaPrimaryLinux");
    else if (visitorOS === "windows") ctaLabel.textContent = t("ctaPrimaryWindows");
    else if (visitorOS === "macos") ctaLabel.textContent = t("ctaPrimaryMac");
    else if (visitorOS === "android") ctaLabel.textContent = t("ctaPrimaryAndroid");
    else ctaLabel.textContent = t("ctaPrimaryGeneric");
  }

  updateHeroPreview();
  updateWaveButtonLabel();
  setLightboxShot(currentShot);
}

/* ==================== INTRO SPLASH ==================== */
function initIntroSplash() {
  const splash = document.getElementById("intro-splash");
  if (!splash) return;
  if (prefersReducedMotion()) {
    splash.classList.remove("is-active", "is-leaving");
    return;
  }

  window.setTimeout(() => {
    splash.classList.add("is-leaving");
    window.setTimeout(() => {
      splash.classList.remove("is-active", "is-leaving");
    }, 580);
  }, 750);
}

/* ==================== LIGHTBOX & NATIVE DIALOGS ==================== */
function setLightboxShot(shotKey) {
  const shot = LIGHTBOX_SHOTS[shotKey] ?? LIGHTBOX_SHOTS.home;
  currentShot = shotKey in LIGHTBOX_SHOTS ? shotKey : "home";

  const img = document.getElementById("lightbox-img");
  const title = document.getElementById("lightbox-title");
  const desc = document.getElementById("lightbox-desc");

  if (img) {
    img.src = shot.src;
    img.alt = t(shot.titleKey);
  }
  if (title) title.textContent = t(shot.titleKey);
  if (desc) desc.textContent = t(shot.descKey);

  document.querySelectorAll("[data-lb-shot]").forEach((btn) => {
    btn.setAttribute("aria-selected", String(btn.getAttribute("data-lb-shot") === currentShot));
  });
}

function initDialogs() {
  const lightbox = document.getElementById("lightbox-dialog");
  const macDialog = document.getElementById("macos-dialog");

  document.querySelectorAll("[data-lightbox-open]").forEach((trigger) => {
    trigger.addEventListener("click", () => {
      const key = trigger.getAttribute("data-lightbox-open") || "home";
      setLightboxShot(key);
      if (lightbox && typeof lightbox.showModal === "function") {
        lightbox.showModal();
      }
    });
  });

  const lbTabs = Array.from(document.querySelectorAll("[data-lb-shot]"));
  lbTabs.forEach((tab, idx) => {
    tab.addEventListener("click", () => {
      const key = tab.getAttribute("data-lb-shot");
      if (key) setLightboxShot(key);
    });
    tab.addEventListener("keydown", (e) => {
      let nextIdx = -1;
      if (e.key === "ArrowRight") nextIdx = (idx + 1) % lbTabs.length;
      else if (e.key === "ArrowLeft") nextIdx = (idx - 1 + lbTabs.length) % lbTabs.length;
      else if (e.key === "Home") nextIdx = 0;
      else if (e.key === "End") nextIdx = lbTabs.length - 1;
      if (nextIdx >= 0) {
        e.preventDefault();
        const nextTab = lbTabs[nextIdx];
        const key = nextTab.getAttribute("data-lb-shot");
        if (key) setLightboxShot(key);
        nextTab.focus();
      }
    });
  });

  const openMacBtn = document.getElementById("open-macos-note");
  if (openMacBtn && macDialog) {
    openMacBtn.addEventListener("click", () => {
      if (typeof macDialog.showModal === "function") macDialog.showModal();
    });
  }

  const copyBtn = document.getElementById("copy-macos-cmd");
  const cmdEl = document.getElementById("macos-cmd");
  if (copyBtn && cmdEl) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(cmdEl.textContent || "");
        copyBtn.textContent = t("copiedBtn");
        window.setTimeout(() => {
          copyBtn.textContent = t("copyBtn");
        }, 1800);
      } catch {
        // Clipboard permission unavailable
      }
    });
  }

  // Mandatory fallback for browsers without native <dialog closedby="any">
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    const isOutside = (e, dialog) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    document.querySelectorAll('dialog[closedby="any"]').forEach((dialog) => {
      let pressedOutside = false;
      dialog.addEventListener("pointerdown", (e) => {
        pressedOutside = isOutside(e, dialog);
      });
      dialog.addEventListener("pointerup", (e) => {
        if (pressedOutside && isOutside(e, dialog)) dialog.close();
      });
    });
  }
}

/* ==================== CAPABILITIES ACCORDION ==================== */
function initCapabilitiesAccordion() {
  const rows = document.querySelectorAll("[data-cap-row]");
  rows.forEach((row) => {
    const trigger = row.querySelector(".capability-trigger");
    if (!trigger) return;
    trigger.addEventListener("click", () => {
      const willOpen = !row.classList.contains("is-open");
      rows.forEach((other) => {
        other.classList.remove("is-open");
        const otherBtn = other.querySelector(".capability-trigger");
        if (otherBtn) otherBtn.setAttribute("aria-expanded", "false");
      });
      if (willOpen) {
        row.classList.add("is-open");
        trigger.setAttribute("aria-expanded", "true");
      }
    });
  });
}

/* ==================== LIVE LYRIC TICKER ==================== */
function initLyricTicker() {
  const keys = ["partyLyric1", "partyLyric2", "partyLyric3"];
  const el = document.getElementById("lyric-ticker-text");
  if (!el) return;

  window.setInterval(() => {
    if (!motionPlaying || prefersReducedMotion()) return;
    lyricIndex = (lyricIndex + 1) % keys.length;
    el.textContent = t(keys[lyricIndex]);
  }, 3800);
}

/* ==================== GITHUB RELEASES HYDRATION ==================== */
function highlightRecommendedOS() {
  if (visitorOS === "other") return;
  const card = document.querySelector(`[data-os-card="${visitorOS}"]`);
  if (card) card.classList.add("recommended");
}

async function hydrateLatestRelease() {
  const versionEls = document.querySelectorAll("[data-release-version]");
  versionEls.forEach((el) => {
    el.textContent = FALLBACK_VERSION;
  });

  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) return;
    const data = await res.json();
    const tag = typeof data.tag_name === "string" ? data.tag_name : FALLBACK_VERSION;
    const assets = Array.isArray(data.assets) ? data.assets : [];

    versionEls.forEach((el) => {
      el.textContent = tag;
    });

    const findAsset = (predicate) =>
      assets.find((a) => typeof a.name === "string" && predicate(a.name.toLowerCase()))?.browser_download_url;

    const urls = {
      appimage: findAsset((n) => n.endsWith(".appimage") && !n.endsWith(".sig")),
      deb: findAsset((n) => n.endsWith(".deb")),
      rpm: findAsset((n) => n.endsWith(".rpm")),
      exe: findAsset((n) => n.endsWith(".exe") && !n.endsWith(".sig")),
      msi: findAsset((n) => n.endsWith(".msi") && !n.endsWith(".sig")),
      dmg: findAsset((n) => n.endsWith(".dmg")),
      apk: findAsset((n) => n.endsWith(".apk")),
    };

    Object.entries(urls).forEach(([key, url]) => {
      if (!url) return;
      document.querySelectorAll(`[data-asset="${key}"]`).forEach((link) => {
        link.setAttribute("href", url);
      });
    });

    const heroCta = document.getElementById("hero-cta");
    if (heroCta) {
      if (visitorOS === "linux" && urls.appimage) heroCta.setAttribute("href", urls.appimage);
      else if (visitorOS === "windows" && (urls.exe || urls.msi)) heroCta.setAttribute("href", urls.exe || urls.msi);
      else if (visitorOS === "macos" && urls.dmg) heroCta.setAttribute("href", urls.dmg);
      else if (visitorOS === "android" && urls.apk) heroCta.setAttribute("href", urls.apk);
    }
  } catch {
    // Fallback links remain pointing to GitHub Releases
  }
}

/* ==================== SCROLL REVEALS & GSAP ==================== */
function initScrollEffects() {
  const reveals = document.querySelectorAll(".reveal");
  if (!prefersReducedMotion() && "IntersectionObserver" in window) {
    document.documentElement.classList.add("js-reveal-ready");
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("visible");
            io.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12 },
    );
    reveals.forEach((el) => io.observe(el));
  }

  const gsap = window.gsap;
  const ScrollTrigger = window.ScrollTrigger;
  if (!gsap || !ScrollTrigger || prefersReducedMotion()) return;

  gsap.registerPlugin(ScrollTrigger);

  gsap.to("#scroll-progress", {
    scaleX: 1,
    ease: "none",
    scrollTrigger: {
      trigger: document.documentElement,
      start: "top top",
      end: "bottom bottom",
      scrub: 0.15,
    },
  });

  ["modes", "capabilities", "party", "download"].forEach((id) => {
    const section = document.getElementById(id);
    const link = document.querySelector(`.nav-links a[href="#${id}"]`);
    if (!section || !link) return;
    ScrollTrigger.create({
      trigger: section,
      start: "top 45%",
      end: "bottom 45%",
      onToggle: (self) => link.classList.toggle("active", self.isActive),
    });
  });

  gsap.from(".hero-anim", {
    y: 26,
    opacity: 0,
    duration: 0.78,
    stagger: 0.1,
    delay: 0.75,
    ease: "power3.out",
    clearProps: "transform,opacity",
  });
}

/* ==================== NAOMI BLOOM FAB ==================== */
function initNaomiFab() {
  const wrap = document.getElementById("naomi-fab-wrap");
  const fab = document.getElementById("naomi-fab");
  const img = fab?.querySelector(".naomi-fab-img");
  if (!wrap || !fab || !img) return;

  const symbols = ["💗", "🌻", "✨", "🌸", "💖"];
  let burstCounter = 0;
  let bounceTimer;

  fab.addEventListener("click", () => {
    if (prefersReducedMotion()) return;

    img.classList.remove("is-bouncing");
    window.clearTimeout(bounceTimer);
    requestAnimationFrame(() => {
      img.classList.add("is-bouncing");
      bounceTimer = window.setTimeout(() => {
        img.classList.remove("is-bouncing");
      }, 420);
    });

    const ripple = document.createElement("span");
    ripple.className = "naomi-ripple";
    ripple.setAttribute("aria-hidden", "true");
    fab.appendChild(ripple);
    window.setTimeout(() => ripple.remove(), 680);

    const created = [];
    for (let i = 0; i < 6; i += 1) {
      burstCounter += 1;
      const angle = (-170 + i * 20 + (Math.random() * 10 - 5)) * (Math.PI / 180);
      const dist = 62 + Math.random() * 34;
      const dx = Math.round(Math.cos(angle) * dist);
      const dy = Math.round(Math.sin(angle) * dist);
      const rot = Math.round(Math.random() * 34 - 17);

      const span = document.createElement("span");
      span.className = "naomi-burst";
      span.setAttribute("aria-hidden", "true");
      span.textContent = symbols[(burstCounter + i) % symbols.length];
      span.style.setProperty("--dx", `${dx}px`);
      span.style.setProperty("--dy", `${dy}px`);
      span.style.setProperty("--rot", `${rot}deg`);
      wrap.appendChild(span);
      created.push(span);
    }

    window.setTimeout(() => {
      created.forEach((el) => el.remove());
    }, 950);
  });
}

/* ==================== BOOTSTRAP ==================== */
document.addEventListener("DOMContentLoaded", () => {
  initIntroSplash();

  document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const lang = btn.getAttribute("data-lang-btn");
      if (lang === "es" || lang === "en") applyLanguage(lang);
    });
  });

  const waveBtn = document.getElementById("wave-toggle");
  if (waveBtn) {
    waveBtn.addEventListener("click", () => {
      motionPlaying = !motionPlaying;
      updateWaveButtonLabel();
    });
  }

  const heroThemeBtn = document.getElementById("hero-theme-toggle");
  if (heroThemeBtn) {
    heroThemeBtn.addEventListener("click", () => {
      heroLightPreview = !heroLightPreview;
      updateHeroPreview();
    });
  }

  applyLanguage(currentLang);
  highlightRecommendedOS();
  initCapabilitiesAccordion();
  initDialogs();
  initLyricTicker();
  initNaomiFab();
  initScrollEffects();
  hydrateLatestRelease();
});
