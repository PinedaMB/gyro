<script lang="ts">
  import {
    ClipboardPaste,
    Clock,
    Lock,
    LogIn,
    LogOut,
    Pencil,
    Radio,
    RefreshCw,
    Search,
    SlidersHorizontal,
    Unlock,
    User,
    UserX,
    Users,
    X,
  } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinAvatar from "./SpinAvatar.svelte";
  import SpinQrCard from "./SpinQrCard.svelte";

  let joinCode = $state("");
  let participantQuery = $state("");
  let busy = $state(false);

  let isHost = $derived(player.spinStatus.remote_role === "host");
  let isGuest = $derived(player.spinStatus.remote_role === "guest");
  let hasProfile = $derived(player.spinDisplayName.trim().length > 0);

  let hostParticipants = $derived(
    player.spinHostParticipants.length > 0
      ? player.spinHostParticipants
      : player.spinStatus.remote_participants,
  );

  let normParticipantQuery = $derived(participantQuery.trim().toLowerCase());
  let filteredHostParticipants = $derived(
    normParticipantQuery
      ? hostParticipants.filter((p) => p.name.toLowerCase().includes(normParticipantQuery))
      : hostParticipants,
  );
  let filteredGuestParticipants = $derived(
    normParticipantQuery
      ? player.spinRemoteConn.participants.filter((p) =>
          p.name.toLowerCase().includes(normParticipantQuery),
        )
      : player.spinRemoteConn.participants,
  );

  // Refresh remote status periodically while modal is open and hosting
  $effect(() => {
    if (!player.spinOpen || !isHost || !isTauriRuntime()) return;
    const timer = window.setInterval(() => {
      void api
        .spinStatus()
        .then((st) => {
          player.spinStatus = st;
          if (st.remote_participants) {
            player.spinHostParticipants = st.remote_participants;
          }
        })
        .catch(() => {});
    }, 3000);
    return () => window.clearInterval(timer);
  });

  async function toggleRemoteHost() {
    if (!isTauriRuntime() || busy) return;
    busy = true;
    try {
      if (!isHost) {
        player.spinStatus = await api.spinStartRemoteHost(
          player.spinDisplayName,
          player.spinAvatar,
        );
        player.spinHostParticipants = player.spinStatus.remote_participants ?? [];
        if (player.spinStatus.remote_role === "host") void player.syncSpinSnapshot();
      } else {
        await player.disconnectSpinRemote();
      }
    } catch (err) {
      player.showToast(String(err));
    } finally {
      busy = false;
    }
  }

  async function toggleAllowControls() {
    if (!isTauriRuntime()) return;
    try {
      player.spinStatus = await api.spinSetAllowControls(!player.spinStatus.allow_controls);
    } catch (err) {
      player.showToast(String(err));
    }
  }

  async function handleJoin(codeOverride?: string) {
    if (!isTauriRuntime() || busy) return;
    const codeToUse = (codeOverride ?? joinCode).trim();
    busy = true;
    try {
      if (isGuest && !codeOverride) {
        await player.disconnectSpinRemote();
      } else if (codeToUse) {
        await player.joinSpinRemote(codeToUse);
        player.showToast(t("spin.connecting"));
      }
    } catch (err) {
      player.showToast(String(err));
    } finally {
      busy = false;
    }
  }

  async function pasteFromClipboard() {
    try {
      const text = await navigator.clipboard.readText();
      if (text?.trim()) {
        joinCode = text.trim();
      }
    } catch {
      player.showToast(t("spin.copy_failed"));
    }
  }

  function openProfileSettings() {
    player.openSpinProfileSettings();
  }

  let hostGuestCount = $derived(
    Math.max(
      player.spinStatus.remote_guest_count,
      hostParticipants.filter((p) => !p.is_host).length,
    ),
  );

  let hostGuestLabel = $derived(
    hostGuestCount === 1
      ? t("spin.remote_guest_one")
      : t("spin.remote_guests", { count: hostGuestCount }),
  );
</script>

