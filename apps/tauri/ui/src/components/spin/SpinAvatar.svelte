<script module lang="ts">
  const smallMipCache = new Map<string, string>();

  function getCachedSmallMip(src: string): string | null {
    return smallMipCache.get(src) ?? null;
  }

  function buildSmallMip(src: string, img: HTMLImageElement): string {
    const existing = smallMipCache.get(src);
    if (existing) return existing;
    const natW = img.naturalWidth;
    const natH = img.naturalHeight;
    if (!natW || !natH || Math.max(natW, natH) <= 72) {
      return src;
    }
    try {
      const target = 64;
      let cur = document.createElement("canvas");
      cur.width = Math.min(128, natW);
      cur.height = Math.min(128, natH);
      const cctx = cur.getContext("2d");
      if (!cctx) return src;
      cctx.imageSmoothingEnabled = true;
      cctx.imageSmoothingQuality = "high";
      cctx.drawImage(img, 0, 0, natW, natH, 0, 0, cur.width, cur.height);

      while (cur.width > target) {
        const next = document.createElement("canvas");
        next.width = Math.max(target, Math.round(cur.width * 0.5));
        next.height = Math.max(target, Math.round(cur.height * 0.5));
        const nctx = next.getContext("2d");
        if (!nctx) break;
        nctx.imageSmoothingEnabled = true;
        nctx.imageSmoothingQuality = "high";
        nctx.drawImage(cur, 0, 0, cur.width, cur.height, 0, 0, next.width, next.height);
        cur = next;
      }

      const mip = cur.toDataURL("image/webp", 0.9);
      if (smallMipCache.size >= 40) {
        const firstKey = smallMipCache.keys().next().value;
        if (firstKey) smallMipCache.delete(firstKey);
      }
      smallMipCache.set(src, mip);
      return mip;
    } catch {
      return src;
    }
  }
</script>

<script lang="ts">
  interface Props {
    src?: string | null;
    name: string;
    size?: "xs" | "sm" | "md" | "lg";
    isHost?: boolean;
    ring?: boolean;
    class?: string;
  }

  let {
    src = null,
    name,
    size = "sm",
    isHost = false,
    ring = false,
    class: extraClass = "",
  }: Props = $props();

  let imgFailed = $state(false);
  let smallSrc = $state<string | null>(null);

  $effect(() => {
    imgFailed = false;
    smallSrc = src ? getCachedSmallMip(src) : null;
  });

  const SIZE_CLASSES: Record<"xs" | "sm" | "md" | "lg", string> = {
    xs: "w-6 h-6 text-[10px]",
    sm: "w-8 h-8 text-[11px]",
    md: "w-10 h-10 text-[13px]",
    lg: "w-14 h-14 text-[17px]",
  };

  const PALETTES = [
    "linear-gradient(135deg, #10b981, #059669)",
    "linear-gradient(135deg, #6366f1, #4f46e5)",
    "linear-gradient(135deg, #ec4899, #db2777)",
    "linear-gradient(135deg, #f59e0b, #d97706)",
    "linear-gradient(135deg, #06b6d4, #0284c7)",
    "linear-gradient(135deg, #8b5cf6, #7c3aed)",
    "linear-gradient(135deg, #f43f5e, #e11d48)",
    "linear-gradient(135deg, #14b8a6, #0d9488)",
  ];

  let cleanName = $derived(name.trim() || "Gyro");

  let initials = $derived.by(() => {
    const parts = cleanName.split(/\s+/).filter(Boolean);
    if (parts.length >= 2) {
      return `${parts[0][0] ?? ""}${parts[1][0] ?? ""}`.toUpperCase();
    }
    return cleanName.slice(0, 2).toUpperCase();
  });

  let bgGradient = $derived.by(() => {
    let hash = 0;
    for (let i = 0; i < cleanName.length; i++) {
      hash = (hash * 31 + cleanName.charCodeAt(i)) | 0;
    }
    return PALETTES[Math.abs(hash) % PALETTES.length];
  });

  let showImg = $derived(Boolean(src && src.trim() && !imgFailed));
  let isSmallSize = $derived(size === "xs" || size === "sm");
  let displaySrc = $derived(
    isSmallSize && smallSrc ? smallSrc : (src ?? ""),
  );

  function handleImgLoad(e: Event) {
    if (!isSmallSize || !src || smallSrc) return;
    const img = e.currentTarget as HTMLImageElement;
    const mip = buildSmallMip(src, img);
    if (mip !== src) {
      smallSrc = mip;
    }
  }
</script>

<span
  class="relative inline-flex items-center justify-center rounded-full overflow-hidden shrink-0 select-none font-extrabold text-white shadow-sm {SIZE_CLASSES[size]} {ring
    ? 'ring-2 ring-[var(--bg-elevated)]'
    : ''} {isHost ? 'ring-2 ring-[var(--gold)]/85' : ''} {extraClass}"
  style={!showImg ? `background: ${bgGradient};` : "background: #ffffff;"}
  title={cleanName}
>
  {#if showImg}
    <img
      src={displaySrc}
      alt={cleanName}
      draggable="false"
      class="w-full h-full object-cover block"
      onload={handleImgLoad}
      onerror={() => {
        imgFailed = true;
      }}
    />
    <span
      class="pointer-events-none absolute inset-0 rounded-full ring-1 ring-inset ring-black/10"
      aria-hidden="true"
    ></span>
  {:else}
    <span aria-hidden="true">{initials}</span>
  {/if}
</span>
