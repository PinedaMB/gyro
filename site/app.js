const REPO = "PinedaMB/gyrotube";
const FALLBACK_VERSION = "v1.2.2";
const RELEASES_URL = `https://github.com/${REPO}/releases/latest`;

const TRANSLATIONS = {
  es: {
    metaTitle: "Gyro — Cliente rápido y nativo de YouTube Music",
    metaDesc:
      "Escucha música de YouTube Music sin anuncios, con motor de audio en Rust, karaoke palabra por palabra, portadas animadas y Modo SPIN.",
    navFeatures: "Funciones",
    navDesktop: "Escritorio",
    navMobile: "Móvil",
    navDownload: "Descargar",
    eyebrowPrefix: "Última versión",
    eyebrowSuffix: "Rust · Tauri v2 · Open Source",
    heroTitleStart: "Tu música,",
    heroTitleAccent: "nativa y sin límites.",
    heroSub:
      "Cliente moderno de YouTube Music construido con Rust y Tauri v2. Sin anuncios, sin cuentas, con karaoke palabra por palabra, portadas animadas y Modo SPIN colaborativo.",
    ctaPrimaryGeneric: "Descargar Gyro",
    ctaPrimaryLinux: "Descargar para Linux",
    ctaPrimaryWindows: "Descargar para Windows",
    ctaPrimaryAndroid: "Descargar para Android",
    ctaGithub: "Ver en GitHub",
    specAudio: "Opus 48 kHz en Rust",
    specPrivacy: "0 anuncios · Sin cuentas",
    chipAudioTitle: "Motor nativo Rust",
    chipAudioSub: "EQ 5 bandas · Crossfade",
    chipSpinTitle: "Modo SPIN",
    chipSpinSub: "Jukebox Wi-Fi + QR",
    desktopKicker: "Interfaz de escritorio",
    desktopTitle: "Diseñada para disfrutarse en pantalla grande",
    desktopSub:
      "Navegación instantánea, modo claro y oscuro, letras sincronizadas a pantalla completa y jukebox Wi-Fi integrado.",
    tabHome: "Inicio",
    tabParty: "Modo Fiesta",
    tabSpin: "Modo SPIN",
    tabSearch: "Búsqueda",
    tabPlaylist: "Playlists",
    tabSettings: "Ajustes",
    capHome: "Inicio inteligente con mixes personalizados, historial y reproductor flotante.",
    capParty: "Modo Fiesta con karaoke palabra por palabra, portada grande y siguiente canción.",
    capSpin: "Modo SPIN: comparte un código QR en tu Wi-Fi y deja que tus amigos agreguen canciones.",
    capSearch: "Búsqueda instantánea de canciones, álbumes, artistas y playlists.",
    capPlaylist: "Tus playlists locales, favoritos e importador de Spotify en un solo lugar.",
    capSettings: "Personaliza paletas, motor de audio, ecualizador, SponsorBlock e integraciones.",
    featuresKicker: "Por qué Gyro",
    featuresTitle: "Todo lo que le falta a un reproductor web",
    featuresSub:
      "Rendimiento nativo en Rust combinado con una interfaz pulida que responde al instante.",
    featAudioTitle: "Motor de audio puro en Rust",
    featAudioDesc:
      "Decodificación nativa Opus 48 kHz, buffer sin bloqueos, normalización ReplayGain, crossfade entre pistas y ecualizador de 5 bandas.",
    featKaraokeTitle: "Karaoke palabra por palabra",
    featKaraokeDesc:
      "Letras sincronizadas en tiempo real con traducción automática, romanización offline, selector de fuentes y tarjetas compartibles.",
    featSpinTitle: "Modo SPIN (Jukebox Wi-Fi)",
    featSpinDesc:
      "Convierte tu equipo en una rockola local. Tus invitados escanean el QR desde el navegador sin instalar nada y arman la cola contigo.",
    featArtTitle: "Portadas animadas",
    featArtDesc:
      "Portadas cuadradas y verticales en HD con bucle fluido y desvanecimiento adaptativo en el reproductor y Modo Fiesta.",
    featPrivacyTitle: "100% local y privado",
    featPrivacyDesc:
      "Sin iniciar sesión, sin anuncios, sin telemetría ni rastreo. Tu biblioteca, favoritos y playlists se quedan en tu dispositivo con respaldo JSON.",
    featIntegrationsTitle: "Integraciones opcionales",
    featIntegrationsDesc:
      "Conecta Discord Rich Presence, scrobbling con Last.fm y ListenBrainz, SponsorBlock automático e importación de playlists de Spotify.",
    mobileKicker: "Android",
    mobileTitle: "Llévalo en tu bolsillo",
    mobileSub:
      "Reproducción en segundo plano, gestos táctiles, portadas de artista completas y Modo Fiesta pensado para una sola mano.",
    step1Tag: "Reproductor",
    step2Tag: "Artistas",
    step3Tag: "Karaoke",
    phone1Title: "Reproductor con portada animada",
    phone1Detail:
      "Controles táctiles fluidos, cola rápida deslizable y carátula vertical en HD con desvanecimiento adaptativo y reproducción en segundo plano.",
    phone2Title: "Vista de artista inmersiva",
    phone2Detail:
      "Portada completa sin recorte excesivo, canciones populares, mixes instantáneos y discografía organizada en modo claro y oscuro.",
    phone3Title: "Modo Fiesta móvil",
    phone3Detail:
      "Letras sincronizadas palabra por palabra a pantalla completa, fondo animado opcional y una barra superior minimalista pensada para una mano.",
    placeholderHint: "Próximamente · coloca",
    paletteKicker: "Personalización",
    paletteTitle: "Prueba las paletas en vivo",
    paletteSub:
      "Gyro incluye 7 paletas cuidadas para modo oscuro y modo claro. Haz clic para ver cómo cambia esta misma página.",
    paletteJade: "Jade",
    paletteAmoled: "AMOLED",
    paletteCatppuccin: "Catppuccin",
    paletteNord: "Nord",
    paletteNaomi: "Naomi Bloom",
    paletteLight: "Modo claro",
    downloadKicker: "Descarga gratuita",
    downloadTitle: "Empieza a escuchar en segundos",
    downloadSub:
      "Instaladores oficiales compilados automáticamente en GitHub Releases para cada plataforma.",
    recommended: "Recomendado",
    linuxDesc: "Compatible con Fedora, Ubuntu, Arch, SteamOS y la mayoría de distros.",
    windowsDesc: "Instalador rápido para Windows 10 y Windows 11 (x64).",
    androidDesc: "APK nativo para Android 8.0+ (ARM64) con servicio en segundo plano.",
    allReleases: "Ver todas las versiones y checksums en GitHub",
    footerNote: "Código abierto bajo licencia MIT · No afiliado con YouTube ni Google.",
    footerRepo: "Repositorio",
    footerReleases: "Releases",
    footerIssues: "Reportar problema",
  },
  en: {
    metaTitle: "Gyro — Fast, native YouTube Music client",
    metaDesc:
      "Ad-free YouTube Music client built with Rust and Tauri v2, featuring word-by-word karaoke lyrics, animated covers, and collaborative SPIN Mode.",
    navFeatures: "Features",
    navDesktop: "Desktop",
    navMobile: "Mobile",
    navDownload: "Download",
    eyebrowPrefix: "Latest release",
    eyebrowSuffix: "Rust · Tauri v2 · Open Source",
    heroTitleStart: "Your music,",
    heroTitleAccent: "native and limitless.",
    heroSub:
      "A modern YouTube Music client built with Rust and Tauri v2. No ads, no accounts — just pure-Rust audio, word-by-word karaoke, animated covers, and collaborative SPIN Mode.",
    ctaPrimaryGeneric: "Download Gyro",
    ctaPrimaryLinux: "Download for Linux",
    ctaPrimaryWindows: "Download for Windows",
    ctaPrimaryAndroid: "Download for Android",
    ctaGithub: "View on GitHub",
    specAudio: "48 kHz Opus in Rust",
    specPrivacy: "0 ads · No accounts",
    chipAudioTitle: "Pure-Rust Engine",
    chipAudioSub: "5-Band EQ · Crossfade",
    chipSpinTitle: "SPIN Mode",
    chipSpinSub: "Wi-Fi Jukebox + QR",
    desktopKicker: "Desktop Experience",
    desktopTitle: "Crafted for the big screen",
    desktopSub:
      "Instant navigation, light and dark themes, cinema-grade synced lyrics, and a built-in Wi-Fi Jukebox.",
    tabHome: "Home",
    tabParty: "Party Mode",
    tabSpin: "SPIN Mode",
    tabSearch: "Search",
    tabPlaylist: "Playlists",
    tabSettings: "Settings",
    capHome: "Smart Home feed with custom mixes, listening history, and a sleek mini-player.",
    capParty: "Party Mode with word-by-word karaoke lyrics, big artwork, and Up Next queue.",
    capSpin: "SPIN Mode: share a QR code on your Wi-Fi so friends can queue tracks together.",
    capSearch: "Instant search across tracks, albums, artists, and playlists.",
    capPlaylist: "Local playlists, favorites, and Spotify playlist importer in one place.",
    capSettings: "Tune palettes, audio engine, 5-band EQ, SponsorBlock, and integrations.",
    featuresKicker: "Why Gyro",
    featuresTitle: "Everything a web player is missing",
    featuresSub: "Native Rust performance paired with a responsive, distraction-free interface.",
    featAudioTitle: "Pure-Rust Audio Engine",
    featAudioDesc:
      "Native 48 kHz Opus decoding, lock-free ring buffer, ReplayGain normalization, smooth crossfade, and a 5-band equalizer.",
    featKaraokeTitle: "Word-by-Word Karaoke",
    featKaraokeDesc:
      "Real-time synced lyrics with live translation, offline romanization, source switching, and shareable lyric cards.",
    featSpinTitle: "SPIN Mode (Wi-Fi Jukebox)",
    featSpinDesc:
      "Turn your device into a local jukebox. Guests scan a QR code in their browser — no app install needed — and build the queue with you.",
    featArtTitle: "Animated Artwork",
    featArtDesc:
      "Square and tall HD animated album covers with seamless looping and adaptive fade in the player and Party Mode.",
    featPrivacyTitle: "100% Local & Private",
    featPrivacyDesc:
      "No login, no ads, no tracking. Your library, favorites, and playlists stay on your device with one-click JSON backup.",
    featIntegrationsTitle: "Opt-In Integrations",
    featIntegrationsDesc:
      "Connect Discord Rich Presence, Last.fm & ListenBrainz scrobbling, automatic SponsorBlock, and Spotify playlist import.",
    mobileKicker: "Android",
    mobileTitle: "Take it anywhere",
    mobileSub:
      "Background playback, touch gestures, full-bleed artist banners, and one-handed mobile Party Mode.",
    step1Tag: "Player",
    step2Tag: "Artists",
    step3Tag: "Karaoke",
    phone1Title: "Animated Cover Player",
    phone1Detail:
      "Fluid touch controls, swipeable queue, and HD vertical animated artwork with adaptive fade and background playback.",
    phone2Title: "Immersive Artist View",
    phone2Detail:
      "Uncropped artist banner, top tracks, instant artist mixes, and full discography styled for both light and dark modes.",
    phone3Title: "Mobile Party Mode",
    phone3Detail:
      "Full-screen word-by-word synced lyrics, optional animated backdrop, and a clean single-row header built for one hand.",
    placeholderHint: "Coming soon · drop",
    paletteKicker: "Personalization",
    paletteTitle: "Try the palettes live",
    paletteSub:
      "Gyro ships with 7 curated palettes for dark and light modes. Click any swatch to preview it right here.",
    paletteJade: "Jade",
    paletteAmoled: "AMOLED",
    paletteCatppuccin: "Catppuccin",
    paletteNord: "Nord",
    paletteNaomi: "Naomi Bloom",
    paletteLight: "Light Mode",
    downloadKicker: "Free Download",
    downloadTitle: "Start listening in seconds",
    downloadSub: "Official installers automatically built on GitHub Releases for every platform.",
    recommended: "Recommended",
    linuxDesc: "Works on Fedora, Ubuntu, Arch, SteamOS, and most Linux distros.",
    windowsDesc: "Fast installer for Windows 10 and Windows 11 (x64).",
    androidDesc: "Native APK for Android 8.0+ (ARM64) with background playback service.",
    allReleases: "Browse all releases & checksums on GitHub",
    footerNote: "Open source under the MIT License · Not affiliated with YouTube or Google.",
    footerRepo: "Repository",
    footerReleases: "Releases",
    footerIssues: "Report an issue",
  },
};

