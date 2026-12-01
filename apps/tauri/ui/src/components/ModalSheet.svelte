<script lang="ts">
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, fly } from "svelte/transition";
  import { device } from "../lib/stores/device.svelte";

  interface Props {
    open: boolean;
    label: string;
    maxWidth?: number;
    onClose: () => void;
    children: Snippet;
  }

  let { open, label, maxWidth = 520, onClose, children }: Props = $props();

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let pressedOutside = false;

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

{#if device.isMobile}
  <div use:portal class="contents">
    {#if open}
      <div
        transition:fade|global={{ duration: 150 }}
        class="fixed inset-0 z-[90] bg-black/65"
        role="presentation"
        onclick={onClose}
      ></div>

      <div
        in:fly|global={{ y: 260, duration: 210, easing: cubicOut }}
        out:fly|global={{ y: 220, duration: 150, opacity: 1, easing: cubicOut }}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        class="fixed inset-x-0 bottom-0 z-[91] max-h-[88vh] overflow-y-auto scroll-y overscroll-contain rounded-t-[26px] bg-[var(--bg-elevated)] text-[var(--text)] border-t border-[var(--border-strong)] shadow-[0_-18px_52px_rgba(0,0,0,0.68)]"
        style="padding-bottom: calc(1.15rem + var(--safe-bottom));"
      >
        <div class="flex justify-center pt-2.5 pb-1" aria-hidden="true">
          <div class="w-9 h-1 rounded-full bg-white/20"></div>
        </div>
        {@render children()}
      </div>
    {/if}
  </div>
{:else}
  <dialog
    bind:this={dialogEl}
    aria-label={label}
    {...({ closedby: "any" } as Record<string, string>)}
    class="modal-sheet modal-sheet-desktop max-h-[calc(100vh-48px)] rounded-[18px] border border-[var(--border-strong)] shadow-[0_24px_64px_rgba(0,0,0,0.62)] overflow-y-auto scroll-y bg-[var(--bg-elevated)] text-[var(--text)] p-0"
    style={`width: min(${maxWidth}px, calc(100vw - 32px));`}
    onpointerdown={handlePointerDown}
    onpointerup={handlePointerUp}
    onclose={handleClose}
  >
    {#if open}
      {@render children()}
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
  }
</style>
