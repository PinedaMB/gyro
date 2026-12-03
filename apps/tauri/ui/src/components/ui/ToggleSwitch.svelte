<script lang="ts">
  interface Props {
    checked: boolean;
    onchange: (next: boolean) => void;
    id?: string;
    ariaLabel?: string;
    ariaLabelledBy?: string;
    ariaDescribedBy?: string;
    disabled?: boolean;
    title?: string;
    size?: "md" | "sm";
  }

  let {
    checked,
    onchange,
    id,
    ariaLabel,
    ariaLabelledBy,
    ariaDescribedBy,
    disabled = false,
    title,
    size = "md",
  }: Props = $props();

  function handleChange(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const next = input.checked;
    // Keep checkbox strictly controlled by parent prop (important for async SPIN toggles)
    input.checked = checked;
    if (!disabled) {
      onchange(next);
    }
  }
</script>

<label
  {title}
  class="relative inline-flex items-center shrink-0 {disabled ? 'opacity-50 cursor-default' : 'cursor-pointer'}"
>
  <input
    {id}
    type="checkbox"
    {...({ switch: "" } as Record<string, string>)}
    role="switch"
    {checked}
    {disabled}
    aria-label={ariaLabel}
    aria-labelledby={ariaLabelledBy}
    aria-describedby={ariaDescribedBy}
    class="peer sr-only"
    onchange={handleChange}
  />
  <span
    aria-hidden="true"
    class="inline-flex items-center rounded-full p-0.5 transition-colors peer-focus-visible:outline-2 peer-focus-visible:outline-[var(--accent-bright)] peer-focus-visible:outline-offset-2 {size ===
    'sm'
      ? 'w-8 h-[18px]'
      : 'w-11 h-6'} {checked ? 'bg-[var(--accent)]' : 'bg-[var(--control-track)]'}"
  >
    <span
      class="block rounded-full bg-white shadow transition-transform {size === 'sm'
        ? 'w-3.5 h-3.5'
        : 'w-5 h-5'} {checked ? (size === 'sm' ? 'translate-x-3.5' : 'translate-x-5') : 'translate-x-0'}"
    ></span>
  </span>
</label>