const GALLERY_SHOTS = {
  home: {
    dark: "assets/screenshots/home-dark.png",
    light: "assets/screenshots/home-light.png",
    captionKey: "capHome",
  },
  party: {
    dark: "assets/screenshots/party-mode.png",
    light: "assets/screenshots/party-mode.png",
    captionKey: "capParty",
  },
  spin: {
    dark: "assets/screenshots/SPIN-mode.png",
    light: "assets/screenshots/SPIN-mode.png",
    captionKey: "capSpin",
  },
  search: {
    dark: "assets/screenshots/search-dark.png",
    light: "assets/screenshots/search-light.png",
    captionKey: "capSearch",
  },
  playlist: {
    dark: "assets/screenshots/playlist.png",
    light: "assets/screenshots/playlist.png",
    captionKey: "capPlaylist",
  },
  settings: {
    dark: "assets/screenshots/settings.png",
    light: "assets/screenshots/settings.png",
    captionKey: "capSettings",
  },
};

function detectLanguage() {
  const saved = localStorage.getItem("gyro.site.lang");
  if (saved === "es" || saved === "en") return saved;
  const nav = (navigator.language || "en").toLowerCase();
  return nav.startsWith("es") ? "es" : "en";
}

function detectOS() {
  const ua = navigator.userAgent.toLowerCase();
  if (ua.includes("android")) return "android";
  if (ua.includes("win")) return "windows";
  if (ua.includes("linux")) return "linux";
  return "other";
}

