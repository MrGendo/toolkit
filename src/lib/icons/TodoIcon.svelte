<script lang="ts">
  let { size = 20, color = 'currentColor' }: { size?: number; color?: string } = $props();
</script>

<svg xmlns="http://www.w3.org/2000/svg" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke={color} stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="5" width="6" height="6" rx="1" />
  <path d="m4.5 8 1.5 1.5 3-3" />
  <line x1="13" y1="7" x2="21" y2="7" />
  <line x1="13" y1="12" x2="18" y2="12" />
  <rect x="3" y="14" width="6" height="6" rx="1" />
  <line x1="13" y1="17" x2="21" y2="17" />
</svg>
