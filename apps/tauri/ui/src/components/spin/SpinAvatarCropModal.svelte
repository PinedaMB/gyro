<script lang="ts">
  import { RotateCcw, X, ZoomIn, ZoomOut } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import ModalSheet from "../ModalSheet.svelte";

  interface Props {
    open: boolean;
    file: File | null;
    onClose: () => void;
    onApply: (dataUrl: string) => void;
  }

  let { open, file, onClose, onApply }: Props = $props();

  const VIEWPORT = 240;
  const OUTPUT_SIZE = 128;
  const MIN_ZOOM = 0.75;
  const MAX_ZOOM = 3.5;

  let imgEl = $state<HTMLImageElement | null>(null);
  let objectUrl = $state<string | null>(null);
  let natW = $state(1);
  let natH = $state(1);
  let ready = $state(false);
  let saving = $state(false);

  let zoom = $state(1);
  let offsetX = $state(0);
  let offsetY = $state(0);

  let dragging = $state(false);
  let dragStartX = 0;
  let dragStartY = 0;
  let dragStartOffX = 0;
  let dragStartOffY = 0;

  let preview24El = $state<HTMLCanvasElement | null>(null);
  let preview32El = $state<HTMLCanvasElement | null>(null);
  let preview48El = $state<HTMLCanvasElement | null>(null);

  $effect(() => {
    if (!open || !file) {
      ready = false;
      return;
    }
    const url = URL.createObjectURL(file);
    objectUrl = url;
    ready = false;
    zoom = 1;
    offsetX = 0;
    offsetY = 0;
    return () => {
      URL.revokeObjectURL(url);
      if (objectUrl === url) objectUrl = null;
    };
  });

  let baseScale = $derived(VIEWPORT / Math.max(1, Math.min(natW, natH)));
  let scale = $derived(baseScale * zoom);
  let dispW = $derived(natW * scale);
  let dispH = $derived(natH * scale);
  let imgLeft = $derived(VIEWPORT / 2 + offsetX - dispW / 2);
  let imgTop = $derived(VIEWPORT / 2 + offsetY - dispH / 2);
  let zoomPct = $derived(Math.round(((zoom - MIN_ZOOM) / (MAX_ZOOM - MIN_ZOOM)) * 100));

  function clampOffsets(x: number, y: number, w: number, h: number): [number, number] {
    const maxX = Math.abs(w - VIEWPORT) / 2;
    const maxY = Math.abs(h - VIEWPORT) / 2;
    return [
      Math.max(-maxX, Math.min(maxX, x)),
      Math.max(-maxY, Math.min(maxY, y)),
    ];
  }

  function setZoom(nextZoom: number) {
    const clampedZoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, nextZoom));
    const nextScale = baseScale * clampedZoom;
    const ratio = nextScale / Math.max(0.0001, scale);
    const [cx, cy] = clampOffsets(
      offsetX * ratio,
      offsetY * ratio,
      natW * nextScale,
      natH * nextScale,
    );
    zoom = clampedZoom;
    offsetX = cx;
    offsetY = cy;
  }

  function resetCrop() {
    zoom = 1;
    offsetX = 0;
    offsetY = 0;
  }

  function handlePointerDown(e: PointerEvent) {
    if (!ready) return;
    e.preventDefault();
    dragging = true;
    dragStartX = e.clientX;
    dragStartY = e.clientY;
    dragStartOffX = offsetX;
    dragStartOffY = offsetY;
    try {
      (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    } catch {
      // ignore if capture unsupported
    }
  }

  function handlePointerMove(e: PointerEvent) {
    if (!dragging) return;
    e.preventDefault();
    const dx = e.clientX - dragStartX;
    const dy = e.clientY - dragStartY;
    const [cx, cy] = clampOffsets(dragStartOffX + dx, dragStartOffY + dy, dispW, dispH);
    offsetX = cx;
    offsetY = cy;
  }

  function handlePointerUp() {
    dragging = false;
  }

  function handleWheel(e: WheelEvent) {
    if (!ready) return;
    e.preventDefault();
    const delta = e.deltaY < 0 ? 0.12 : -0.12;
    setZoom(zoom + delta);
  }

  function halveCanvas(src: HTMLCanvasElement): HTMLCanvasElement {
    const w = Math.max(1, Math.round(src.width * 0.5));
    const h = Math.max(1, Math.round(src.height * 0.5));
    const next = document.createElement("canvas");
    next.width = w;
    next.height = h;
    const ctx = next.getContext("2d");
    if (ctx) {
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(src, 0, 0, src.width, src.height, 0, 0, w, h);
    }
    return next;
  }

  function buildMipmappedCanvas(targetSize: number): HTMLCanvasElement {
    if (!imgEl || !ready) throw new Error("image not ready");
    // Choose a power-of-2 multiple of targetSize close to the source resolution inside the crop.
    const approxSourceSpan = Math.max(natW, natH) * (VIEWPORT / Math.max(1, Math.min(dispW, dispH)));
    let curSize = targetSize;
    while (curSize < 1024 && curSize < approxSourceSpan * 0.85) {
      curSize *= 2;
    }

    let cur = document.createElement("canvas");
    cur.width = curSize;
    cur.height = curSize;
    const ctx = cur.getContext("2d");
    if (!ctx) throw new Error("canvas unavailable");

    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, curSize, curSize);
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    const k = curSize / VIEWPORT;
    ctx.drawImage(imgEl, 0, 0, natW, natH, imgLeft * k, imgTop * k, dispW * k, dispH * k);

    while (cur.width > targetSize) {
      cur = halveCanvas(cur);
    }
    return cur;
  }

  function paintPreviewCanvas(targetEl: HTMLCanvasElement | null, srcCanvas: HTMLCanvasElement, cssPx: number) {
    if (!targetEl) return;
    const dpr = typeof window !== "undefined" ? Math.min(2, window.devicePixelRatio || 1) : 1;
    const px = Math.round(cssPx * dpr);
    if (targetEl.width !== px || targetEl.height !== px) {
      targetEl.width = px;
      targetEl.height = px;
    }
    let mip = srcCanvas;
    while (mip.width * 0.5 >= px) {
      mip = halveCanvas(mip);
    }
    const ctx = targetEl.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, px, px);
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(mip, 0, 0, mip.width, mip.height, 0, 0, px, px);
  }

  $effect(() => {
    if (!ready || !imgEl) return;
    void zoom;
    void offsetX;
    void offsetY;
    void preview24El;
    void preview32El;
    void preview48El;
    const frame = window.requestAnimationFrame(() => {
      try {
        const base = buildMipmappedCanvas(OUTPUT_SIZE);
        paintPreviewCanvas(preview48El, base, 48);
        paintPreviewCanvas(preview32El, base, 32);
        paintPreviewCanvas(preview24El, base, 24);
      } catch {
        // ignore transient frame error
      }
    });
    return () => window.cancelAnimationFrame(frame);
  });

  function renderCrispAvatar(): string {
    const out = buildMipmappedCanvas(OUTPUT_SIZE);
    const candidates: Array<[string, number]> = [
      ["image/webp", 0.92],
      ["image/webp", 0.82],
      ["image/webp", 0.72],
      ["image/jpeg", 0.9],
      ["image/jpeg", 0.78],
      ["image/jpeg", 0.66],
    ];
    for (const [mime, quality] of candidates) {
      const dataUrl = out.toDataURL(mime, quality);
      if (
        (dataUrl.startsWith("data:image/webp;base64,") ||
          dataUrl.startsWith("data:image/jpeg;base64,")) &&
        dataUrl.length <= 58000
      ) {
        return dataUrl;
      }
    }
    throw new Error("avatar too large");
  }

  function handleApply() {
    if (!ready || saving) return;
    saving = true;
    try {
      const dataUrl = renderCrispAvatar();
      onApply(dataUrl);
      onClose();
    } catch {
      player.showToast(t("settings.spin_avatar_error"));
    } finally {
      saving = false;
    }
  }
