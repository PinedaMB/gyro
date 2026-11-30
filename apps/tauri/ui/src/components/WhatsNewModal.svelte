<script lang="ts">
  import { ChevronDown, ExternalLink, Sparkles, Wrench, X, Zap } from "lucide-svelte";
  import { getAndroidBridge } from "../lib/androidBridge";
  import { api, isTauriRuntime } from "../lib/api";
  import { CHANGELOG, normalizeVersion, type ChangelogCategory } from "../lib/changelog";
  import { resolveLocale, t } from "../lib/i18n.svelte";
  import { updater } from "../lib/stores/updater.svelte";
  import ModalSheet from "./ModalSheet.svelte";

  const RELEASES_URL = "https://github.com/PinedaMB/gyrotube/releases";

  let locale = $derived(resolveLocale());
  let currentNorm = $derived(normalizeVersion(updater.currentVersion));
  let showPrevious = $state(false);

  let currentRelease = $derived(
    CHANGELOG.find((r) => normalizeVersion(r.version) === currentNorm) ?? CHANGELOG[0],
  );
  let previousReleases = $derived(
    CHANGELOG.filter((r) => r.version !== currentRelease?.version),
  );

  function categoryStyle(cat: ChangelogCategory): {
    label: string;
    iconBox: string;
  } {
    if (cat === "new") {
      return {
        label: t("whats_new.tag_new"),
        iconBox:
          "bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]/45",
      };
    }
    if (cat === "improved") {
      return {
        label: t("whats_new.tag_improved"),
        iconBox: "bg-sky-500/14 text-sky-400 border-sky-400/35",
      };
    }
    return {
      label: t("whats_new.tag_fixed"),
      iconBox: "bg-[var(--gold-soft)] text-[var(--gold-bright)] border-[var(--gold-border)]/45",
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
  maxWidth={520}
  onClose={() => updater.closeWhatsNew()}
>
  <div class="flex flex-col max-h-[82vh] sm:max-h-[calc(100vh-56px)]">
    <!-- Sticky Header -->
    <header
      class="shrink-0 flex items-center justify-between gap-3 px-5 sm:px-6 pt-5 pb-4 border-b border-[var(--border)]"
      style="background: linear-gradient(180deg, rgba(var(--ambient-rgb), 0.12) 0%, transparent 100%);"
    >
      <div class="flex items-center gap-3 min-w-0">
        <span
          class="w-10 h-10 rounded-2xl bg-[var(--accent-soft)] border border-[var(--accent-border)]/50 text-[var(--accent-bright)] inline-flex items-center justify-center shrink-0 shadow-[0_6px_18px_rgba(16,185,129,0.18)]"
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
              v{currentRelease?.version ?? currentNorm}
            </span>
          </div>
          <p class="text-[12.5px] text-[var(--text-muted)] mt-0.5 leading-snug">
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
    </header>

    <!-- Scrollable Body -->
    <div class="flex-1 min-h-0 overflow-y-auto scroll-y px-5 sm:px-6 py-4 space-y-4">
      {#if currentRelease}
        <ul class="space-y-3.5">
          {#each currentRelease.items as item, idx (idx)}
            {@const style = categoryStyle(item.category)}
            <li class="flex items-start gap-3">
              <span
                class="mt-0.5 w-7 h-7 rounded-lg border inline-flex items-center justify-center shrink-0 {style.iconBox}"
                title={style.label}
                aria-label={style.label}
              >
                {#if item.category === "new"}
                  <Sparkles size={13.5} />
                {:else if item.category === "improved"}
                  <Zap size={13.5} />
                {:else}
                  <Wrench size={13.5} />
                {/if}
              </span>
              <div class="min-w-0 flex-1 space-y-0.5">
                <div class="text-[13.5px] font-bold text-[var(--text)] leading-snug">
                  {locale === "es" ? item.title.es : item.title.en}
                </div>
                <p class="text-[12.5px] text-[var(--text-muted)] leading-relaxed">
                  {locale === "es" ? item.description.es : item.description.en}
                </p>
              </div>
            </li>
          {/each}
        </ul>
      {/if}

      {#if previousReleases.length > 0}
        <div class="pt-1 border-t border-[var(--border)]">
          <button
            type="button"
            class="w-full flex items-center justify-between gap-2 py-2 text-[12.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] transition-colors"
            aria-expanded={showPrevious}
            onclick={() => (showPrevious = !showPrevious)}
          >
            <span>{t("whats_new.previous_versions", { count: previousReleases.length })}</span>
            <ChevronDown
              size={15}
              class="transition-transform duration-200 {showPrevious ? 'rotate-180' : ''}"
            />
          </button>

          {#if showPrevious}
            <div class="space-y-3 pt-2 pb-1">
              {#each previousReleases as release (release.version)}
                <section
                  class="rounded-2xl border border-[var(--border)] bg-[var(--surface)]/70 p-3.5 space-y-2.5"
                >
                  <div class="text-[12.5px] font-extrabold numeric text-[var(--text-muted)]">
                    Gyro v{release.version}
                  </div>
                  <ul class="space-y-2.5">
                    {#each release.items as item, idx (idx)}
                      {@const style = categoryStyle(item.category)}
                      <li class="flex items-start gap-2.5">
                        <span
                          class="mt-0.5 w-6 h-6 rounded-md border inline-flex items-center justify-center shrink-0 {style.iconBox}"
                          title={style.label}
                          aria-label={style.label}
                        >
                          {#if item.category === "new"}
                            <Sparkles size={12} />
                          {:else if item.category === "improved"}
                            <Zap size={12} />
                          {:else}
                            <Wrench size={12} />
                          {/if}
                        </span>
                        <div class="min-w-0 flex-1">
                          <div class="text-[12.5px] font-semibold text-[var(--text)] leading-snug">
                            {locale === "es" ? item.title.es : item.title.en}
                          </div>
                          <p class="text-[12px] text-[var(--text-muted)] leading-relaxed mt-0.5">
                            {locale === "es" ? item.description.es : item.description.en}
                          </p>
                        </div>
                      </li>
                    {/each}
                  </ul>
                </section>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <!-- Sticky Footer -->
    <footer
      class="shrink-0 flex items-center justify-between gap-3 px-5 sm:px-6 py-3.5 border-t border-[var(--border)] bg-[var(--bg-elevated)]"
    >
      <button
        type="button"
        class="inline-flex items-center gap-1.5 text-[12.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] transition-colors"
        onclick={openReleases}
      >
        <span>{t("whats_new.github_releases")}</span>
        <ExternalLink size={12} />
      </button>

      <!-- svelte-ignore a11y_autofocus -->
      <button
        type="button"
        autofocus
        class="pill-btn primary !px-5 !py-2 focus-visible:!outline-none"
        onclick={() => updater.closeWhatsNew()}
      >
        {t("whats_new.got_it")}
      </button>
    </footer>
  </div>
</ModalSheet>
