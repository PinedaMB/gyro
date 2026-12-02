<script lang="ts">
  import { Check, Download, ExternalLink, Heart, Info, RefreshCw, ShieldCheck, Sparkles, X } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, scale } from "svelte/transition";
  import { getAndroidBridge } from "../../lib/androidBridge";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { updater } from "../../lib/stores/updater.svelte";

  const GITHUB_URL = "https://github.com/PinedaMB/gyro";

  function openExternal(url: string) {
    const androidBridge = getAndroidBridge();
    if (androidBridge?.openExternalUrl) {
      androidBridge.openExternalUrl(url);
      return;
    }
    if (isTauriRuntime()) {
      void api.openExternalUrl(url).catch(() => {
        window.open(url, "_blank", "noopener,noreferrer");
      });
    } else {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  }

  let tapCount = $state(0);
  let tapResetTimer: number | undefined;
  let easterEggOpen = $state(false);
  let logoPop = $state(false);
  let chibiBounce = $state(false);
  let chibiBounceTimer: number | undefined;

  interface EggBurst {
    id: number;
    dx: number;
    dy: number;
    rot: number;
    symbol: string;
  }
  let nextBurstId = 0;
  let bursts = $state<EggBurst[]>([]);
  const BURST_SYMBOLS = ["💗", "🌻", "✨", "🌸", "💖"];

  let isNaomiPalette = $derived(player.themePalette === "rose-pine");

  $effect(() => () => {
    window.clearTimeout(tapResetTimer);
    window.clearTimeout(chibiBounceTimer);
  });

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  }

  function triggerChibiBurst() {
    chibiBounce = false;
    window.clearTimeout(chibiBounceTimer);
    requestAnimationFrame(() => {
      chibiBounce = true;
      chibiBounceTimer = window.setTimeout(() => {
        chibiBounce = false;
      }, 420);
    });

    const created: EggBurst[] = Array.from({ length: 6 }, (_, i) => {
      const angle = (-155 + i * 26 + (Math.random() * 12 - 6)) * (Math.PI / 180);
      const dist = 56 + Math.random() * 26;
      return {
        id: ++nextBurstId,
        dx: Math.round(Math.cos(angle) * dist),
        dy: Math.round(Math.sin(angle) * dist),
        rot: Math.round(Math.random() * 34 - 17),
        symbol: BURST_SYMBOLS[(nextBurstId + i) % BURST_SYMBOLS.length],
      };
    });
    bursts = [...bursts.slice(-18), ...created];
    const ids = new Set(created.map((b) => b.id));
    window.setTimeout(() => {
      bursts = bursts.filter((b) => !ids.has(b.id));
    }, 950);
  }

  function handleLogoTap() {
    logoPop = true;
    window.setTimeout(() => {
      logoPop = false;
    }, 180);

    tapCount += 1;
    window.clearTimeout(tapResetTimer);
    if (tapCount >= 5) {
      tapCount = 0;
      easterEggOpen = true;
      window.setTimeout(() => triggerChibiBurst(), 180);
      return;
    }
    tapResetTimer = window.setTimeout(() => {
      tapCount = 0;
    }, 2200);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && easterEggOpen) easterEggOpen = false;
  }}
/>