let currentLang = detectLanguage();
let currentTab = "home";
let currentPalette = "jade";
let currentTheme = "dark";
const visitorOS = detectOS();

function t(key) {
  return TRANSLATIONS[currentLang][key] ?? TRANSLATIONS.en[key] ?? key;
}

function applyLanguage(lang) {
  currentLang = lang;
  localStorage.setItem("gyro.site.lang", lang);
  document.documentElement.lang = lang;
  document.title = t("metaTitle");
  const desc = document.querySelector('meta[name="description"]');
  if (desc) desc.setAttribute("content", t("metaDesc"));

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  });

  document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
    btn.setAttribute("aria-pressed", String(btn.getAttribute("data-lang-btn") === lang));
  });

  const primaryLabel = document.getElementById("hero-cta-label");
  if (primaryLabel) {
    if (visitorOS === "linux") primaryLabel.textContent = t("ctaPrimaryLinux");
    else if (visitorOS === "windows") primaryLabel.textContent = t("ctaPrimaryWindows");
    else if (visitorOS === "android") primaryLabel.textContent = t("ctaPrimaryAndroid");
    else primaryLabel.textContent = t("ctaPrimaryGeneric");
  }

  updateGalleryImage();
}

function updateGalleryImage(animate = false) {
  const shot = GALLERY_SHOTS[currentTab] ?? GALLERY_SHOTS.home;
  const img = document.getElementById("gallery-img");
  const caption = document.getElementById("gallery-caption");
  const heroImg = document.getElementById("hero-img");

  const modeKey = currentTheme === "light" ? "light" : "dark";
  if (img) {
    img.src = shot[modeKey];
    img.alt = t(shot.captionKey);
    if (animate && window.gsap && !prefersReducedMotion()) {
      window.gsap.fromTo(
        img,
        { opacity: 0.35, scale: 0.985, y: 8 },
        { opacity: 1, scale: 1, y: 0, duration: 0.38, ease: "power2.out", overwrite: true },
      );
    }
  }
  if (caption) {
    caption.textContent = t(shot.captionKey);
  }
  if (heroImg) {
    heroImg.src =
      currentTheme === "light"
        ? "assets/screenshots/home-light.png"
        : "assets/screenshots/home-dark.png";
  }
}

