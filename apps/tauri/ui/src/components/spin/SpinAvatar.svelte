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

  $effect(() => {
    void src;
    imgFailed = false;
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
</script>

<span
  class="relative inline-flex items-center justify-center rounded-full overflow-hidden shrink-0 select-none font-extrabold text-white shadow-sm {SIZE_CLASSES[size]} {ring
    ? 'ring-2 ring-[var(--bg-elevated)]'
    : ''} {isHost ? 'ring-2 ring-[var(--gold)]/85' : ''} {extraClass}"
  style={!showImg ? `background: ${bgGradient};` : "background: var(--surface);"}
  title={cleanName}
>
  {#if showImg}
    <img
      src={src ?? ""}
      alt={cleanName}
      class="w-full h-full object-cover"
      onerror={() => {
        imgFailed = true;
      }}
    />
  {:else}
    <span aria-hidden="true">{initials}</span>
  {/if}
</span>
