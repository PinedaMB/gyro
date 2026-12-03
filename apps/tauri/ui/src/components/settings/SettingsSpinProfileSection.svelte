<script module lang="ts">
  let handledFocusSeq = 0;
</script>

<script lang="ts">
  import { Camera, Check, Radio, Save, Trash2, User } from "lucide-svelte";
  import { onDestroy } from "svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinAvatar from "../spin/SpinAvatar.svelte";
  import SpinAvatarCropModal from "../spin/SpinAvatarCropModal.svelte";
  import SectionCard from "../ui/SectionCard.svelte";
  import SettingRow from "../ui/SettingRow.svelte";

  let fileInputEl = $state<HTMLInputElement | null>(null);
  let sectionEl = $state<HTMLElement | null>(null);
  let nameInputEl = $state<HTMLInputElement | null>(null);
  let pendingCropFile = $state<File | null>(null);
  let cropOpen = $state(false);
  let draftName = $state(player.spinDisplayName);
  let draftAvatar = $state<string | null>(player.spinAvatar);
  let lastStoreName = player.spinDisplayName;
  let lastStoreAvatar = player.spinAvatar;
  let justSaved = $state(false);
  let savedTimer: number | undefined;

  let isDirty = $derived(
    draftName.trim().slice(0, 28) !== player.spinDisplayName.trim() ||
      draftAvatar !== player.spinAvatar,
  );
  let hasProfileIdentity = $derived(
    Boolean(draftAvatar) || draftName.trim().length > 0,
  );

  $effect(() => {
    const storeName = player.spinDisplayName;
    const storeAvatar = player.spinAvatar;
    if (storeName !== lastStoreName) {
      lastStoreName = storeName;
      draftName = storeName;
    }
    if (storeAvatar !== lastStoreAvatar) {
      lastStoreAvatar = storeAvatar;
      draftAvatar = storeAvatar;
    }
  });

  onDestroy(() => {
    window.clearTimeout(savedTimer);
  });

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

  function handleAvatarSelect(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    pendingCropFile = file;
    cropOpen = true;
  }

  function saveProfile() {
    if (!isDirty) return;
    player.setSpinProfile(draftName, draftAvatar);
    lastStoreName = player.spinDisplayName;
    lastStoreAvatar = player.spinAvatar;
    draftName = player.spinDisplayName;
    draftAvatar = player.spinAvatar;
    nameInputEl?.blur();
    player.showToast(t("settings.spin_profile_saved"));
    justSaved = true;
    window.clearTimeout(savedTimer);
    savedTimer = window.setTimeout(() => {
      justSaved = false;
    }, 2000);
  }
</script>

<SectionCard bind:rootEl={sectionEl} title={t("settings.spin_profile")} overflowHidden={false}>
  {#snippet icon()}
    <Radio size={12} />
  {/snippet}

  <div class="p-3.5 sm:p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
    <div class="flex items-center gap-3.5 min-w-0">
      {#if hasProfileIdentity}
        <SpinAvatar
          src={draftAvatar}
          name={draftName || "?"}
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
        onclick={() => fileInputEl?.click()}
      >
        <Camera size={13} />
        {t("settings.spin_avatar_change")}
      </button>
      {#if draftAvatar}
        <button
          type="button"
          class="pill-btn hover:!bg-red-500/20 hover:!border-red-500/40 hover:!text-red-400"
          onclick={() => (draftAvatar = null)}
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
        onchange={handleAvatarSelect}
      />
    </div>
  </div>

  <SettingRow
    title={t("spin.display_name")}
    titleFor="settings-spin-display-name"
    stackOnMobile={true}
  >
    {#snippet icon()}
      <User size={16} />
    {/snippet}
    {#snippet control()}
      <input
        bind:this={nameInputEl}
        id="settings-spin-display-name"
        type="text"
        maxlength={28}
        enterkeyhint="done"
        value={draftName}
        placeholder={t("spin.display_name_placeholder")}
        class="w-full sm:w-56 px-3 py-2 rounded-xl bg-[var(--bg)]/65 border border-[var(--border)] focus:border-[var(--accent-border)] text-[13px] font-semibold text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]/60 transition-colors"
        oninput={(e) => (draftName = (e.currentTarget as HTMLInputElement).value.slice(0, 28))}
        onkeydown={(e) => {
          if (e.key === "Enter" && isDirty) {
            e.preventDefault();
            saveProfile();
          }
        }}
      />
    {/snippet}
  </SettingRow>

  <div class="px-3.5 sm:px-4 py-3 flex items-center justify-between gap-3">
    <span class="text-[12px] text-[var(--text-muted)]" role="status" aria-live="polite">
      {#if isDirty}
        {t("settings.spin_profile_unsaved")}
      {:else if justSaved}
        <span class="inline-flex items-center gap-1 text-[var(--accent-bright)] font-semibold">
          <Check size={13} aria-hidden="true" />
          {t("settings.spin_profile_saved")}
        </span>
      {/if}
    </span>
    <button
      type="button"
      class="pill-btn primary shrink-0 disabled:opacity-45 disabled:cursor-not-allowed"
      disabled={!isDirty}
      onclick={saveProfile}
    >
      <Save size={13} aria-hidden="true" />
      <span>{t("settings.spin_profile_save")}</span>
    </button>
  </div>
</SectionCard>

<SpinAvatarCropModal
  open={cropOpen}
  file={pendingCropFile}
  onClose={() => {
    cropOpen = false;
    pendingCropFile = null;
  }}
  onApply={(dataUrl) => (draftAvatar = dataUrl)}
/>