function prefersReducedMotion() {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function applyPalette(palette) {
  if (palette === "light") {
    currentTheme = "light";
    currentPalette = "light";
    document.documentElement.setAttribute("data-theme", "light");
    document.documentElement.removeAttribute("data-palette");
  } else {
    currentTheme = "dark";
    currentPalette = palette;
    document.documentElement.removeAttribute("data-theme");
    if (palette === "jade") {
      document.documentElement.removeAttribute("data-palette");
    } else {
      document.documentElement.setAttribute("data-palette", palette);
    }
  }

  document.querySelectorAll("[data-palette-btn]").forEach((btn) => {
    btn.setAttribute("aria-pressed", String(btn.getAttribute("data-palette-btn") === currentPalette));
  });

  const themeBtn = document.getElementById("theme-toggle");
  if (themeBtn) {
    themeBtn.setAttribute("aria-pressed", String(currentTheme === "light"));
  }

  updateGalleryImage();
}

function initMobilePlaceholders() {
  document.querySelectorAll("img[data-mobile-src]").forEach((img) => {
    const src = img.getAttribute("data-mobile-src");
    if (!src) return;
    const probe = new Image();
    probe.onload = () => {
      img.src = src;
      img.classList.add("loaded");
    };
    probe.src = src;
  });
}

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
      assets.find((a) => typeof a.name === "string" && predicate(a.name.toLowerCase()))
        ?.browser_download_url;

    const urls = {
      appimage: findAsset((n) => n.endsWith(".appimage") && !n.endsWith(".sig")),
      deb: findAsset((n) => n.endsWith(".deb")),
      rpm: findAsset((n) => n.endsWith(".rpm")),
      exe: findAsset((n) => n.endsWith(".exe") && !n.endsWith(".sig")),
      msi: findAsset((n) => n.endsWith(".msi") && !n.endsWith(".sig")),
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
      else if (visitorOS === "windows" && (urls.exe || urls.msi))
        heroCta.setAttribute("href", urls.exe || urls.msi);
      else if (visitorOS === "android" && urls.apk) heroCta.setAttribute("href", urls.apk);
    }
  } catch {
    // Keep fallback links pointing to GitHub Releases
  }
}

