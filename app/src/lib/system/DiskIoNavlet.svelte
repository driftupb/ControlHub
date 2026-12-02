<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { formatRate } from "$lib/system-stats"
  const io = $derived(rover.status?.devices.system?.data.disk_io)
</script>

<span>I/O {io ? `R ${formatRate(io.read_bytes_per_s)} · W ${formatRate(io.write_bytes_per_s)}` : "-"}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
