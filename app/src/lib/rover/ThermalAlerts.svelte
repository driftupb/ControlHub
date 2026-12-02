<script lang="ts">
  import { global } from "$lib"
  import { rover } from "$lib/rover-control.svelte"
  import type { ThermalLevel } from "$lib/hardware-types"
  import { risingZones } from "$lib/system-stats"

  const zones = $derived(rover.status?.devices.system?.data.thermal ?? [])
  const previous = new Map<string, ThermalLevel>()

  $effect(() => {
    const rising = risingZones(previous, zones)
    for (const zone of zones) previous.set(zone.name, zone.level)
    for (const zone of rising) {
      global.notificationsManager.add(`${zone.label} is ${zone.level}: ${zone.celsius.toFixed(0)} °C`)
    }
  })
</script>