<section class="space-y-2.5">
  <h2 class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1">
    <Info size={12} class="text-[var(--accent-bright)]" />
    {t("settings.about")}
  </h2>
  <div
    class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] overflow-hidden"
    style="box-shadow: var(--card-shadow);"
  >
    <div class="p-4 flex items-center gap-3.5">
      <button
        type="button"
        class="shrink-0 rounded-2xl focus:outline-none cursor-default transition-transform duration-150 {logoPop
          ? 'scale-90 rotate-12'
          : ''}"
        aria-label="Gyro"
        onclick={handleLogoTap}
      >
        <img
          src="/gyrotube.svg"
          alt="Gyro"
          class="w-12 h-12 drop-shadow-[0_4px_12px_rgba(16,185,129,0.3)] select-none"
        />
      </button>
      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2 flex-wrap">
          <span class="text-[16px] font-extrabold tracking-tight">Gyro</span>
          <button
            type="button"
            class="px-2 py-0.5 rounded-full text-[10.5px] font-bold numeric bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]/40 cursor-default transition-transform duration-100 active:scale-90"
            onclick={handleLogoTap}
          >
            v{updater.currentVersion}
          </button>
        </div>
        <p class="text-[12.5px] text-[var(--text-muted)] mt-0.5 leading-snug">
          {t("settings.about_desc")}
        </p>
      </div>
    </div>

    <!-- Updates row -->
    <div class="px-4 py-3 space-y-2">
      <div class="flex items-center justify-between gap-3 text-[13px]">
        <div class="min-w-0">
          <div class="font-medium text-[var(--text)]">{t("updater.label")}</div>
          <div class="text-[12px] text-[var(--text-muted)] mt-0.5">
            {#if updater.status === "checking"}
              {t("updater.checking")}
            {:else if updater.status === "installing"}
              {updater.progressPct !== null
                ? t("updater.installing", { pct: updater.progressPct })
                : t("updater.installing_indeterminate")}
            {:else if updater.status === "available" && updater.latestVersion}
              <span class="text-[var(--accent-bright)] font-semibold">
                {t("updater.available", { version: updater.latestVersion })}
              </span>
            {:else if updater.status === "up_to_date"}
              <span class="inline-flex items-center gap-1 text-[var(--accent-bright)]">
                <Check size={12} />
                {t("updater.up_to_date")}
              </span>
            {:else if updater.status === "error"}
              <div class="space-y-0.5">
                <div class="text-rose-400">{t("updater.error")}</div>
                {#if updater.errorMessage}
                  <div class="text-[11px] text-[var(--text-muted)] break-words">
                    {updater.errorMessage}
                  </div>
                {/if}
              </div>
            {:else}
              v{updater.currentVersion}
            {/if}
          </div>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          {#if updater.status === "available" && updater.latestVersion}
            <button
              type="button"
              class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-bold bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-white transition-colors active:scale-95"
              onclick={() => void updater.installOrDownload()}
            >
              {#if updater.canAutoInstall}
                <Download size={13} />
                <span>{t("updater.install_btn")}</span>
              {:else}
                <ExternalLink size={13} />
                <span>{t("updater.download_btn", { version: updater.latestVersion })}</span>
              {/if}
            </button>
          {:else if updater.status === "error"}
            <button
              type="button"
              class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--bg)]/60 hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-colors"
              onclick={() => openExternal(updater.downloadUrl || updater.releaseUrl)}
            >
              <ExternalLink size={12} />
              <span>{t("updater.open_releases")}</span>
            </button>
          {/if}

          <button
            type="button"
            disabled={updater.status === "checking" || updater.status === "installing"}
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--bg)]/60 hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-colors disabled:opacity-50"
            onclick={() => void updater.check(false)}
          >
            <RefreshCw size={12} class={updater.status === "checking" ? "animate-spin" : ""} />
            <span>{t("updater.check_btn")}</span>
          </button>
        </div>
      </div>

      {#if updater.status === "installing"}
        <div class="h-1.5 rounded-full bg-[var(--border)] overflow-hidden">
          <div
            class="h-full rounded-full bg-[var(--accent-bright)] transition-[width] duration-200"
            style="width: {updater.progressPct ?? 35}%;"
          ></div>
        </div>
      {/if}
    </div>

    <!-- What's New / Changelog row -->
    <div class="px-4 py-3 flex items-center justify-between gap-3 text-[13px]">
      <div class="min-w-0">
        <div class="font-medium text-[var(--text)] inline-flex items-center gap-1.5">
          <Sparkles size={14} class="text-[var(--accent-bright)] shrink-0" />
          <span>{t("whats_new.title")}</span>
        </div>
        <div class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {t("whats_new.settings_sub", { version: updater.currentVersion })}
        </div>
      </div>
      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--bg)]/60 hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-colors shrink-0"
        onclick={() => updater.openWhatsNew()}
      >
        <span>{t("whats_new.view_btn")}</span>
      </button>
    </div>

    <div class="px-4 py-3 flex items-center justify-between gap-4 text-[13px]">
      <span class="text-[var(--text-muted)] font-medium">{t("settings.about_engine")}</span>
      <span class="font-semibold text-right">{t("settings.about_engine_val")}</span>
    </div>

    <div class="px-4 py-3 flex items-center justify-between gap-4 text-[13px]">
      <span class="text-[var(--text-muted)] font-medium inline-flex items-center gap-1.5">
        <ShieldCheck size={14} class="text-[var(--accent-bright)]" />
        {t("settings.about_privacy")}
      </span>
      <span class="font-semibold text-right">{t("settings.about_privacy_val")}</span>
    </div>

    <!-- Credits row -->
    <div
      class="px-4 py-3.5 flex items-center justify-between gap-3"
      style="background: linear-gradient(90deg, rgba(16, 185, 129, 0.06) 0%, transparent 55%);"
    >
      <div class="flex items-center gap-3.5 min-w-0">
        <div
          class="w-11 h-11 rounded-full bg-[#f4f4f6] p-0.5 ring-2 ring-[var(--accent-border)]/45 shadow-[0_4px_14px_rgba(0,0,0,0.22)] shrink-0 overflow-hidden"
        >
          <img
            src="/author-avatar.png"
            alt="PinedaMB"
            class="w-full h-full rounded-full object-contain select-none"
          />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="text-[14px] font-bold text-[var(--text)] truncate">PinedaMB</span>
            <span
              class="px-1.5 py-0.5 rounded-full text-[10px] font-bold uppercase tracking-wide bg-[var(--bg)]/70 border border-[var(--border)] text-[var(--text-muted)]"
            >
              {t("settings.about_license")}
            </span>
          </div>
          <div class="text-[12px] text-[var(--text-muted)] mt-0.5 truncate">
            {t("settings.about_author_role")}
          </div>
        </div>
      </div>
      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--bg)]/60 hover:bg-[var(--surface-hover)] hover:border-[var(--accent-border)]/50 border border-[var(--border)] text-[var(--text)] transition-all active:scale-95 shrink-0 cursor-pointer"
        onclick={() => openExternal(GITHUB_URL)}
      >
        <svg viewBox="0 0 24 24" class="w-3.5 h-3.5 fill-current shrink-0" aria-hidden="true">
          <path
            d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z"
          />
        </svg>
        <span>{t("settings.about_github")}</span>
        <ExternalLink size={11} class="text-[var(--text-muted)]" />
      </button>
    </div>
  </div>
