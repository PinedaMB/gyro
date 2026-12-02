<script lang="ts">
  import { Download, FolderArchive, HardDrive, History, Trash2, Upload } from "lucide-svelte";
  import { getAndroidBridge } from "../../lib/androidBridge";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";

  interface Props {
    cacheBytes: number;
    downloadsBytes: number;
    onClearCache: () => Promise<void>;
    onClearDownloads: () => Promise<void>;
  }

  let { cacheBytes, downloadsBytes, onClearCache, onClearDownloads }: Props = $props();

  let fileInputEl = $state<HTMLInputElement | null>(null);

  let cacheMb = $derived((cacheBytes / (1024 * 1024)).toFixed(1));
  let downloadsMb = $derived((downloadsBytes / (1024 * 1024)).toFixed(1));
  let downloadedCount = $derived(player.downloadedTrackIds.size);
  let downloadsSongLabel = $derived(
    downloadedCount === 1
      ? t("collection.song_one")
      : t("collection.song_many", { count: downloadedCount }),
  );
  let cachePct = $derived(Math.min(100, (cacheBytes / (1024 * 1024 * 1024)) * 100));

  async function exportLibrary() {
    try {
      const json = player.exportLibraryJson();
      const date = new Date().toISOString().slice(0, 10);
      const filename = `gyro-library-${date}.json`;

      const androidBridge = getAndroidBridge();
      if (device.isAndroid && androidBridge?.saveBackupJson) {
        const res = androidBridge.saveBackupJson(filename, json);
        if (res === "ok") {
          player.showToast(t("settings.export_done"));
          return;
        }
        throw new Error(res.replace(/^error:/, "") || "Backup export failed");
      }

      if (isTauriRuntime() && !device.isAndroid) {
        await api.saveBackupJson(filename, json);
        player.showToast(t("settings.export_done"));
        return;
      }

      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
      player.showToast(t("settings.export_done"));
    } catch (err) {
      player.showToast(String(err));
    }
  }

  async function handleImportFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      const text = await file.text();
      const res = player.importLibraryJson(text);
      if (res.favoritesAdded === 0 && res.playlistsAdded === 0 && res.artistsAdded === 0) {
        player.showToast(t("settings.import_nothing"));
      } else {
        player.showToast(
          t("settings.import_done", {
            favorites: res.favoritesAdded,
            playlists: res.playlistsAdded,
          }),
        );
      }
    } catch {
      player.showToast(t("settings.import_invalid"));
    }
  }
</script>

<section class="space-y-2.5">
  <h2 class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1">
    <HardDrive size={12} class="text-[var(--accent-bright)]" />
    {t("settings.storage")}
  </h2>
  <div
    class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] overflow-hidden"
    style="box-shadow: var(--card-shadow);"
  >
    <div class="p-4 flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0 flex-1">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <HardDrive size={16} />
        </span>
        <div class="min-w-0 flex-1 space-y-1.5">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.cache")}</div>
          <div class="text-[12px] text-[var(--text-muted)] numeric">
            {t("settings.cache_sub", { mb: cacheMb })}
          </div>
          <div class="h-1.5 w-full max-w-[260px] rounded-full bg-[var(--control-track)] overflow-hidden">
            <div
              class="h-full rounded-full bg-[var(--accent-bright)] transition-[width] duration-300"
              style="width: {cachePct}%"
            ></div>
          </div>
        </div>
      </div>
      <button
        type="button"
        class="pill-btn hover:!bg-red-500/20 hover:!border-red-500/40 hover:!text-red-400 shrink-0"
        disabled={cacheBytes === 0}
        onclick={() => void onClearCache()}
      >
        <Trash2 size={13} />
        {t("settings.clear")}
      </button>
    </div>

    <div class="p-4 flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0 flex-1">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <Download size={16} />
        </span>
        <div class="min-w-0 flex-1">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.downloads")}</div>
          <div class="text-[12px] text-[var(--text-muted)] numeric">
            {downloadedCount === 0 && downloadsBytes === 0
              ? t("settings.downloads_empty")
              : `${downloadsMb} MB · ${downloadsSongLabel}`}
          </div>
        </div>
      </div>
      <button
        type="button"
        class="pill-btn hover:!bg-red-500/20 hover:!border-red-500/40 hover:!text-red-400 shrink-0"
        disabled={downloadsBytes === 0 && downloadedCount === 0}
        onclick={() => void onClearDownloads()}
      >
        <Trash2 size={13} />
        {t("settings.clear")}
      </button>
    </div>

    <div class="p-4 flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <History size={16} />
        </span>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.search_history")}</div>
          <div class="text-[12px] text-[var(--text-muted)] numeric">
            {player.recentSearches.length === 1
              ? t("settings.search_history_one")
              : t("settings.search_history_many", { count: player.recentSearches.length })}
          </div>
        </div>
      </div>
      <button
        type="button"
        class="pill-btn shrink-0"
        disabled={player.recentSearches.length === 0 && player.searchHistory.length === 0}
        onclick={() => player.clearSearchHistory()}
      >
        <Trash2 size={13} />
        {t("settings.clear")}
      </button>
    </div>

    <div class="p-3.5 sm:p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0 flex-1">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <FolderArchive size={16} />
        </span>
        <div class="min-w-0 flex-1">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.backup")}</div>
          <div class="text-[12px] text-[var(--text-muted)]">{t("settings.backup_sub")}</div>
        </div>
      </div>
      <div class="flex items-center gap-2 w-full sm:w-auto shrink-0">
        <button type="button" class="pill-btn flex-1 sm:flex-none justify-center" onclick={exportLibrary}>
          <Download size={13} />
          {t("settings.export")}
        </button>
        <button type="button" class="pill-btn flex-1 sm:flex-none justify-center" onclick={() => fileInputEl?.click()}>
          <Upload size={13} />
          {t("settings.import")}
        </button>
        <input
          bind:this={fileInputEl}
          type="file"
          accept=".json,application/json"
          class="hidden"
          onchange={(e) => void handleImportFile(e)}
        />
      </div>
    </div>
  </div>
</section>