</script>

<ModalSheet {open} label={t("settings.spin_crop_title")} maxWidth={420} {onClose}>
  <div class="flex flex-col">
    <header class="flex items-center justify-between gap-3 px-4 pt-2 pb-3 sm:px-5 sm:py-4 border-b border-[var(--border)]">
      <div>
        <h2 class="text-[16px] font-extrabold tracking-tight leading-tight">
          {t("settings.spin_crop_title")}
        </h2>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {t("settings.spin_crop_hint")}
        </p>
      </div>
      <button
        type="button"
        class="icon-btn shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
        title={t("common.close")}
        aria-label={t("common.close")}
        onclick={onClose}
      >
        <X size={17} />
      </button>
    </header>

    <div class="p-4 sm:p-5 space-y-4">
      <!-- Interactive circular crop stage -->
      <div class="flex flex-col items-center gap-3">
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="relative overflow-hidden rounded-2xl bg-[#ffffff] border border-[var(--border-strong)] select-none touch-none {dragging
            ? 'cursor-grabbing'
            : 'cursor-grab'}"
          style="width: {VIEWPORT}px; height: {VIEWPORT}px; touch-action: none;"
          onpointerdown={handlePointerDown}
          onpointermove={handlePointerMove}
          onpointerup={handlePointerUp}
          onpointercancel={handlePointerUp}
          onwheel={handleWheel}
        >
          {#if objectUrl}
            <img
              bind:this={imgEl}
              src={objectUrl}
              alt=""
              draggable="false"
              class="absolute max-w-none pointer-events-none select-none {ready ? 'opacity-100' : 'opacity-0'}"
              style="left: {imgLeft}px; top: {imgTop}px; width: {dispW}px; height: {dispH}px;"
              onload={() => {
                if (!imgEl) return;
                natW = imgEl.naturalWidth || 1;
                natH = imgEl.naturalHeight || 1;
                ready = true;
                resetCrop();
              }}
              onerror={() => {
                player.showToast(t("settings.spin_avatar_error"));
                onClose();
              }}
            />
          {/if}

          <!-- Circular mask overlay -->
          <div
            class="pointer-events-none absolute inset-0 rounded-full ring-2 ring-white/85 shadow-[0_0_0_999px_rgba(12,12,18,0.58)]"
            aria-hidden="true"
          ></div>
        </div>

        <!-- Zoom controls -->
        <div class="w-full max-w-[264px] flex items-center gap-2.5">
          <button
            type="button"
            class="icon-btn !w-7 !h-7 text-[var(--text-muted)]"
            title={t("settings.spin_crop_zoom")}
            aria-label={t("settings.spin_crop_zoom")}
            onclick={() => setZoom(zoom - 0.2)}
          >
            <ZoomOut size={15} />
          </button>
          <input
            type="range"
            min={MIN_ZOOM}
            max={MAX_ZOOM}
            step="0.02"
            value={zoom}
            aria-label={t("settings.spin_crop_zoom")}
            class="flex-1 !h-1.5"
            style="background: linear-gradient(to right, var(--accent-bright) {zoomPct}%, var(--control-track) {zoomPct}%);"
            oninput={(e) => setZoom(Number((e.currentTarget as HTMLInputElement).value))}
          />
          <button
            type="button"
            class="icon-btn !w-7 !h-7 text-[var(--text-muted)]"
            title={t("settings.spin_crop_zoom")}
            aria-label={t("settings.spin_crop_zoom")}
            onclick={() => setZoom(zoom + 0.2)}
          >
            <ZoomIn size={15} />
          </button>
          <button
            type="button"
            class="icon-btn !w-7 !h-7 text-[var(--text-muted)]"
            title={t("settings.spin_crop_reset")}
            aria-label={t("settings.spin_crop_reset")}
            onclick={resetCrop}
          >
            <RotateCcw size={13} />
          </button>
        </div>
      </div>

      <!-- Small sizes live mipmapped preview -->
      {#if ready}
        <div class="rounded-xl bg-[var(--surface)] border border-[var(--border)] px-3.5 py-2.5 flex items-center justify-between gap-3">
          <span class="text-[11.5px] font-semibold text-[var(--text-muted)]">
            {t("settings.spin_crop_preview")}
          </span>
          <div class="flex items-center gap-2.5">
            <canvas
              bind:this={preview24El}
              class="w-6 h-6 rounded-full ring-1 ring-black/10 bg-white shrink-0"
              aria-hidden="true"
            ></canvas>
            <canvas
              bind:this={preview32El}
              class="w-8 h-8 rounded-full ring-1 ring-black/10 bg-white shrink-0"
              aria-hidden="true"
            ></canvas>
            <canvas
              bind:this={preview48El}
              class="w-12 h-12 rounded-full ring-1 ring-black/10 bg-white shrink-0"
              aria-hidden="true"
            ></canvas>
          </div>
        </div>
      {/if}

      <div class="flex items-center justify-end gap-2 pt-1">
        <button type="button" class="pill-btn" onclick={onClose}>
          {t("settings.spin_crop_cancel")}
        </button>
        <button
          type="button"
          class="pill-btn primary"
          disabled={!ready || saving}
          onclick={handleApply}
        >
          {t("settings.spin_crop_apply")}
        </button>
      </div>
    </div>
  </div>
</ModalSheet>
