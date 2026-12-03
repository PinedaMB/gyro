<script lang="ts">
  import { X } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, fly, scale } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { device } from "../lib/stores/device.svelte";

  interface Props {
    open: boolean;
    label: string;
    title?: string;
    closeLabel?: string;
    maxWidth?: number;
    mobileVariant?: "sheet" | "fullscreen" | "centered";
    scrollBody?: boolean;
    dialogClass?: string;
    onClose: () => void;
    headerActions?: Snippet;
    children: Snippet;
  }

  let {
    open,
    label,
    title,
    closeLabel = t("common.close"),
    maxWidth = 520,
    mobileVariant = "sheet",
    scrollBody = true,
    dialogClass = "",
    onClose,
    headerActions,
    children,
  }: Props = $props();

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let mobileDialogEl = $state<HTMLDivElement | null>(null);
  let previouslyFocused: HTMLElement | null = null;
  let wasMobileOpen = false;
  let pressedOutside = false;
  const headingId = $props.id();

  const supportsClosedBy =
    typeof HTMLDialogElement !== "undefined" && "closedBy" in HTMLDialogElement.prototype;

  $effect(() => {
    if (device.isMobile) return;
    const el = dialogEl;
    if (!el) return;
    if (open) {
      if (!el.open) {
        el.showModal();
      }
    } else if (el.open) {
      el.close();
    }
  });

  $effect(() => {
    if (!device.isMobile) return;
    if (open && !wasMobileOpen) {
      wasMobileOpen = true;
      previouslyFocused =
        typeof document !== "undefined" ? (document.activeElement as HTMLElement | null) : null;
      queueMicrotask(() => {
        if (mobileDialogEl && !mobileDialogEl.contains(document.activeElement)) {
          mobileDialogEl.focus({ preventScroll: true });
        }
      });
    } else if (!open && wasMobileOpen) {
      wasMobileOpen = false;
      const target = previouslyFocused;
      previouslyFocused = null;
      if (target?.isConnected) {
        queueMicrotask(() => target.focus({ preventScroll: true }));
      }
    }
  });

  function isPointerOutside(e: PointerEvent, el: HTMLDialogElement): boolean {
    const r = el.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  }

  function handlePointerDown(e: PointerEvent) {
    if (supportsClosedBy || !dialogEl) return;
    pressedOutside = isPointerOutside(e, dialogEl);
  }

  function handlePointerUp(e: PointerEvent) {
    if (supportsClosedBy || !dialogEl) return;
    if (pressedOutside && isPointerOutside(e, dialogEl)) {
      dialogEl.close();
    }
    pressedOutside = false;
  }

  function handleClose() {
    if (dialogEl) {
      dialogEl.returnValue = "";
    }
    if (open) {
      onClose();
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (device.isMobile && open && e.key === "Escape") {
      e.preventDefault();
      onClose();
    }
  }

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#snippet headerBar()}
  {#if title}
    <div class="shrink-0 flex items-center justify-between gap-3 px-5 py-3.5 border-b border-[var(--border)]">
      <h2 id={headingId} class="text-[16px] font-extrabold tracking-tight truncate">{title}</h2>
      <div class="flex items-center gap-2 shrink-0">
        {#if headerActions}
          {@render headerActions()}
        {/if}
        <button
          type="button"
          class="icon-btn"
          title={closeLabel}
          aria-label={closeLabel}
          onclick={onClose}
        >
          <X size={16} />
        </button>
      </div>
    </div>
  {/if}
{/snippet}

{#if device.isMobile}
  <div use:portal class="contents">
    {#if open}
      {#if mobileVariant === "fullscreen"}
        <div
          bind:this={mobileDialogEl}
          in:fly|global={{ y: 36, duration: 200, easing: cubicOut }}
          out:fly|global={{ y: 24, duration: 140, easing: cubicOut }}
          role="dialog"
          aria-modal="true"
          aria-labelledby={title ? headingId : undefined}
          aria-label={title ? undefined : label}
          tabindex="-1"
          class="fixed inset-0 z-[90] flex flex-col bg-[var(--bg)] text-[var(--text)] overflow-hidden outline-none {dialogClass}"
          style="padding-top: var(--safe-top); padding-bottom: var(--safe-bottom);"
        >
          {@render headerBar()}
          {#if scrollBody}
            <div class="flex-1 min-h-0 overflow-y-auto scroll-y overscroll-contain">
              {@render children()}
            </div>
          {:else}
            {@render children()}
          {/if}
        </div>
      {:else if mobileVariant === "centered"}
        <div
          transition:fade|global={{ duration: 180 }}
          class="fixed inset-0 z-[95] flex items-center justify-center p-5 bg-black/70 backdrop-blur-sm"
          role="presentation"
        >
          <button
            type="button"
            class="fixed inset-0 cursor-default"
            aria-label={closeLabel}
            onclick={onClose}
          ></button>

          <div
            bind:this={mobileDialogEl}
            transition:scale|global={{ start: 0.9, duration: 220, easing: cubicOut }}
            role="dialog"
            aria-modal="true"
            aria-labelledby={title ? headingId : undefined}
            aria-label={title ? undefined : label}
            tabindex="-1"
            class="relative z-10 w-full max-h-[calc(100dvh-40px)] flex flex-col overflow-hidden rounded-[18px] bg-[var(--bg-elevated)] text-[var(--text)] border border-[var(--border-strong)] [box-shadow:var(--shadow-modal)] outline-none {dialogClass}"
            style={`max-width: min(${maxWidth}px, calc(100vw - 32px));`}
          >
            {@render headerBar()}
            {#if scrollBody}
              <div class="flex-1 min-h-0 overflow-y-auto scroll-y overscroll-contain">
                {@render children()}
              </div>
            {:else}
              {@render children()}
            {/if}
          </div>
        </div>
      {:else}
        <div
          transition:fade|global={{ duration: 150 }}
          class="fixed inset-0 z-[90] bg-black/65"
          role="presentation"
          onclick={onClose}
        ></div>

        <div
          bind:this={mobileDialogEl}
          in:fly|global={{ y: 260, duration: 210, easing: cubicOut }}
          out:fly|global={{ y: 220, duration: 150, opacity: 1, easing: cubicOut }}
          role="dialog"
          aria-modal="true"
          aria-labelledby={title ? headingId : undefined}
          aria-label={title ? undefined : label}
          tabindex="-1"
          class="fixed inset-x-0 bottom-0 z-[91] max-h-[88dvh] flex flex-col overflow-hidden rounded-t-[26px] bg-[var(--bg-elevated)] text-[var(--text)] border-t border-[var(--border-strong)] [box-shadow:var(--shadow-sheet)] outline-none {dialogClass}"
        >
          <div class="shrink-0 flex justify-center pt-2.5 pb-1" aria-hidden="true">
            <div class="w-9 h-1 rounded-full bg-[var(--handle-pill)]"></div>
          </div>
          {@render headerBar()}
          {#if scrollBody}
            <div
              class="flex-1 min-h-0 overflow-y-auto scroll-y overscroll-contain"
              style="padding-bottom: calc(1.15rem + var(--safe-bottom));"
            >
              {@render children()}
            </div>
          {:else}
            {@render children()}
          {/if}
        </div>
      {/if}
    {/if}
  </div>
{:else}
  <dialog
    bind:this={dialogEl}
    aria-labelledby={title ? headingId : undefined}
    aria-label={title ? undefined : label}
    {...({ closedby: "any" } as Record<string, string>)}
    class="modal-sheet modal-sheet-desktop max-h-[calc(100dvh-48px)] rounded-[18px] border border-[var(--border-strong)] [box-shadow:var(--shadow-modal)] overflow-hidden bg-[var(--bg-elevated)] text-[var(--text)] p-0 {dialogClass}"
    style={`width: min(${maxWidth}px, calc(100vw - 32px));`}
    onpointerdown={handlePointerDown}
    onpointerup={handlePointerUp}
    onclose={handleClose}
  >
    {#if open}
      {@render headerBar()}
      {#if scrollBody}
        <div class="flex-1 min-h-0 overflow-y-auto scroll-y overscroll-contain">
          {@render children()}
        </div>
      {:else}
        {@render children()}
      {/if}
    {/if}
  </dialog>
{/if}

<style>
  dialog.modal-sheet:modal {
    overscroll-behavior: contain;
  }

  dialog.modal-sheet::backdrop {
    background-color: rgba(0, 0, 0, 0.7);
    overflow: hidden;
    overscroll-behavior: contain;
  }

  dialog.modal-sheet-desktop[open] {
    margin: auto;
    display: flex;
    flex-direction: column;
  }
</style>
