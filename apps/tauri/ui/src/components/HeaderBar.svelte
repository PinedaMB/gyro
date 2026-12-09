<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onDestroy } from "svelte";
  import { isTauriRuntime } from "../lib/api";
  import { device } from "../lib/stores/device.svelte";
  import { player } from "../lib/stores/player.svelte";
  import HeaderActions from "./header/HeaderActions.svelte";
  import HeaderBrand from "./header/HeaderBrand.svelte";
  import HeaderSearch from "./header/HeaderSearch.svelte";

  const isDesktopTauri = isTauriRuntime() && !device.isAndroid;
  const DRAG_THRESHOLD_PX = 4;

  let cancelPendingDrag: (() => void) | null = null;

  let hideOnMobile = $derived(
    !isDesktopTauri &&
      (player.activeView.kind === "album" ||
        player.activeView.kind === "artist" ||
        player.activeView.kind === "search" ||
        (player.activeView.kind === "collection" && Boolean(player.activeView.sub))),
  );

  function isInteractiveTarget(target: EventTarget | null): boolean {
    if (!(target instanceof Element)) return false;
    return Boolean(
      target.closest(
        "button, input, a, select, textarea, [role='button'], [role='listbox'], [role='option'], [data-no-drag]",
      ),
    );
  }

  function clearPendingDrag() {
    cancelPendingDrag?.();
    cancelPendingDrag = null;
  }

  function handleHeaderPointerDown(e: PointerEvent) {
    if (!isDesktopTauri || e.button !== 0 || isInteractiveTarget(e.target)) return;
    clearPendingDrag();

    const startX = e.clientX;
    const startY = e.clientY;
    const pointerId = e.pointerId;

    const onPointerMove = (moveEvent: PointerEvent) => {
      if (moveEvent.pointerId !== pointerId) return;
      if ((moveEvent.buttons & 1) === 0) {
        clearPendingDrag();
        return;
      }
      if (Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) < DRAG_THRESHOLD_PX) {
        return;
      }
      clearPendingDrag();
      void getCurrentWindow().startDragging().catch(() => {});
    };

    const onPointerEnd = (endEvent: PointerEvent) => {
      if (endEvent.pointerId !== pointerId) return;
      clearPendingDrag();
    };

    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerEnd);
    window.addEventListener("pointercancel", onPointerEnd);

    cancelPendingDrag = () => {
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerEnd);
      window.removeEventListener("pointercancel", onPointerEnd);
    };
  }

  function handleHeaderDoubleClick(e: MouseEvent) {
    if (!isDesktopTauri || e.button !== 0 || isInteractiveTarget(e.target)) return;
    clearPendingDrag();
    void getCurrentWindow().toggleMaximize().catch(() => {});
  }

  onDestroy(clearPendingDrag);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<header
  onpointerdown={handleHeaderPointerDown}
  ondblclick={handleHeaderDoubleClick}
  class="{hideOnMobile ?'hidden md:grid':'flex md:grid'} fixed inset-x-0 top-0 md:relative md:inset-auto min-h-[calc(3.5rem+var(--safe-top))] md:min-h-0 md:h-14 pt-[calc(0.5rem+var(--safe-top))] pb-2 md:py-0 shrink-0 z-30 justify-between md:grid-cols-[minmax(max-content,1fr)_minmax(0,500px)_minmax(max-content,1fr)] items-center gap-2.5 md:gap-3 px-3.5 md:px-4 bg-transparent md:bg-[var(--bg)]/88 md:backdrop-blur-md md:border-b md:border-[var(--border-hairline)] select-none"
>
  <div
    aria-hidden="true"
    class="md:hidden pointer-events-none absolute inset-x-0 top-0 -bottom-6 -z-10"
    style="background: linear-gradient(to bottom, color-mix(in srgb, var(--bg) 78%, transparent) 0%, color-mix(in srgb, var(--bg) 42%, transparent) 58%, transparent 100%); backdrop-filter: blur(14px); -webkit-backdrop-filter: blur(14px); -webkit-mask-image: linear-gradient(to bottom, #000 0%, #000 62%, transparent 100%); mask-image: linear-gradient(to bottom, #000 0%, #000 62%, transparent 100%);"
  ></div>
  <HeaderBrand />
  <div class="hidden md:block flex-1 min-w-0 md:w-full" data-no-drag>
    <HeaderSearch />
  </div>
  <HeaderActions />
</header>
