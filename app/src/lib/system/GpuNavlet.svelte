<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  const load = $derived(rover.status?.devices.system?.data.gpu.load_percent)
</script>

<span>GPU {load == null ? "-" : `${load.toFixed(0).padStart(2, "0")}%`}</span>

<style>
  span { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
</style>
