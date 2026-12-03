<script module lang="ts">
  type HlsCtor = typeof import("hls.js").default;
  let cachedHlsCtor: HlsCtor | null = null;
  let hlsCtorPromise: Promise<HlsCtor> | null = null;

  function loadHlsCtor(): Promise<HlsCtor> {
    if (cachedHlsCtor) return Promise.resolve(cachedHlsCtor);
    if (!hlsCtorPromise) {
      hlsCtorPromise = import("hls.js/light").then((mod) => {
        cachedHlsCtor = mod.default;
        return mod.default;
      });
    }
    return hlsCtorPromise;
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { device } from "../lib/stores/device.svelte";
  import CoverImage from "./CoverImage.svelte";

  interface Props {
    src?: string | null;
    fallbackSrc?: string | null;
    videoUrl?: string | null;
    alt?: string;
    playing?: boolean;
    eager?: boolean;
    showStaticFallback?: boolean;
    maxRenderPx?: number;
    onReadyChange?: (ready: boolean) => void;
    class?: string;
  }

  let {
    src = null,
    fallbackSrc = null,
    videoUrl = null,
    alt = "",
    playing = true,
    eager = true,
    showStaticFallback = true,
    maxRenderPx,
    onReadyChange,
    class: className = "",
  }: Props = $props();

  let videoEl = $state<HTMLVideoElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let ready = $state(false);
  let failed = $state(false);
  let docHidden = $state(typeof document !== "undefined" ? document.hidden : false);
  let reducedMotion = $state(
    typeof window !== "undefined" &&
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  // On Linux WebKitGTK, direct HTML5 <video> DMABUF overlays can flicker on several GPUs,
  // and multiple WebGL contexts can flip Y / blank out when overlays open. Blitting onto
  // a plain 2D <canvas> preserves the last frame automatically with zero orientation bugs.
  const useCanvasRenderer =
    typeof navigator !== "undefined" &&
    !device.isAndroid &&
    /Linux/i.test(navigator.userAgent);

  let ctx2d: CanvasRenderingContext2D | null = null;
  let ctxCanvas: HTMLCanvasElement | null = null;
  let lastDrawnVideoTime = -1;
  let canvasCssSize = 280;
  let fullDurationReady = false;
  let minReadyPx = 0;
  let allowLowResFallback = false;

  let shouldAnimate = $derived(Boolean(videoUrl && !reducedMotion && !failed));
  let shouldPlay = $derived(shouldAnimate && playing && !docHidden);

  // Cache canvas CSS dimensions via ResizeObserver so drawVideoFrame never triggers layout reads
  $effect(() => {
    const canvas = canvasEl;
    if (!useCanvasRenderer || !canvas) return;
    const syncSize = () => {
      const next = Math.max(canvas.clientWidth || 0, canvas.clientHeight || 0);
      if (next > 0) canvasCssSize = next;
    };
    syncSize();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const box = entry.contentRect;
        const next = Math.max(box.width, box.height);
        if (next > 0) canvasCssSize = next;
      }
      drawVideoFrame(true);
    });
    ro.observe(canvas);
    return () => ro.disconnect();
  });

  function drawVideoFrame(force = false) {
    if (!useCanvasRenderer) return;
    const video = videoEl;
    const canvas = canvasEl;
    if (!video || !canvas || video.readyState < 2) return;
    const vw = video.videoWidth;
    const vh = video.videoHeight;
    if (vw <= 0 || vh <= 0) return;

    if (!force && video.currentTime === lastDrawnVideoTime) return;
    lastDrawnVideoTime = video.currentTime;

    if (!ctx2d || ctxCanvas !== canvas) {
      ctx2d = canvas.getContext("2d", { alpha: false });
      ctxCanvas = canvas;
    }
    if (!ctx2d) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const desired = Math.max(240, Math.round(canvasCssSize * dpr));
    const cappedDesired = maxRenderPx ? Math.min(desired, maxRenderPx) : desired;
    const maxDim = Math.min(Math.max(vw, vh), cappedDesired);
    const scale = Math.min(1, maxDim / Math.max(vw, vh));
    const targetW = Math.max(2, Math.round(vw * scale));
    const targetH = Math.max(2, Math.round(vh * scale));

    if (canvas.width !== targetW || canvas.height !== targetH) {
      canvas.width = targetW;
      canvas.height = targetH;
    }

    try {
      ctx2d.drawImage(video, 0, 0, targetW, targetH);
    } catch {
      // Ignore transient frame decode errors
    }
  }

  onMount(() => {
    const onVisibility = () => {
      docHidden = document.hidden;
    };
    document.addEventListener("visibilitychange", onVisibility);

    let mq: MediaQueryList | null = null;
    const onMotionChange = (e: MediaQueryListEvent) => {
      reducedMotion = e.matches;
    };
    if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
      mq = window.matchMedia("(prefers-reduced-motion: reduce)");
      reducedMotion = mq.matches;
      mq.addEventListener?.("change", onMotionChange);
    }

    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      mq?.removeEventListener?.("change", onMotionChange);
      ctx2d = null;
      ctxCanvas = null;
    };
  });

  // Reset state whenever videoUrl changes
  $effect(() => {
    void videoUrl;
    ready = false;
    failed = false;
    lastDrawnVideoTime = -1;
  });

  $effect(() => {
    const active = ready && shouldAnimate;
    onReadyChange?.(active);
    return () => {
      onReadyChange?.(false);
    };
  });

  // Attach HLS.js (or native HLS fallback) to the <video> element
  $effect(() => {
    const url = videoUrl;
    const el = videoEl;
    if (!shouldAnimate || !url || !el) return;

    let cancelled = false;
    let hls: import("hls.js").default | null = null;
    let mediaRetries = 0;
    let networkRetries = 0;
    let retryTimer: number | null = null;
    let lowResFallbackTimer: number | null = null;
    let triedNativeFallback = false;
    fullDurationReady = false;
    minReadyPx = 0;
    allowLowResFallback = false;

    const isHlsPlaylist = /\.m3u8(?:$|\?)/i.test(url);
    if (!isHlsPlaylist) {
      fullDurationReady = true;
      minReadyPx = 0;
      el.src = url;
      el.load();
      if (shouldPlay) {
        void el.play().catch(() => {});
      }
      return () => {
        try {
          el.pause();
          el.removeAttribute("src");
          el.load();
        } catch {
          // ignore teardown errors
        }
      };
    }

    const startNative = () => {
      if (cancelled || triedNativeFallback) {
        failed = true;
        return;
      }
      triedNativeFallback = true;
      if (hls) {
        hls.destroy();
        hls = null;
      }
      if (el.canPlayType("application/vnd.apple.mpegurl")) {
        fullDurationReady = true;
        minReadyPx = 0;
        el.src = url;
        el.load();
        if (shouldPlay) {
          void el.play().catch(() => {});
        }
      } else {
        failed = true;
      }
    };

    void (async () => {
      try {
        const Hls = await loadHlsCtor();
        if (cancelled) return;

        if (Hls.isSupported()) {
          const isLowResBackdrop = Boolean(maxRenderPx && maxRenderPx <= 480);
          hls = new Hls({
            enableWorker: true,
            // Wait until MANIFEST_PARSED picks the exact target level before fetching
            // fragment 0; otherwise a low-res fragment 0 gets cached in the back-buffer
            // and replays blurry on every loop restart.
            autoStartLoad: false,
            capLevelToPlayerSize: false,
            startLevel: isLowResBackdrop ? 0 : -1,
            abrEwmaDefaultEstimate: isLowResBackdrop ? 1_000_000 : 8_000_000,
            lowLatencyMode: false,
            maxBufferLength: 30,
            backBufferLength: Infinity,
          });

          hls.on(Hls.Events.MEDIA_ATTACHED, () => {
            if (!cancelled && hls) {
              hls.loadSource(url);
            }
          });

          hls.on(Hls.Events.MANIFEST_PARSED, () => {
            if (cancelled || !hls) return;
            const levels = hls.levels;
            if (levels.length > 0) {
              // Pick and lock the crispest level up to the target ceiling so fragment 0
              // is fetched at full target quality and never drops on loop restart.
              const maxAllowedDim = isLowResBackdrop ? 720 : 1440;
              let bestIdx = -1;
              let bestDim = 0;
              let bestBitrate = -1;
              let smallestOverIdx = -1;
              let smallestOverDim = Infinity;
              let highestBitrateIdx = 0;
              let highestBitrate = -1;

              for (let i = 0; i < levels.length; i++) {
                const lvl = levels[i];
                const dim = Math.max(lvl.width || 0, lvl.height || 0);
                const br = lvl.bitrate || 0;
                if (br > highestBitrate) {
                  highestBitrate = br;
                  highestBitrateIdx = i;
                }
                if (dim <= 0) continue;
                if (dim <= maxAllowedDim) {
                  if (dim > bestDim || (dim === bestDim && br > bestBitrate)) {
                    bestDim = dim;
                    bestBitrate = br;
                    bestIdx = i;
                  }
                } else if (dim < smallestOverDim) {
                  smallestOverDim = dim;
                  smallestOverIdx = i;
                }
              }

              const targetIdx =
                bestIdx >= 0
                  ? bestIdx
                  : smallestOverIdx >= 0
                    ? smallestOverIdx
                    : highestBitrateIdx;
              const targetDim =
                bestIdx >= 0
                  ? bestDim
                  : smallestOverIdx >= 0
                    ? smallestOverDim
                    : 0;

              hls.startLevel = targetIdx;
              hls.currentLevel = targetIdx;
              hls.loadLevel = targetIdx;
              hls.autoLevelCapping = targetIdx;

              if (!isLowResBackdrop && targetDim > 0) {
                minReadyPx = Math.min(720, targetDim);
                lowResFallbackTimer = window.setTimeout(() => {
                  lowResFallbackTimer = null;
                  if (cancelled) return;
                  allowLowResFallback = true;
                  handleVideoReady();
                }, 3000);
              }
            }
            hls.startLoad(0);
            if (shouldPlay) {
              void el.play().catch(() => {});
            }
          });

          hls.on(Hls.Events.BUFFER_EOS, () => {
            if (!cancelled) {
              fullDurationReady = true;
            }
          });

          hls.on(Hls.Events.ERROR, (_event, data) => {
            if (cancelled || !data.fatal) return;
            if (data.type === Hls.ErrorTypes.NETWORK_ERROR && networkRetries < 2 && hls) {
              networkRetries += 1;
              if (retryTimer !== null) window.clearTimeout(retryTimer);
              retryTimer = window.setTimeout(() => {
                retryTimer = null;
                if (!cancelled && hls) hls.startLoad();
              }, 250 * networkRetries);
              return;
            }
            if (data.type === Hls.ErrorTypes.MEDIA_ERROR && mediaRetries < 2 && hls) {
              mediaRetries += 1;
              hls.recoverMediaError();
              return;
            }
            startNative();
          });

          hls.attachMedia(el);
        } else {
          startNative();
        }
      } catch {
        if (!cancelled) startNative();
      }
    })();

    return () => {
      cancelled = true;
      if (retryTimer !== null) {
        window.clearTimeout(retryTimer);
        retryTimer = null;
      }
      if (lowResFallbackTimer !== null) {
        window.clearTimeout(lowResFallbackTimer);
        lowResFallbackTimer = null;
      }
      if (hls) {
        hls.destroy();
        hls = null;
      }
      try {
        el.pause();
        el.removeAttribute("src");
        el.load();
      } catch {
        // ignore teardown errors
      }
    };
  });

  // Sync play/pause with player state and document visibility
  $effect(() => {
    const el = videoEl;
    if (!el || !shouldAnimate) return;
    if (shouldPlay) {
      if (el.paused) {
        void el.play().catch(() => {});
      }
    } else if (!el.paused) {
      el.pause();
    }
  });

  let lastLoopSeekAt = 0;

  function restartFromStart(el: HTMLVideoElement) {
    const now = performance.now();
    if (now - lastLoopSeekAt < 250) return;
    lastLoopSeekAt = now;
    try {
      el.currentTime = 0;
    } catch {
      // ignore seek errors before metadata
    }
    if (shouldPlay && el.paused) {
      void el.play().catch(() => {});
    }
  }

  function loopVideoIfNearEnd() {
    const el = videoEl;
    if (!el || !shouldPlay) return;
    if (el.ended) {
      restartFromStart(el);
      return;
    }
    // Only wrap before EOS once HLS.js has appended every segment (BUFFER_EOS);
    // otherwise el.duration may reflect only the first buffered segment and loop halfway.
    if (!fullDurationReady) return;
    const dur = el.duration;
    if (Number.isFinite(dur) && dur > 0.5 && el.currentTime >= dur - 0.08) {
      restartFromStart(el);
    }
  }

  // Drive WebGL canvas blitting on Linux WebKitGTK while video is actively playing.
  // Prefer requestVideoFrameCallback when available so we only wake up on real decoded frames (24-30fps).
  $effect(() => {
    const el = videoEl;
    if (!useCanvasRenderer || !shouldPlay || !ready || !el) return;
    drawVideoFrame(true);

    type VideoWithRvfc = HTMLVideoElement & {
      requestVideoFrameCallback?: (cb: () => void) => number;
      cancelVideoFrameCallback?: (id: number) => void;
    };
    const v = el as VideoWithRvfc;
    if (typeof v.requestVideoFrameCallback === "function") {
      let rvfcId = 0;
      let stopped = false;
      const onFrame = () => {
        if (stopped) return;
        loopVideoIfNearEnd();
        drawVideoFrame(false);
        rvfcId = v.requestVideoFrameCallback!(onFrame);
      };
      rvfcId = v.requestVideoFrameCallback(onFrame);
      return () => {
        stopped = true;
        v.cancelVideoFrameCallback?.(rvfcId);
      };
    }

    let rafId = 0;
    const tick = () => {
      loopVideoIfNearEnd();
      drawVideoFrame(false);
      rafId = window.requestAnimationFrame(tick);
    };
    rafId = window.requestAnimationFrame(tick);
    return () => {
      window.cancelAnimationFrame(rafId);
    };
  });

  function handleVideoReady() {
    const el = videoEl;
    if (!el) return;
    const videoDim = Math.max(el.videoWidth, el.videoHeight);
    if (el.readyState >= 2 && videoDim > 0 && (allowLowResFallback || videoDim >= minReadyPx)) {
      ready = true;
      drawVideoFrame(true);
    }
    if (shouldPlay && el.paused) {
      void el.play().catch(() => {});
    }
  }

  function handleVideoEnded() {
    const el = videoEl;
    if (!el || !shouldPlay) return;
    lastLoopSeekAt = 0;
    restartFromStart(el);
    window.setTimeout(() => {
      if (videoEl === el && shouldPlay && el.paused) {
        void el.play().catch(() => {});
      }
    }, 60);
  }