function initScrollReveals() {
  const els = document.querySelectorAll(".reveal");
  if (!("IntersectionObserver" in window)) {
    els.forEach((el) => el.classList.add("visible"));
    return;
  }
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
  els.forEach((el) => io.observe(el));
}

let activeMobileStep = 0;

const PHONE_AURA_COLORS = [
  "radial-gradient(circle at 50% 45%, rgba(var(--accent-rgb), 0.30), transparent 66%)",
  "radial-gradient(circle at 50% 45%, rgba(56, 189, 248, 0.26), transparent 66%)",
  "radial-gradient(circle at 50% 45%, rgba(244, 114, 182, 0.26), transparent 66%)",
];

function setMobileIndicators(idx) {
  const steps = document.querySelectorAll("[data-mobile-step]");
  const dots = document.querySelectorAll("[data-phone-dot]");
  const clamped = Math.max(0, Math.min(steps.length - 1, idx));
  activeMobileStep = clamped;

  steps.forEach((step, i) => {
    const isCurrent = i === clamped;
    step.classList.toggle("active", isCurrent);
    step.setAttribute("aria-selected", String(isCurrent));
  });

  dots.forEach((dot, i) => {
    dot.classList.toggle("active", i === clamped);
  });

  const aura = document.getElementById("phone-aura");
  if (aura) {
    aura.style.background = PHONE_AURA_COLORS[clamped] ?? PHONE_AURA_COLORS[0];
  }
}

