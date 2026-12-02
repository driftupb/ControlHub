<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { formatUptime } from "$lib/system-stats"
  const uptime = $derived(rover.status?.devices.system?.data.uptime_s)
</script>

<span>Up {uptime == null ? "-" : formatUptime(uptime)}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
