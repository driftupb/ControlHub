<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import DeviceStatus from "$lib/rover/DeviceStatus.svelte"
  import { formatBytes, formatRate, formatUptime, memoryPercent, storagePercent } from "$lib/system-stats"
  const device = $derived(rover.status?.devices.system)
  const system = $derived(device?.data)
  const memory = $derived(system ? memoryPercent(system) : null)
</script>

<section>
  <header class="widget-header"><strong>System</strong></header>
  <DeviceStatus {device} />
  <dl>
    <dt>CPU</dt><dd>{system?.cpu.usage_percent?.toFixed(0) ?? "-"}%</dd>
    <dt>GPU</dt><dd>{system?.gpu.load_percent?.toFixed(0) ?? "-"}%</dd>
    <dt>Memory</dt><dd>{memory === null ? "-" : `${memory.toFixed(0)}%`}{#if system?.memory} · {formatBytes(system.memory.used_bytes)} / {formatBytes(system.memory.total_bytes)}{/if}</dd>
    {#each system?.storage ?? [] as volume}
      <dt>Storage {volume.mount}</dt><dd>{storagePercent(volume).toFixed(0)}% · {formatBytes(volume.used_bytes)} / {formatBytes(volume.total_bytes)}</dd>
    {/each}
    <dt>Disk I/O</dt><dd>{system?.disk_io ? `R ${formatRate(system.disk_io.read_bytes_per_s)} · W ${formatRate(system.disk_io.write_bytes_per_s)}` : "-"}</dd>
    <dt>Uptime</dt><dd>{system?.uptime_s == null ? "-" : formatUptime(system.uptime_s)}</dd>
  </dl>
  <h3>Temperatures</h3>
  <ul>
    {#each system?.thermal ?? [] as zone}
      <li class={zone.level}><span>{zone.label}</span><strong>{zone.celsius.toFixed(1)} °C</strong></li>
    {:else}
      <li><span>No thermal sensors reported</span></li>
    {/each}
  </ul>
</section>

<style>
  section { height: 100%; overflow: auto; padding: 0; display: flex; flex-direction: column; gap: .5rem; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: .35rem .9rem; font-size: .85rem; margin: 0; }
  dt { opacity: .75; }
  dd { margin: 0; font-variant-numeric: tabular-nums; }
  h3 { font-size: .8rem; text-transform: uppercase; opacity: .7; margin: .4rem 0 0; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: .3rem; }
  li { display: flex; justify-content: space-between; font-variant-numeric: tabular-nums; }
  .warm { color: var(--textWarn); }
  .hot, .critical { color: var(--textBad); font-weight: 600; }
</style>