function setActiveMobileStep(idx, animate = true) {
  const slides = document.querySelectorAll("[data-phone-slide]");
  if (!slides.length) return;

  const clamped = Math.max(0, Math.min(slides.length - 1, idx));
  const changed = clamped !== activeMobileStep;
  setMobileIndicators(clamped);

  // On desktop when GSAP scroll-scrub owns the slides, scrolling drives the slide position.
  if (document.documentElement.classList.contains("gsap-mobile-scrub")) {
    return;
  }

  const gsap = window.gsap;
  slides.forEach((slide, i) => {
    const isCurrent = i === clamped;
    if (animate && changed && gsap && !prefersReducedMotion()) {
      if (isCurrent) {
        slide.classList.add("active");
        gsap.fromTo(
          slide,
          { autoAlpha: 0, y: 18, scale: 0.96 },
          { autoAlpha: 1, y: 0, scale: 1, duration: 0.42, ease: "power3.out", overwrite: true },
        );
      } else {
        gsap.to(slide, {
          autoAlpha: 0,
          y: -14,
          scale: 0.98,
          duration: 0.28,
          ease: "power2.inOut",
          overwrite: true,
          onComplete: () => slide.classList.remove("active"),
        });
      }
    } else {
      slide.classList.toggle("active", isCurrent);
      slide.style.opacity = isCurrent ? "1" : "0";
      slide.style.visibility = isCurrent ? "visible" : "hidden";
      slide.style.transform = "none";
    }
  });
}

function initMobileStoryInteractions() {
  document.querySelectorAll("[data-mobile-step]").forEach((step) => {
    const idx = Number(step.getAttribute("data-mobile-step"));
    const activate = () => {
      if (document.documentElement.classList.contains("gsap-mobile-scrub")) {
        step.scrollIntoView({ behavior: "smooth", block: "center" });
      } else {
        setActiveMobileStep(idx, true);
      }
    };
    step.addEventListener("click", activate);
    step.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        activate();
      }
    });
  });

  document.querySelectorAll("[data-phone-dot]").forEach((dot) => {
    const idx = Number(dot.getAttribute("data-phone-dot"));
    dot.addEventListener("click", () => {
      const targetStep = document.querySelector(`[data-mobile-step="${idx}"]`);
      if (targetStep && document.documentElement.classList.contains("gsap-mobile-scrub")) {
        targetStep.scrollIntoView({ behavior: "smooth", block: "center" });
      } else {
        setActiveMobileStep(idx, true);
      }
    });
  });

  setActiveMobileStep(0, false);
}