</script>

<div class="relative overflow-hidden {className}">
  {#if showStaticFallback}
    <CoverImage
      class="w-full h-full !rounded-none"
      {src}
      {fallbackSrc}
      {alt}
      {eager}
    />
  {/if}

  {#if shouldAnimate}
    <video
      bind:this={videoEl}
      muted
      playsinline
      preload="auto"
      poster="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7"
      crossorigin={useCanvasRenderer ? "anonymous" : undefined}
      aria-hidden="true"
      class={useCanvasRenderer
        ? "absolute top-0 left-0 w-8 h-8 opacity-[0.001] pointer-events-none"
        : `absolute inset-0 w-full h-full object-cover pointer-events-none transition-opacity duration-500 ${ready ? "opacity-100" : "opacity-0"}`}
      onloadedmetadata={handleVideoReady}
      onloadeddata={handleVideoReady}
      oncanplay={handleVideoReady}
      onplaying={handleVideoReady}
      onresize={handleVideoReady}
      ontimeupdate={loopVideoIfNearEnd}
      onended={handleVideoEnded}
      onerror={() => {
        if (videoEl?.getAttribute("src")) {
          failed = true;
        }
      }}
    ></video>

    {#if useCanvasRenderer}
      <canvas
        bind:this={canvasEl}
        aria-hidden="true"
        class="absolute inset-0 w-full h-full object-cover pointer-events-none transition-opacity duration-500 {ready
          ? 'opacity-100'
          : 'opacity-0'}"
      ></canvas>
    {/if}
  {/if}
</div>
