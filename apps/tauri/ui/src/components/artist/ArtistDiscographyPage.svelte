<script lang="ts">
  import { ArrowLeft } from "lucide-svelte";
  import { resolveLocale, t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Album } from "../../lib/types";
  import SelectDropdown, { type SelectOption } from "../SelectDropdown.svelte";
  import MediaCard from "../ui/MediaCard.svelte";
  import PageContainer from "../ui/PageContainer.svelte";

  type DiscographyTab = "albums" | "singles";
  type SortMode = "default" | "newest" | "oldest" | "title";

  interface Props {
    artistName: string;
    albums: Album[];
    singles: Album[];
    initialTab: DiscographyTab;
    onBack: () => void;
  }

  let { artistName, albums, singles, initialTab, onBack }: Props = $props();

  let activeTab = $state<DiscographyTab>("albums");
  let sortMode = $state<SortMode>("default");
  let isSpanish = $derived(resolveLocale() === "es");

  $effect(() => {
    activeTab = initialTab;
    sortMode = "default";
  });

  let sortOptions = $derived<SelectOption[]>([
    { value: "default", label: isSpanish ? "Predeterminado" : "Default" },
    { value: "newest", label: isSpanish ? "Más recientes" : "Newest" },
    { value: "oldest", label: isSpanish ? "Más antiguos" : "Oldest" },
    { value: "title", label: "A–Z" },
  ]);

  let currentItems = $derived.by(() => {
    const base = activeTab === "albums" ? albums : singles;
    if (sortMode === "default") return base;
    const copy = [...base];
    if (sortMode === "newest") {
      copy.sort((a, b) => (b.year ?? 0) - (a.year ?? 0));
    } else if (sortMode === "oldest") {
      copy.sort((a, b) => (a.year ?? 9999) - (b.year ?? 9999));
    } else {
      copy.sort((a, b) => a.title.localeCompare(b.title));
    }
    return copy;
  });

  let typeLabel = $derived(
    activeTab === "albums"
      ? t("album.badge_album")
      : isSpanish
        ? "Single / EP"
        : "Single / EP",
  );
</script>

<PageContainer size="wide" padding="detail" bottomSpace="detail" class="space-y-6">
  <div class="space-y-4">
    <button
      type="button"
      class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] bg-[var(--surface)] hover:bg-[var(--surface-hover)] transition-all duration-[120ms] ease-out active:scale-[0.97]"
      onclick={onBack}
    >
      <ArrowLeft size={15} />
      <span>{t("nav.back")}</span>
    </button>

    <h1 class="font-display text-[30px] sm:text-[36px] font-bold tracking-[-0.025em] leading-tight">
      {artistName}
    </h1>

    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2">
        {#if albums.length > 0}
          <button
            type="button"
            class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-[13px] font-semibold transition-all duration-[120ms] ease-out active:scale-[0.97] {activeTab === 'albums'
              ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
              : 'bg-[var(--surface)] text-[var(--text-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]'}"
            onclick={() => (activeTab = "albums")}
          >
            <span>{t("artist.albums")}</span>
            <span class="font-mono text-2xs opacity-80 numeric">{albums.length}</span>
          </button>
        {/if}

        {#if singles.length > 0}
          <button
            type="button"
            class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-[13px] font-semibold transition-all duration-[120ms] ease-out active:scale-[0.97] {activeTab === 'singles'
              ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
              : 'bg-[var(--surface)] text-[var(--text-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]'}"
            onclick={() => (activeTab = "singles")}
          >
            <span>{t("artist.singles")}</span>
            <span class="font-mono text-2xs opacity-80 numeric">{singles.length}</span>
          </button>
        {/if}
      </div>

      {#if currentItems.length > 1}
        <div class="w-44">
          <SelectDropdown
            variant="field"
            align="right"
            value={sortMode}
            options={sortOptions}
            ariaLabel={isSpanish ? "Ordenar" : "Sort"}
            onChange={(val) => (sortMode = val as SortMode)}
          />
        </div>
      {/if}
    </div>
  </div>

  <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-7 gap-4">
    {#each currentItems as item (item.id)}
      <MediaCard
        variant="square"
        title={item.title}
        subtitle={item.year ? `${typeLabel} · ${item.year}` : typeLabel}
        imageUrl={item.cover_url}
        wrapTitleOnMobile={false}
        onclick={() => player.openAlbum(item.id, item.title, item.cover_url)}
      />
    {/each}
  </div>
</PageContainer>
