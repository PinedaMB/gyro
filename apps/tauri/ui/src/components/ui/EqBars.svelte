<script lang="ts">
  interface Props {
    size?: "sm" | "md";
    class?: string;
  }

  let { size = "md", class: className = "" }: Props = $props();
</script>

<span class="eq-bars {size === 'sm' ? 'eq-bars-sm' : ''} {className}" aria-hidden="true">
  <span class="eq-bar"></span>
  <span class="eq-bar"></span>
  <span class="eq-bar"></span>
  <span class="eq-bar"></span>
</span>

<style>
  .eq-bars {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 2.5px;
    height: 16px;
  }

  .eq-bar {
    width: 2.5px;
    height: 15px;
    border-radius: 999px;
    background: currentColor;
    transform-origin: center;
    animation: eq-bounce 0.72s ease-in-out infinite alternate;
  }

  .eq-bars-sm {
    gap: 2px;
    height: 13px;
  }

  .eq-bars-sm .eq-bar {
    width: 2px;
    height: 12px;
  }

  .eq-bar:nth-child(1) {
    animation-duration: 0.74s;
    animation-delay: -0.15s;
  }

  .eq-bar:nth-child(2) {
    animation-duration: 0.56s;
    animation-delay: -0.42s;
  }

  .eq-bar:nth-child(3) {
    animation-duration: 0.82s;
    animation-delay: -0.28s;
  }

  .eq-bar:nth-child(4) {
    animation-duration: 0.64s;
    animation-delay: -0.52s;
  }

  @keyframes eq-bounce {
    0% {
      transform: scaleY(0.24);
    }
    50% {
      transform: scaleY(0.95);
    }
    100% {
      transform: scaleY(0.38);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .eq-bar {
      animation: none;
    }
    .eq-bar:nth-child(1) {
      transform: scaleY(0.45);
    }
    .eq-bar:nth-child(2) {
      transform: scaleY(0.9);
    }
    .eq-bar:nth-child(3) {
      transform: scaleY(0.6);
    }
    .eq-bar:nth-child(4) {
      transform: scaleY(0.75);
    }
  }
</style>
