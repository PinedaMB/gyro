<script lang="ts">
  import { ExternalLink, Sparkles, X } from "lucide-svelte";
  import { getAndroidBridge } from "../lib/androidBridge";
  import { api, isTauriRuntime } from "../lib/api";
  import { CHANGELOG, normalizeVersion, type ChangelogCategory } from "../lib/changelog";
  import { resolveLocale, t } from "../lib/i18n.svelte";
  import { updater } from "../lib/stores/updater.svelte";
  import ModalSheet from "./ModalSheet.svelte";

  const RELEASES_URL = "https://github.com/PinedaMB/gyrotube/releases";

  let locale = $derived(resolveLocale());
  let currentNorm = $derived(normalizeVersion(updater.currentVersion));

  function categoryBadge(cat: ChangelogCategory): { label: string; classes: string } {
    if (cat === "new") {
      return {
        label: t("whats_new.tag_new"),
        classes: "bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]/45",
      };
    }
    if (cat === "improved") {
      return {
        label: t("whats_new.tag_improved"),
        classes: "bg-sky-500/15 text-sky-400 border-sky-400/35",
      };
    }
    return {
      label: t("whats_new.tag_fixed"),
      classes: "bg-[var(--gold-soft)] text-[var(--gold-bright)] border-[var(--gold-border)]/45",
    };
  }

  function openReleases() {
    const androidBridge = getAndroidBridge();
    if (androidBridge?.openExternalUrl) {
      androidBridge.openExternalUrl(RELEASES_URL);
      return;
    }
    if (isTauriRuntime()) {
      void api.openExternalUrl(RELEASES_URL).catch(() => {
        window.open(RELEASES_URL, "_blank", "noopener,noreferrer");
      });
    } else {
      window.open(RELEASES_URL, "_blank", "noopener,noreferrer");
    }
  }
</script>

<ModalSheet
  open={updater.whatsNewOpen}
  label={t("whats_new.title")}
  maxWidth={540}
  onClose={() => updater.closeWhatsNew()}
>
  <div class="p-5 sm:p-6 space-y-5">
    <!-- Header -->
    <div class="flex items-start justify-between gap-3">
      <div class="flex items-center gap-3 min-w-0">
        <span
          class="w-10 h-10 rounded-2xl bg-[var(--accent-soft)] border border-[var(--accent-border)]/50 text-[var(--accent-bright)] inline-flex items-center justify-center shrink-0"
        >
          <Sparkles size={19} />
        </span>
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h2 class="text-[18px] font-extrabold tracking-tight leading-tight">
              {t("whats_new.title")}
            </h2>
            <span
              class="px-2 py-0.5 rounded-full text-[11px] font-bold numeric bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]/40"
            >
              v{currentNorm}
            </span>
          </div>
          <p class="text-[12.5px] text-[var(--text-muted)] mt-0.5">
            {t("whats_new.subtitle")}
          </p>
        </div>
      </div>

      <button
        type="button"
        class="icon-btn shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
        aria-label={t("common.close")}
        onclick={() => updater.closeWhatsNew()}
      >
        <X size={18} />
      </button>
    </div>

    <!-- Release entries -->
    <div class="space-y-4">
      {#each CHANGELOG as release (release.version)}
        {@const isCurrent = normalizeVersion(release.version) === currentNorm}
        <section
          class="rounded-2xl border p-4 space-y-3 {isCurrent
            ? 'bg-[var(--surface)] border-[var(--accent-border)]/45'
            : 'bg-[var(--bg)]/45 border-[var(--border)]'}"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-[14px] font-extrabold numeric tracking-tight">
              Gyro v{release.version}
            </span>
            {#if isCurrent}
              <span
                class="px-2 py-0.5 rounded-full text-[10.5px] font-bold uppercase tracking-wide bg-[var(--accent-soft)] text-[var(--accent-bright)]"
              >
                {t("whats_new.current_badge")}
              </span>
            {/if}
          </div>

          <ul class="space-y-2.5">
            {#each release.items as item}
              {@const badge = categoryBadge(item.category)}
              <li class="flex items-start gap-2.5 text-[13px] leading-relaxed">
                <span
                  class="mt-0.5 px-1.5 py-0.5 rounded-md border text-[10px] font-bold uppercase tracking-wide shrink-0 {badge.classes}"
                >
                  {badge.label}
                </span>
                <span class="text-[var(--text)]/92 min-w-0">
                  {locale === "es" ? item.es : item.en}
                </span>
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>

    <!-- Footer -->
    <div class="flex items-center justify-between gap-3 pt-1">
      <button
        type="button"
        class="inline-flex items-center gap-1.5 text-[12.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] transition-colors"
        onclick={openReleases}
      >
        <span>{t("whats_new.github_releases")}</span>
        <ExternalLink size={12} />
      </button>

      <button
        type="button"
        class="pill-btn primary !px-5 !py-2"
        onclick={() => updater.closeWhatsNew()}
      >
        {t("whats_new.got_it")}
      </button>
    </div>
  </div>
</ModalSheet>
