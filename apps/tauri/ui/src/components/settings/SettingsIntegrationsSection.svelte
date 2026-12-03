<script lang="ts">
  import { CheckCircle2, Disc3, Gamepad2, Loader2, Plug, Radio } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SectionCard from "../ui/SectionCard.svelte";
  import SettingRow from "../ui/SettingRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";

  let verifyingLb = $state(false);
  let lbVerifiedUser = $state<string | null>(null);
  let lbVerifyError = $state<string | null>(null);

  async function verifyListenBrainz() {
    if (verifyingLb || !isTauriRuntime()) return;
    verifyingLb = true;
    lbVerifiedUser = null;
    lbVerifyError = null;
    try {
      const user = await api.validateListenBrainzToken(player.integrations.listenBrainzToken);
      lbVerifiedUser = user;
      player.showToast(t("settings.lb_verified", { user }));
    } catch (err) {
      lbVerifyError = String(err);
    } finally {
      verifyingLb = false;
    }
  }
</script>

<SectionCard title={t("settings.integrations")}>
  {#snippet icon()}
    <Plug size={12} />
  {/snippet}

  {#if !device.isAndroid}
    <SettingRow
      title={t("settings.discord_rpc")}
      subtitle={t("settings.discord_rpc_sub")}
      titleFor="settings-discord-rpc"
    >
      {#snippet icon()}
        <Gamepad2 size={16} />
      {/snippet}
      {#snippet control()}
        <ToggleSwitch
          id="settings-discord-rpc"
          checked={player.integrations.discordRpcEnabled}
          ariaLabel={t("settings.discord_rpc")}
          onchange={(next) => player.updateIntegrations({ discordRpcEnabled: next })}
        />
      {/snippet}
      {#snippet extra()}
        {#if player.integrations.discordRpcEnabled}
          <div class="sm:pl-12 space-y-1.5">
            <input
              type="text"
              inputmode="numeric"
              value={player.integrations.discordClientId}
              placeholder={t("settings.discord_client_id_ph")}
              aria-label={t("settings.discord_client_id_ph")}
              class="w-full px-3 py-2 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] focus:border-[var(--accent-border)] text-[12.5px] text-[var(--text)] outline-none numeric"
              oninput={(e) =>
                player.updateIntegrations({
                  discordClientId: (e.currentTarget as HTMLInputElement).value,
                })}
            />
            <p class="text-[11.5px] text-[var(--text-muted)]">{t("settings.discord_client_id_hint")}</p>
          </div>
        {/if}
      {/snippet}
    </SettingRow>
  {/if}

  <SettingRow
    title={t("settings.listenbrainz")}
    subtitle={t("settings.listenbrainz_sub")}
    titleFor="settings-listenbrainz"
  >
    {#snippet icon()}
      <Radio size={16} />
    {/snippet}
    {#snippet control()}
      <ToggleSwitch
        id="settings-listenbrainz"
        checked={player.integrations.listenBrainzEnabled}
        ariaLabel={t("settings.listenbrainz")}
        onchange={(next) => player.updateIntegrations({ listenBrainzEnabled: next })}
      />
    {/snippet}
    {#snippet extra()}
      {#if player.integrations.listenBrainzEnabled}
        <div class="sm:pl-12 space-y-2">
          <div class="flex gap-2">
            <input
              type="password"
              value={player.integrations.listenBrainzToken}
              placeholder={t("settings.lb_token_ph")}
              aria-label={t("settings.lb_token_ph")}
              class="flex-1 min-w-0 px-3 py-2 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] focus:border-[var(--accent-border)] text-[12.5px] text-[var(--text)] outline-none"
              oninput={(e) => {
                lbVerifiedUser = null;
                lbVerifyError = null;
                player.updateIntegrations({
                  listenBrainzToken: (e.currentTarget as HTMLInputElement).value,
                });
              }}
            />
            <button
              type="button"
              class="pill-btn shrink-0"
              disabled={!player.integrations.listenBrainzToken.trim() || verifyingLb}
              onclick={() => void verifyListenBrainz()}
            >
              {#if verifyingLb}
                <Loader2 size={13} class="animate-spin" />
              {:else if lbVerifiedUser}
                <CheckCircle2 size={13} class="text-[var(--accent-bright)]" />
              {/if}
              {t("settings.verify")}
            </button>
          </div>
          {#if lbVerifiedUser}
            <p class="text-[11.5px] font-semibold text-[var(--accent-bright)]">
              {t("settings.lb_verified", { user: lbVerifiedUser })}
            </p>
          {:else if lbVerifyError}
            <p class="text-[11.5px] text-[var(--danger-text)]">{lbVerifyError}</p>
          {/if}
        </div>
      {/if}
    {/snippet}
  </SettingRow>

  <SettingRow
    title={t("settings.lastfm")}
    subtitle={t("settings.lastfm_sub")}
    titleFor="settings-lastfm"
  >
    {#snippet icon()}
      <Disc3 size={16} />
    {/snippet}
    {#snippet control()}
      <ToggleSwitch
        id="settings-lastfm"
        checked={player.integrations.lastFmEnabled}
        ariaLabel={t("settings.lastfm")}
        onchange={(next) => player.updateIntegrations({ lastFmEnabled: next })}
      />
    {/snippet}
    {#snippet extra()}
      {#if player.integrations.lastFmEnabled}
        <div class="sm:pl-12 grid grid-cols-1 sm:grid-cols-3 gap-2">
          <input
            type="password"
            value={player.integrations.lastFmApiKey}
            placeholder="API Key"
            aria-label="API Key"
            class="px-3 py-2 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] focus:border-[var(--accent-border)] text-[12.5px] text-[var(--text)] outline-none"
            oninput={(e) =>
              player.updateIntegrations({
                lastFmApiKey: (e.currentTarget as HTMLInputElement).value,
              })}
          />
          <input
            type="password"
            value={player.integrations.lastFmApiSecret}
            placeholder="API Secret"
            aria-label="API Secret"
            class="px-3 py-2 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] focus:border-[var(--accent-border)] text-[12.5px] text-[var(--text)] outline-none"
            oninput={(e) =>
              player.updateIntegrations({
                lastFmApiSecret: (e.currentTarget as HTMLInputElement).value,
              })}
          />
          <input
            type="password"
            value={player.integrations.lastFmSessionKey}
            placeholder="Session Key"
            aria-label="Session Key"
            class="px-3 py-2 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] focus:border-[var(--accent-border)] text-[12.5px] text-[var(--text)] outline-none"
            oninput={(e) =>
              player.updateIntegrations({
                lastFmSessionKey: (e.currentTarget as HTMLInputElement).value,
              })}
          />
        </div>
      {/if}
    {/snippet}
  </SettingRow>
</SectionCard>
