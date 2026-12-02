<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { formatBytes, memoryPercent } from "$lib/system-stats"
  const system = $derived(rover.status?.devices.system?.data)
  const percent = $derived(system ? memoryPercent(system) : null)
</script>

<span>RAM {percent == null ? "-" : `${percent.toFixed(0).padStart(2, "0")}%`}{#if system?.memory} · {formatBytes(system.memory.used_bytes)}{/if}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