function initCardSpotlights() {
  if (!window.matchMedia("(pointer: fine)").matches) return;
  document.querySelectorAll(".bento-card").forEach((card) => {
    card.addEventListener("pointermove", (e) => {
      const rect = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - rect.left}px`);
      card.style.setProperty("--my", `${e.clientY - rect.top}px`);
    });
  });
}

function initGsapAnimations() {
  const gsap = window.gsap;
  const ScrollTrigger = window.ScrollTrigger;
  if (!gsap || !ScrollTrigger || prefersReducedMotion()) {
    initScrollReveals();
    return;
  }

  document.documentElement.classList.add("gsap-ready");
  gsap.registerPlugin(ScrollTrigger);

  // 0. Top page scroll progress bar
  gsap.to("#scroll-progress", {
    scaleX: 1,
    ease: "none",
    scrollTrigger: {
      trigger: document.documentElement,
      start: "top top",
      end: "bottom bottom",
      scrub: 0.2,
    },
  });

  // Active nav link highlight per section
  ["desktop", "features", "mobile", "download"].forEach((id) => {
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

  // 1. Hero entrance choreography
  const heroTl = gsap.timeline({ defaults: { ease: "power3.out" } });
  heroTl
    .from(".hero-anim", {
      y: 26,
      opacity: 0,
      duration: 0.72,
      stagger: 0.08,
      clearProps: "transform,opacity",
    })
    .from(
      ".hero-window",
      {
        y: 44,
        opacity: 0,
        scale: 0.94,
        rotateX: 9,
        duration: 0.95,
        ease: "power3.out",
      },
      "-=0.42",
    )
    .from(
      ".hero-float-chip",
      {
        y: 22,
        opacity: 0,
        scale: 0.92,
        duration: 0.65,
        stagger: 0.12,
        ease: "power3.out",
      },
      "-=0.5",
    );

  // Floating hero chips subtle parallax & live EQ
  gsap.to(".chip-left", {
    y: -36,
    ease: "none",
    scrollTrigger: {
      trigger: ".hero-stage",
      start: "top bottom",
      end: "bottom top",
      scrub: 0.7,
    },
  });

  gsap.to(".chip-right", {
    y: -52,
    ease: "none",
    scrollTrigger: {
      trigger: ".hero-stage",
      start: "top bottom",
      end: "bottom top",
      scrub: 0.9,
    },
  });

  gsap.utils.toArray(".chip-eq span").forEach((bar, i) => {
    gsap.to(bar, {
      scaleY: 0.95 - (i % 2) * 0.2,
      duration: 0.38 + i * 0.08,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut",
      delay: i * 0.1,
    });
  });

  // 2. Hero 3D perspective scroll-scrub & glow parallax
  gsap.fromTo(
    ".hero-window",
    { rotateX: 6, scale: 0.97 },
    {
      rotateX: 0,
      scale: 1,
      ease: "none",
      scrollTrigger: {
        trigger: ".hero-stage",
        start: "top 85%",
        end: "center 45%",
        scrub: 0.6,
      },
    },
  );

  gsap.to(".hero-glow", {
    y: -52,
    scale: 1.08,
    ease: "none",
    scrollTrigger: {
      trigger: ".hero-stage",
      start: "top bottom",
      end: "bottom top",
      scrub: 0.8,
    },
  });

  // 3. Section headings reveal
  gsap.utils.toArray(".section-head").forEach((head) => {
    gsap.from(head, {
      y: 28,
      opacity: 0,
      duration: 0.7,
      ease: "power3.out",
      clearProps: "transform,opacity",
      scrollTrigger: {
        trigger: head,
        start: "top 86%",
        once: true,
      },
    });
  });

  // 4. Desktop gallery frame reveal
  gsap.from("#desktop .window-frame", {
    y: 34,
    opacity: 0,
    scale: 0.97,
    duration: 0.8,
    ease: "power3.out",
    clearProps: "transform,opacity",
    scrollTrigger: {
      trigger: "#desktop .window-frame",
      start: "top 84%",
      once: true,
    },
  });

  // 5. Bento cards staggered cascade
  gsap.from(".bento-card", {
    y: 34,
    opacity: 0,
    scale: 0.97,
    duration: 0.68,
    stagger: 0.08,
    ease: "power3.out",
    clearProps: "transform,opacity",
    scrollTrigger: {
      trigger: ".bento-grid",
      start: "top 82%",
      once: true,
    },
  });

  // 6. Live 5-band EQ visualizer bars
  gsap.utils.toArray(".eq-bars span").forEach((bar, i) => {
    gsap.to(bar, {
      scaleY: 0.95 - (i % 2) * 0.15,
      duration: 0.42 + i * 0.09,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut",
      delay: i * 0.11,
    });
  });

  // 7. Mobile sticky phone scrollytelling: exact viewport-center focus + 1:1 scrubbed slides
  const mm = gsap.matchMedia();
  mm.add("(min-width: 768px)", () => {
    const slides = gsap.utils.toArray("[data-phone-slide]");
    const steps = gsap.utils.toArray("[data-mobile-step]");
    if (slides.length < 2 || steps.length < 2) return;

    document.documentElement.classList.add("gsap-mobile-scrub");

    // Stack slides cleanly: slide 0 visible, slides 1..N parked below viewport
    slides.forEach((slide, i) => {
      slide.classList.add("active");
      gsap.set(slide, {
        autoAlpha: 1,
        yPercent: i === 0 ? 0 : 100,
        scale: 1,
        zIndex: i + 1,
      });
    });

    // Each step focuses smoothly as it enters the center of the viewport
    steps.forEach((step, idx) => {
      const isLast = idx === steps.length - 1;
      const focusTl = gsap.timeline({
        scrollTrigger: {
          trigger: step,
          start: "top 86%",
          end: "bottom 14%",
          scrub: 0.25,
        },
      });

      focusTl
        .fromTo(
          step,
          { opacity: 0.16, scale: 0.96, x: 0 },
          { opacity: 1, scale: 1, x: 8, duration: 0.36, ease: "power2.out" },
        )
        .to(step, { opacity: 1, scale: 1, x: 8, duration: 0.28, ease: "none" });

      if (!isLast) {
        focusTl.to(step, { opacity: 0.16, scale: 0.96, x: 0, duration: 0.36, ease: "power2.in" });
      }

      ScrollTrigger.create({
        trigger: step,
        start: "top 55%",
        end: "bottom 45%",
        onEnter: () => setMobileIndicators(idx),
        onEnterBack: () => setMobileIndicators(idx),
      });
    });

    // Lock slide progress mathematically from first step center to last step center
    const scrubTl = gsap.timeline({
      defaults: { ease: "none" },
      scrollTrigger: {
        trigger: steps[0],
        start: "center center",
        endTrigger: steps[steps.length - 1],
        end: "center center",
        scrub: 0.3,
      },
    });

    for (let i = 0; i < slides.length - 1; i++) {
      scrubTl
        .to(
          slides[i],
          {
            scale: 0.92,
            opacity: 0.18,
            duration: 1,
          },
          i,
        )
        .fromTo(
          slides[i + 1],
          { yPercent: 100 },
          { yPercent: 0, duration: 1 },
          i,
        );
    }

    return () => {
      document.documentElement.classList.remove("gsap-mobile-scrub");
      slides.forEach((slide) => gsap.set(slide, { clearProps: "all" }));
      steps.forEach((step) => gsap.set(step, { clearProps: "all" }));
      setActiveMobileStep(activeMobileStep, false);
    };
  });

  gsap.from(".mobile-phone-sticky", {
    y: 36,
    opacity: 0,
    duration: 0.85,
    ease: "power3.out",
    clearProps: "transform,opacity",
    scrollTrigger: {
      trigger: ".mobile-story",
      start: "top 82%",
      once: true,
    },
  });

  // 8. Download cards stagger
  gsap.from(".download-card", {
    y: 30,
    opacity: 0,
    duration: 0.65,
    stagger: 0.1,
    ease: "power3.out",
    clearProps: "transform,opacity",
    scrollTrigger: {
      trigger: ".download-grid",
      start: "top 85%",
      once: true,
    },
  });

  // 9. Subtle magnetic hover on primary CTA (desktop fine pointers only)
  if (window.matchMedia("(pointer: fine)").matches) {
    document.querySelectorAll(".magnetic-btn").forEach((btn) => {
      const xTo = gsap.quickTo(btn, "x", { duration: 0.35, ease: "power3.out" });
      const yTo = gsap.quickTo(btn, "y", { duration: 0.35, ease: "power3.out" });
      btn.addEventListener("pointermove", (e) => {
        const rect = btn.getBoundingClientRect();
        const relX = (e.clientX - rect.left - rect.width / 2) * 0.22;
        const relY = (e.clientY - rect.top - rect.height / 2) * 0.28;
        xTo(relX);
        yTo(relY);
      });
      btn.addEventListener("pointerleave", () => {
        gsap.to(btn, { x: 0, y: 0, duration: 0.55, ease: "elastic.out(1, 0.45)" });
      });
    });
  }
}

function boot() {
  document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.getAttribute("data-lang-btn");
      if (next === "es" || next === "en") applyLanguage(next);
    });
  });

  document.querySelectorAll("[data-tab-btn]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.getAttribute("data-tab-btn");
      if (!next || !GALLERY_SHOTS[next]) return;
      currentTab = next;
      document.querySelectorAll("[data-tab-btn]").forEach((b) => {
        b.setAttribute("aria-selected", String(b === btn));
      });
      updateGalleryImage(true);
    });
  });

  document.querySelectorAll("[data-palette-btn]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const p = btn.getAttribute("data-palette-btn");
      if (!p) return;
      applyPalette(p);
      if (window.gsap && !prefersReducedMotion()) {
        window.gsap.fromTo(
          ".palette-card",
          { scale: 0.99 },
          { scale: 1, duration: 0.35, ease: "power2.out", overwrite: true },
        );
      }
    });
  });

  const themeToggle = document.getElementById("theme-toggle");
  if (themeToggle) {
    themeToggle.addEventListener("click", () => {
      applyPalette(currentTheme === "light" ? "jade" : "light");
    });
  }

  applyLanguage(currentLang);
  applyPalette("jade");
  highlightRecommendedOS();
  initMobilePlaceholders();
  initMobileStoryInteractions();
  initCardSpotlights();
  initGsapAnimations();
  void hydrateLatestRelease();
}

boot();
