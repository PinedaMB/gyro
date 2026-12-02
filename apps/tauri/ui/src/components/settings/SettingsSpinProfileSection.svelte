<script module lang="ts">
  let handledFocusSeq = 0;
</script>

<script lang="ts">
  import { Camera, Radio, Trash2, User } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinAvatar from "../spin/SpinAvatar.svelte";

  let fileInputEl = $state<HTMLInputElement | null>(null);
  let sectionEl = $state<HTMLElement | null>(null);
  let nameInputEl = $state<HTMLInputElement | null>(null);
  let processing = $state(false);
  let hasProfileIdentity = $derived(
    Boolean(player.spinAvatar) || player.spinDisplayName.trim().length > 0,
  );

  $effect(() => {
    const seq = player.spinProfileFocusSeq;
    if (seq > 0 && seq !== handledFocusSeq) {
      handledFocusSeq = seq;
      window.requestAnimationFrame(() => {
        sectionEl?.scrollIntoView({ behavior: "smooth", block: "center" });
        nameInputEl?.focus();
      });
    }
  });

  async function processAvatarFile(file: File): Promise<string> {
    const imgUrl = URL.createObjectURL(file);
    try {
      const img = await new Promise<HTMLImageElement>((resolve, reject) => {
        const el = new Image();
        el.onload = () => resolve(el);
        el.onerror = () => reject(new Error("decode failed"));
        el.src = imgUrl;
      });
      const size = 96;
      const canvas = document.createElement("canvas");
      canvas.width = size;
      canvas.height = size;
      const ctx = canvas.getContext("2d");
      if (!ctx) throw new Error("canvas unavailable");

      const side = Math.min(img.naturalWidth || img.width, img.naturalHeight || img.height);
      const sx = Math.max(0, ((img.naturalWidth || img.width) - side) / 2);
      const sy = Math.max(0, ((img.naturalHeight || img.height) - side) / 2);
      ctx.drawImage(img, sx, sy, side, side, 0, 0, size, size);

      const candidates: Array<[string, number]> = [
        ["image/webp", 0.8],
        ["image/webp", 0.64],
        ["image/jpeg", 0.78],
        ["image/jpeg", 0.62],
      ];
      for (const [mime, quality] of candidates) {
        const dataUrl = canvas.toDataURL(mime, quality);
        if (
          (dataUrl.startsWith("data:image/webp;base64,") ||
            dataUrl.startsWith("data:image/jpeg;base64,")) &&
          dataUrl.length <= 22000
        ) {
          return dataUrl;
        }
      }
      throw new Error("avatar too large");
    } finally {
      URL.revokeObjectURL(imgUrl);
    }
  }

  async function handleAvatarSelect(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file || processing) return;
    processing = true;
    try {
      const dataUrl = await processAvatarFile(file);
      player.setSpinAvatar(dataUrl);
    } catch {
      player.showToast(t("settings.spin_avatar_error"));
    } finally {
      processing = false;
    }
  }
</script>

<section bind:this={sectionEl} class="space-y-2.5">
  <h2 class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1">
    <Radio size={12} class="text-[var(--accent-bright)]" />
    {t("settings.spin_profile")}
  </h2>

  <div
    class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)]"
    style="box-shadow: var(--card-shadow);"
  >
    <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div class="flex items-center gap-3.5 min-w-0">
        {#if hasProfileIdentity}
          <SpinAvatar
            src={player.spinAvatar}
            name={player.spinDisplayName || "?"}
            size="lg"
          />
        {:else}
          <span class="w-14 h-14 rounded-full border border-dashed border-[var(--border-strong)] bg-[var(--bg)]/60 text-[var(--text-muted)] inline-flex items-center justify-center shrink-0">
            <User size={22} />
          </span>
        {/if}
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.spin_profile")}</div>
          <div class="text-[12px] text-[var(--text-muted)] leading-snug">
            {t("settings.spin_profile_sub")}
          </div>
          <div class="text-[11px] text-[var(--text-muted)]/75 mt-0.5">
            {t("settings.spin_avatar_hint")}
          </div>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <button
          type="button"
          class="pill-btn"
          disabled={processing}
          onclick={() => fileInputEl?.click()}
        >
          <Camera size={13} />
          {t("settings.spin_avatar_change")}
        </button>
        {#if player.spinAvatar}
          <button
            type="button"
            class="pill-btn hover:!bg-red-500/20 hover:!border-red-500/40 hover:!text-red-400"
            onclick={() => player.setSpinAvatar(null)}
          >
            <Trash2 size={13} />
            {t("settings.spin_avatar_remove")}
          </button>
        {/if}
        <input
          bind:this={fileInputEl}
          type="file"
          accept="image/*"
          class="hidden"
          onchange={(e) => void handleAvatarSelect(e)}
        />
      </div>
    </div>

    <div class="p-3.5 sm:p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <User size={16} />
        </span>
        <label for="settings-spin-display-name" class="text-[14px] font-semibold leading-snug">
          {t("spin.display_name")}
        </label>
      </div>
      <input
        bind:this={nameInputEl}
        id="settings-spin-display-name"
        type="text"
        maxlength={28}
        value={player.spinDisplayName}
        placeholder={t("spin.display_name_placeholder")}
        class="w-full sm:w-56 px-3 py-2 rounded-xl bg-[var(--bg)]/65 border border-[var(--border)] focus:border-[var(--accent-border)] text-[13px] font-semibold text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]/60 transition-colors"
        oninput={(e) => player.setSpinDisplayName((e.currentTarget as HTMLInputElement).value)}
      />
    </div>
  </div>
</section>