<div class="space-y-3.5">
  <!-- Compact SPIN Profile card -->
  <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] px-3.5 py-2.5 flex items-center justify-between gap-3">
    {#if hasProfile}
      <div class="flex items-center gap-2.5 min-w-0">
        <SpinAvatar
          src={player.spinAvatar}
          name={player.spinDisplayName}
          size="sm"
        />
        <div class="min-w-0">
          <div class="text-[10.5px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            {t("settings.spin_profile")}
          </div>
          <div class="text-[13.5px] font-bold text-[var(--text)] truncate">
            {player.spinDisplayName.trim()}
          </div>
        </div>
      </div>
      <button
        type="button"
        class="pill-btn shrink-0 !py-1.5 !px-3 text-[12px]"
        onclick={openProfileSettings}
      >
        <Pencil size={12} />
        {t("spin.edit_profile")}
      </button>
    {:else}
      <div class="flex items-center gap-2.5 min-w-0">
        <span class="w-8 h-8 rounded-full border border-dashed border-[var(--border-strong)] bg-[var(--bg)]/60 text-[var(--text-muted)] inline-flex items-center justify-center shrink-0">
          <User size={15} />
        </span>
        <div class="min-w-0">
          <div class="text-[13px] font-bold text-[var(--text)] leading-snug">
            {t("spin.no_profile_title")}
          </div>
          <div class="text-[11.5px] text-[var(--text-muted)] leading-snug">
            {t("spin.no_profile_sub")}
          </div>
        </div>
      </div>
      <button
        type="button"
        class="pill-btn primary shrink-0 !py-1.5 !px-3 text-[12px]"
        onclick={openProfileSettings}
      >
        {t("spin.create_profile")}
      </button>
    {/if}
  </div>

  {#if isHost}
    <!-- HOSTING: 2-column horizontal layout (Controls + Participants left, QR right) -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5 items-stretch">
      <div class="space-y-3.5 flex flex-col">
        <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)]">
          <div class="p-3.5 flex items-center justify-between gap-3">
            <div class="flex items-center gap-3 min-w-0">
              <span class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center shrink-0 text-[var(--accent-bright)]">
                <Radio size={15} />
              </span>
              <div class="min-w-0">
                <div class="text-[13.5px] font-semibold leading-snug">{t("spin.host_enable")}</div>
                <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.host_enable_sub")}</div>
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={true}
              aria-label={t("spin.host_enable")}
              disabled={busy || player.spinStatus.local_active}
            title={player.spinStatus.local_active ? t("spin.tab_locked_local") : undefined}
              class="relative w-11 h-6 rounded-full transition-colors shrink-0 disabled:opacity-50 bg-[var(--accent)]"
              onclick={() => void toggleRemoteHost()}
            >
              <span class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform translate-x-5"></span>
            </button>
          </div>

          <div class="p-3.5 flex items-center justify-between gap-3">
            <div class="flex items-center gap-3 min-w-0">
              <span class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--text-muted)] shrink-0">
                <SlidersHorizontal size={15} />
              </span>
              <div class="min-w-0">
                <div class="text-[13.5px] font-semibold leading-snug">{t("spin.allow_controls")}</div>
                <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.allow_controls_sub")}</div>
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={player.spinStatus.allow_controls}
              aria-label={t("spin.allow_controls")}
              class="relative w-11 h-6 rounded-full transition-colors shrink-0 {player.spinStatus.allow_controls
                ? 'bg-[var(--accent)]'
                : 'bg-[var(--control-track)]'}"
              onclick={() => void toggleAllowControls()}
            >
              <span
                class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {player.spinStatus.allow_controls
                  ? 'translate-x-5'
                  : ''}"
              ></span>
            </button>
          </div>

          <div class="px-3.5 py-2.5 flex items-center justify-between text-[12px] gap-2">
            <span class="text-[var(--text-muted)] font-medium">{t("spin.status")}</span>
            <span class="inline-flex items-center gap-1.5 font-semibold numeric text-[var(--accent-bright)]">
              <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)]"></span>
              {hostGuestLabel}
            </span>
          </div>
        </div>

        {#if hostParticipants.length > 0}
          <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-3.5 space-y-2.5 flex-1">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2 text-[11px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
                <Users size={12.5} />
                <span>{t("spin.participants", { count: hostParticipants.length })}</span>
              </div>
              {#if hostParticipants.length >= 6}
                <div class="flex items-center gap-1.5 px-2 py-1 rounded-lg bg-[var(--bg)]/60 border border-[var(--border)] w-36">
                  <Search size={11} class="text-[var(--text-muted)] shrink-0" />
                  <input
                    type="search"
                    bind:value={participantQuery}
                    placeholder={t("spin.filter_participants")}
                    aria-label={t("spin.filter_participants")}
                    class="w-full min-w-0 bg-transparent text-[11.5px] outline-none placeholder:text-[var(--text-muted)]/60"
                  />
                </div>
              {/if}
            </div>
            <div class="space-y-1.5 md:max-h-[216px] md:overflow-y-auto md:scroll-y md:pr-1">
              {#each filteredHostParticipants as person (person.id)}
                <div class="flex items-center justify-between gap-2.5 py-0.5">
                  <div class="flex items-center gap-2.5 min-w-0">
                    <SpinAvatar
                      src={person.avatar}
                      name={person.name}
                      size="sm"
                      isHost={Boolean(person.is_host)}
                    />
                    <span class="text-[13px] font-semibold truncate">{person.name}</span>
                    {#if person.is_host}
                      <span class="px-1.5 py-0.5 rounded-md text-[10px] font-bold bg-[var(--gold-soft)] text-[var(--gold-bright)] border border-[var(--gold-border)]/40 shrink-0">
                        {t("spin.host_badge")}
                      </span>
                    {/if}
                  </div>
                  {#if !person.is_host}
                    <button
                      type="button"
                      class="icon-btn !w-7 !h-7 text-[var(--text-muted)] hover:!text-red-400 shrink-0"
                      title={t("spin.kick_guest")}
                      aria-label={t("spin.kick_guest")}
                      onclick={() => void player.kickSpinGuest(person.id)}
                    >
                      <UserX size={14} />
                    </button>
                  {/if}
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      {#if player.spinStatus.remote_ticket}
        <SpinQrCard
          class="h-full"
          kicker={t("spin.active_invite")}
          qrSvg={player.spinStatus.remote_qr_svg}
          value={player.spinStatus.remote_ticket}
          shareUrl={`gyro://spin/${player.spinStatus.remote_ticket}`}
          copyToast={t("spin.invite_copied")}
        />
      {/if}
    </div>
  {:else if isGuest}
    <!-- GUEST: 2-column horizontal layout (Room state left, Participants right) -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5 items-stretch">
      <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-3.5 flex flex-col justify-between gap-3.5">
        <div class="flex items-center gap-3 min-w-0">
          <SpinAvatar
            src={player.spinRemoteConn.hostAvatar}
            name={player.spinRemoteConn.hostName || "Host"}
            size="md"
            isHost={true}
          />
          <div class="min-w-0">
            <div class="text-[14px] font-bold truncate">
              {#if player.spinRemoteConn.status === "connected"}
                {t("spin.connected_to", { host: player.spinRemoteConn.hostName || "Host" })}
              {:else if player.spinRemoteConn.status === "reconnecting"}
                {t("spin.reconnecting")}
              {:else}
                {t("spin.connecting")}
              {/if}
            </div>
            <div class="flex items-center gap-2 text-[12px] text-[var(--text-muted)] mt-0.5">
              <span class="inline-flex items-center gap-1">
                {#if player.spinRemoteConn.allowControls}
                  <Unlock size={11} class="text-[var(--accent-bright)]" />
                  {t("spin.controls_shared")}
                {:else}
                  <Lock size={11} />
                  {t("spin.controls_off")}
                {/if}
              </span>
              {#if player.spinRemoteConn.status === "connected" && player.spinRemoteConn.rttMs > 0}
                <span class="numeric">· {player.spinRemoteConn.rttMs} ms</span>
              {/if}
            </div>
          </div>
        </div>

        <div class="flex items-center gap-2 pt-1">
          {#if player.spinRemoteConn.status === "connected"}
            <button
              type="button"
              class="pill-btn flex-1 justify-center !py-2"
              onclick={() => void player.requestSpinResync()}
            >
              <RefreshCw size={13} />
              {t("spin.resync")}
            </button>
          {/if}
          <button
            type="button"
            class="pill-btn flex-1 justify-center !py-2 hover:!text-red-400 hover:!border-red-500/40"
            onclick={() => void player.disconnectSpinRemote()}
          >
            <LogOut size={13} />
            {t("spin.disconnect_btn")}
          </button>
        </div>
      </div>

      <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-3.5 space-y-2.5">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
            <Users size={12.5} />
            <span>{t("spin.participants", { count: player.spinRemoteConn.participants.length })}</span>
          </div>
          {#if player.spinRemoteConn.participants.length >= 6}
            <div class="flex items-center gap-1.5 px-2 py-1 rounded-lg bg-[var(--bg)]/60 border border-[var(--border)] w-36">
              <Search size={11} class="text-[var(--text-muted)] shrink-0" />
              <input
                type="search"
                bind:value={participantQuery}
                placeholder={t("spin.filter_participants")}
                aria-label={t("spin.filter_participants")}
                class="w-full min-w-0 bg-transparent text-[11.5px] outline-none placeholder:text-[var(--text-muted)]/60"
              />
            </div>
          {/if}
        </div>
        {#if player.spinRemoteConn.participants.length > 0}
          <div class="space-y-1.5 md:max-h-[256px] md:overflow-y-auto md:scroll-y md:pr-1">
            {#each filteredGuestParticipants as person (person.id)}
              <div class="flex items-center justify-between gap-2 py-0.5">
                <div class="flex items-center gap-2.5 min-w-0">
                  <SpinAvatar
                    src={person.avatar}
                    name={person.name}
                    size="sm"
                    isHost={Boolean(person.is_host)}
                  />
                  <span class="text-[13px] font-semibold truncate">{person.name}</span>
                </div>
                {#if person.is_host}
                  <span class="px-1.5 py-0.5 rounded-md text-[10px] font-bold bg-[var(--gold-soft)] text-[var(--gold-bright)] border border-[var(--gold-border)]/40 shrink-0">
                    {t("spin.host_badge")}
                  </span>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <p class="text-[12px] text-[var(--text-muted)] py-2">
            {t("spin.connecting")}
          </p>
        {/if}
      </div>
    </div>
  {:else}
    <!-- IDLE: 2-column horizontal layout (Host card left, Join room card right) -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5 items-stretch">
      <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] flex flex-col justify-between">
        <div class="p-3.5 flex items-center justify-between gap-3">
          <div class="flex items-center gap-3 min-w-0">
            <span class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center shrink-0 text-[var(--text-muted)]">
              <Radio size={15} />
            </span>
            <div class="min-w-0">
              <div class="text-[13.5px] font-semibold leading-snug">{t("spin.host_enable")}</div>
              <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.host_enable_sub")}</div>
            </div>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={false}
            aria-label={t("spin.host_enable")}
            disabled={busy || player.spinStatus.local_active}
            title={player.spinStatus.local_active ? t("spin.tab_locked_local") : undefined}
            class="relative w-11 h-6 rounded-full transition-colors shrink-0 disabled:opacity-50 bg-[var(--control-track)]"
            onclick={() => void toggleRemoteHost()}
          >
            <span class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform"></span>
          </button>
        </div>

        <div class="p-3.5 flex items-center justify-between gap-3">
          <div class="flex items-center gap-3 min-w-0">
            <span class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--text-muted)] shrink-0">
              <SlidersHorizontal size={15} />
            </span>
            <div class="min-w-0">
              <div class="text-[13.5px] font-semibold leading-snug">{t("spin.allow_controls")}</div>
              <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.allow_controls_sub")}</div>
            </div>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={player.spinStatus.allow_controls}
            aria-label={t("spin.allow_controls")}
            class="relative w-11 h-6 rounded-full transition-colors shrink-0 {player.spinStatus.allow_controls
              ? 'bg-[var(--accent)]'
              : 'bg-[var(--control-track)]'}"
            onclick={() => void toggleAllowControls()}
          >
            <span
              class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {player.spinStatus.allow_controls
                ? 'translate-x-5'
                : ''}"
            ></span>
          </button>
        </div>

        <div class="px-3.5 py-2.5 flex items-center justify-between text-[12px] gap-2">
          <span class="text-[var(--text-muted)] font-medium">{t("spin.status")}</span>
          <span class="font-semibold text-[var(--text-muted)]">{t("spin.status_inactive")}</span>
        </div>
      </div>

      <form
        class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-3.5 flex flex-col justify-between gap-3"
        onsubmit={(e) => {
          e.preventDefault();
          void handleJoin();
        }}
      >
        <div class="space-y-3">
          <div>
            <div class="text-[13.5px] font-semibold leading-snug">{t("spin.join_title")}</div>
            <p class="text-[12px] text-[var(--text-muted)] mt-0.5 leading-snug">{t("spin.join_sub")}</p>
          </div>

          <div class="flex items-center gap-1.5">
            <div class="flex-1 min-w-0 flex items-center rounded-xl bg-[var(--bg)]/65 border border-[var(--border)] focus-within:border-[var(--accent-border)] transition-colors pr-1">
              <input
                class="flex-1 min-w-0 px-3 py-2 bg-transparent text-[13px] placeholder:text-[var(--text-muted)]/65 outline-none"
                type="text"
                bind:value={joinCode}
                disabled={busy || player.spinStatus.local_active}
            title={player.spinStatus.local_active ? t("spin.tab_locked_local") : undefined}
                placeholder={t("spin.join_placeholder")}
              />
              <button
                type="button"
                class="icon-btn !w-7 !h-7 text-[var(--text-muted)] hover:text-[var(--text)] shrink-0"
                title={t("spin.paste_code")}
                aria-label={t("spin.paste_code")}
                onclick={() => void pasteFromClipboard()}
              >
                <ClipboardPaste size={14} />
              </button>
            </div>
            <button
              type="submit"
              class="pill-btn primary shrink-0 !px-4 !py-2"
              disabled={busy || player.spinStatus.local_active || !joinCode.trim()}
            >
              <LogIn size={14} />
              {t("spin.join_btn")}
            </button>
          </div>
        </div>

        {#if player.spinRecentRooms.length > 0}
          <div class="pt-2 border-t border-[var(--border)] space-y-1.5">
            <div class="flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
              <Clock size={11} />
              <span>{t("spin.recent_rooms")}</span>
            </div>
            <div class="space-y-1">
              {#each player.spinRecentRooms as room (room.code)}
                <div class="flex items-center justify-between gap-2 rounded-xl bg-[var(--bg)]/45 hover:bg-[var(--surface-hover)] px-2.5 py-1.5 transition-colors">
                  <button
                    type="button"
                    disabled={busy || player.spinStatus.local_active}
            title={player.spinStatus.local_active ? t("spin.tab_locked_local") : undefined}
                    class="flex items-center gap-2 min-w-0 flex-1 text-left"
                    onclick={() => void handleJoin(room.code)}
                  >
                    <SpinAvatar src={room.hostAvatar} name={room.hostName} size="xs" isHost={true} />
                    <span class="text-[12.5px] font-semibold truncate">{room.hostName}</span>
                  </button>
                  <button
                    type="button"
                    class="icon-btn !w-6 !h-6 text-[var(--text-muted)] hover:text-[var(--text)] shrink-0"
                    title={t("common.close")}
                    aria-label={t("common.close")}
                    onclick={() => player.removeRecentSpinRoom(room.code)}
                  >
                    <X size={12} />
                  </button>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </form>
    </div>
  {/if}
</div>