</section>

{#if easterEggOpen}
  <div use:portal class="contents">
    <div
      transition:fade|global={{ duration: 200 }}
      class="fixed inset-0 z-[95] flex items-center justify-center p-5 bg-black/70 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-label="Naomi Alejandra"
    >
      <button
        type="button"
        class="fixed inset-0 cursor-default"
        aria-label={t("common.close")}
        onclick={() => (easterEggOpen = false)}
      ></button>

      <div
        transition:scale|global={{ start: 0.88, duration: 260, easing: cubicOut }}
        class="egg-card relative z-10 w-full max-w-[320px] rounded-[28px] bg-[var(--bg-elevated)] border border-pink-400/30 px-6 pt-10 pb-7 text-center shadow-[0_28px_72px_rgba(0,0,0,0.68),0_0_40px_rgba(244,114,182,0.14)] overflow-hidden"
      >
        <!-- Dual rose + sunflower ambient halos -->
        <div
          class="egg-glow pointer-events-none absolute -top-20 left-1/2 -translate-x-1/2 w-64 h-64 rounded-full opacity-30"
          style="background: radial-gradient(circle, #f472b6 0%, rgba(251, 191, 36, 0.35) 48%, transparent 72%);"
        ></div>
        <div
          class="pointer-events-none absolute -bottom-24 -right-12 w-48 h-48 rounded-full opacity-20"
          style="background: radial-gradient(circle, #fbbf24 0%, transparent 70%);"
        ></div>

        <!-- Gentle drifting sparkles & hearts -->
        <div class="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden="true">
          <span class="egg-sparkle" style="left: 14%; bottom: 16%; animation-delay: 0s;">✦</span>
          <span class="egg-sparkle text-amber-300/70" style="left: 82%; bottom: 24%; animation-delay: 1.1s;">✦</span>
          <span class="egg-sparkle text-pink-300/65" style="left: 24%; bottom: 8%; animation-delay: 2.2s;">♡</span>
          <span class="egg-sparkle text-pink-300/60" style="left: 74%; bottom: 10%; animation-delay: 0.6s;">♡</span>
          <span class="egg-sparkle text-amber-300/60" style="left: 50%; bottom: 6%; animation-delay: 1.7s;">✦</span>
        </div>

        <button
          type="button"
          class="absolute top-3.5 right-3.5 z-20 w-8 h-8 rounded-full flex items-center justify-center bg-[var(--surface)]/80 border border-[var(--border)] text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors active:scale-95"
          aria-label={t("common.close")}
          onclick={() => (easterEggOpen = false)}
        >
          <X size={14} />
        </button>

        <!-- Interactive chibi portrait -->
        <div class="relative mx-auto w-36 h-36 flex items-center justify-center">
          <div
            class="pointer-events-none absolute inset-2 rounded-full border border-pink-400/20"
            style="background: radial-gradient(circle, rgba(244,114,182,0.16) 0%, rgba(251,191,36,0.08) 58%, transparent 76%);"
          ></div>

          <button
            type="button"
            class="relative z-10 w-32 h-32 rounded-full flex items-center justify-center cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-pink-400/60"
            aria-label="Naomi Alejandra"
            onclick={triggerChibiBurst}
          >
            <img
              src="/dedication.webp"
              alt="Naomi Alejandra"
              class="egg-float w-32 h-32 object-contain drop-shadow-[0_12px_26px_rgba(244,114,182,0.34)] select-none {chibiBounce
                ? 'egg-bounce'
                : ''}"
            />
          </button>

          {#each bursts as b (b.id)}
            <span
              class="egg-burst pointer-events-none absolute left-1/2 top-1/2 z-20 text-[17px] select-none"
              style="--dx: {b.dx}px; --dy: {b.dy}px; --rot: {b.rot}deg;"
              aria-hidden="true"
            >
              {b.symbol}
            </span>
          {/each}
        </div>

        <!-- Dedication typography -->
        <div class="relative mt-3.5 space-y-1.5">
          <p class="text-[11px] font-bold uppercase tracking-[0.14em] text-[var(--text-muted)]">
            Para
          </p>
          <p class="text-[20px] font-black tracking-tight inline-flex items-center justify-center gap-1.5 leading-tight">
            <span class="bg-gradient-to-r from-pink-400 via-rose-400 to-amber-300 bg-clip-text text-transparent">
              Naomi Alejandra
            </span>
            <Heart size={16} class="text-pink-400 fill-pink-400 animate-pulse shrink-0" />
          </p>
          <p class="text-[13px] leading-relaxed text-[var(--text-muted)] max-w-[240px] mx-auto pt-1">
            Cada canción suena mejor cuando pienso en ti.
          </p>
        </div>

        <!-- Quick Naomi Bloom theme pill -->
        <div class="relative mt-5">
          <button
            type="button"
            class="inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-semibold border transition-all active:scale-95 {isNaomiPalette
              ? 'bg-pink-500/15 border-pink-400/40 text-pink-400'
              : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)] text-[var(--text)]'}"
            onclick={() => {
              player.setThemePalette("rose-pine");
              triggerChibiBurst();
            }}
          >
            {#if isNaomiPalette}
              <Check size={13} />
              <span>Naomi Bloom activo</span>
            {:else}
              <Sparkles size={13} class="text-pink-400" />
              <span>Usar tema Naomi Bloom</span>
            {/if}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  @keyframes egg-float {
    0%, 100% {
      transform: translateY(0px);
    }
    50% {
      transform: translateY(-5px);
    }
  }

  @keyframes egg-bounce {
    0% {
      transform: scale(1);
    }
    32% {
      transform: scale(1.13, 0.91);
    }
    62% {
      transform: scale(0.95, 1.06);
    }
    100% {
      transform: scale(1);
    }
  }

  @keyframes egg-sparkle {
    0% {
      opacity: 0;
      transform: translateY(0) scale(0.7);
    }
    25% {
      opacity: 0.75;
    }
    85% {
      opacity: 0.45;
    }
    100% {
      opacity: 0;
      transform: translateY(-76px) scale(1.05);
    }
  }

  @keyframes egg-burst {
    0% {
      opacity: 1;
      transform: translate(-50%, -50%) scale(0.45) rotate(0deg);
    }
    70% {
      opacity: 0.95;
    }
    100% {
      opacity: 0;
      transform: translate(calc(-50% + var(--dx)), calc(-50% + var(--dy))) scale(1.15) rotate(var(--rot));
    }
  }

  .egg-float {
    animation: egg-float 3.4s ease-in-out infinite;
  }

  .egg-bounce {
    animation: egg-bounce 420ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }

  .egg-sparkle {
    position: absolute;
    font-size: 11px;
    color: rgba(244, 114, 182, 0.7);
    animation: egg-sparkle 4.2s ease-out infinite;
  }

  .egg-burst {
    animation: egg-burst 920ms cubic-bezier(0.16, 1, 0.3, 1) forwards;
  }

  @media (prefers-reduced-motion: reduce) {
    .egg-float,
    .egg-sparkle,
    .egg-burst,
    .egg-bounce {
      animation: none;
    }
  }
</style>
