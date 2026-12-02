<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { hottest, worstLevel } from "$lib/system-stats"
  const zones = $derived(rover.status?.devices.system?.data.thermal ?? [])
  const top = $derived(hottest(zones))
  const level = $derived(worstLevel(zones))
</script>

<span class={level}>{top ? `${top.label} ${top.celsius.toFixed(0)} °C` : "No sensors"}</span>

<style>
  span { font-weight: 600; white-space: nowrap; }
  .warm { color: var(--textWarn); }
  .hot, .critical { color: var(--textBad); }
</style>
