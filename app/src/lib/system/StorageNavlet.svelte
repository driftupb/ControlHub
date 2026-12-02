<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { formatBytes, storagePercent } from "$lib/system-stats"
  const volume = $derived(rover.status?.devices.system?.data.storage[0])
</script>

<span>Disk {volume ? `${storagePercent(volume).toFixed(0).padStart(2, "0")}% · ${formatBytes(volume.used_bytes)}` : "-"}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
