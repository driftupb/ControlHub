<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  const usage = $derived(rover.status?.devices.system?.data.cpu.usage_percent)
</script>

<span>CPU {usage == null ? "-" : `${usage.toFixed(0).padStart(2, "0")}%`}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
