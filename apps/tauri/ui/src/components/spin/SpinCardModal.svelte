<script lang="ts">
  import { getCardMood, type CardMoodId } from "../../lib/cardMoods";
  import { t } from "../../lib/i18n.svelte";
  import { type LyricsCardThemeId } from "../../lib/lyricsCard";
  import {
    renderSpinCard,
    spinCardFilename,
    type SpinCardAspect,
    type SpinCardParticipant,
  } from "../../lib/spinCard";
  import { player } from "../../lib/stores/player.svelte";
  import ShareCardModal from "../ui/ShareCardModal.svelte";

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  let { open, onClose }: Props = $props();

  const ASPECTS: { id: SpinCardAspect; label: string }[] = [
    { id: "story", label: "9:16" },
    { id: "portrait", label: "4:5" },
    { id: "square", label: "1:1" },
  ];

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let theme = $state<LyricsCardThemeId>("cover");
  let aspect = $state<SpinCardAspect>("portrait");
  let mood = $state<CardMoodId>("none");

  let coverThumbUrl = $derived(
    player.currentTrack
      ? (player.trackCoverUrl(player.currentTrack, false) ?? player.currentTrack.cover_url ?? null)
      : null,
  );

  function formatNamesList(names: string[]): string {
    const clean = names.map((n) => n.trim()).filter(Boolean);
    if (clean.length === 0) return "";
    if (clean.length === 1) return clean[0];
    if (clean.length === 2) return `${clean[0]} ${t("spin.card_and")} ${clean[1]}`;
    if (clean.length === 3) return `${clean[0]}, ${clean[1]} ${t("spin.card_and")} ${clean[2]}`;
    return `${clean[0]}, ${clean[1]} ${t("spin.card_and")} ${t("spin.card_more", { count: clean.length - 2 })}`;
  }

  let rawParticipants = $derived.by(() => {
    if (player.isSpinGuest) {
      return player.spinRemoteConn.participants;
    }
    if (player.spinStatus.remote_role === "host") {
      return player.spinHostParticipants.length > 0
        ? player.spinHostParticipants
        : player.spinStatus.remote_participants;
    }
    return [];
  });

  let cardSession = $derived.by(() => {
    const myName = player.spinDisplayName.trim();
    const myNorm = myName.toLowerCase();
    const isHost = player.spinStatus.remote_role === "host";
    const isGuest = player.isSpinGuest;
    const isLocal = player.spinStatus.local_active && player.spinStatus.remote_role === "idle";

    const mapped: SpinCardParticipant[] = rawParticipants.map((p) => ({
      id: p.id,
      name: p.name,
      avatar: p.avatar ?? null,
      isHost: Boolean(p.is_host),
    }));

    if (isHost || isGuest) {
      let others = isHost
        ? mapped.filter((p) => !p.isHost)
        : mapped.filter((p) => p.isHost || !myNorm || p.name.trim().toLowerCase() !== myNorm);
      if (isGuest && others.length === 0) {
        others = mapped.filter((p) => p.isHost);
      }

      if (others.length > 0) {
        const displayList =
          mapped.length > 0
            ? mapped
            : [
                {
                  id: "self",
                  name: myName || "Gyro",
                  avatar: player.spinAvatar,
                  isHost,
                },
                ...others,
              ];
        return {
          eyebrow: t("spin.card_listening_with"),
          participantsLabel: formatNamesList(others.map((p) => p.name)),
          participants: displayList,
          extraCount: 0,
        };
      }

      const selfEntry: SpinCardParticipant = mapped[0] ?? {
        id: "self",
        name: myName || (isHost ? "Host" : "Gyro"),
        avatar: player.spinAvatar,
        isHost,
      };
      return {
        eyebrow: t("spin.card_solo_session"),
        participantsLabel: selfEntry.name,
        participants: [selfEntry],
        extraCount: 0,
      };
    }

    if (isLocal) {
      const guests = Math.max(0, player.spinStatus.guest_count);
      const selfEntry: SpinCardParticipant = {
        id: "local-host",
        name: myName || "Gyro",
        avatar: player.spinAvatar,
        isHost: true,
      };
      if (guests > 0) {
        return {
          eyebrow: t("spin.card_jukebox_with"),
          participantsLabel:
            guests === 1 ? t("spin.card_jukebox_one") : t("spin.card_jukebox_many", { count: guests }),
          participants: [selfEntry],
          extraCount: guests,
        };
      }
      return {
        eyebrow: t("spin.card_solo_session"),
        participantsLabel: selfEntry.name,
        participants: [selfEntry],
        extraCount: 0,
      };
    }

    return {
      eyebrow: t("spin.card_solo_session"),
      participantsLabel: myName || "Gyro",
      participants: [
        {
          id: "self",
          name: myName || "Gyro",
          avatar: player.spinAvatar,
          isHost: false,
        },
      ],
      extraCount: 0,
    };
  });

  $effect(() => {
    if (!open || !canvasEl || !player.currentTrack) return;
    const track = player.currentTrack;
    const coverUrl = player.trackCoverUrl(track, true) ?? track.cover_url ?? null;
    const session = cardSession;
    void renderSpinCard(canvasEl, {
      title: track.title,
      artist: track.artist,
      coverUrl,
      ambientRgb: player.ambientRgb,
      theme,
      aspect,
      eyebrow: session.eyebrow,
      participantsLabel: session.participantsLabel,
      participants: session.participants,
      extraCount: session.extraCount,
      liveBadge: t("spin.card_live_badge"),
      footerTag: t("spin.card_footer"),
      mood,
      moodLabel: mood !== "none" ? t(getCardMood(mood).labelKey) : undefined,
    });
  });

  function shareTextSummary(): string {
    const track = player.currentTrack;
    return `${cardSession.eyebrow} ${cardSession.participantsLabel} — ${track?.title ?? ""} · ${track?.artist ?? ""}`;
  }
</script>

<ShareCardModal
  {open}
  title={t("spin.card_title")}
  aspects={ASPECTS}
  bind:aspect
  bind:theme
  bind:mood
  bind:canvasEl
  canvasClass={aspect === "story"
    ? "max-h-[min(56dvh,460px)] md:max-h-[min(70dvh,560px)] w-auto max-w-full aspect-[9/16]"
    : aspect === "portrait"
      ? "max-h-[min(54dvh,440px)] md:max-h-[min(70dvh,560px)] w-auto max-w-full aspect-[4/5]"
      : "max-h-[min(52dvh,400px)] md:max-h-[min(66dvh,480px)] w-auto max-w-full aspect-square"}
  {coverThumbUrl}
  ambientRgb={player.ambientRgb}
  getFilename={() => spinCardFilename(player.currentTrack?.title ?? "spin")}
  getShareTitle={() => player.currentTrack?.title ?? "Gyro"}
  getShareText={shareTextSummary}
  savedMessage={t("spin.card_saved")}
  copiedMessage={t("spin.card_copied")}
  {onClose}
/>
