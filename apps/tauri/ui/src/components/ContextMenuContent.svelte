<script lang="ts">
  import type { ContextPayload } from "../lib/stores/contextMenu.svelte";
  import ContextMenuApp from "./ContextMenuApp.svelte";
  import ContextMenuTrack from "./ContextMenuTrack.svelte";

  let { payload }: { payload: ContextPayload } = $props();
</script>

<div class="ctx-menu-root">
  {#if payload.kind === "track"}
    <ContextMenuTrack {payload} />
  {:else}
    <ContextMenuApp />
  {/if}
</div>
