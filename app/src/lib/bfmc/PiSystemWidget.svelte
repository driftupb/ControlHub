<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="sys-widget">
  <div class="header">
    <span class="title">Raspberry Pi &amp; Nucleo</span>
  </div>

  <div class="bars">
    <div class="bar-item">
      <div class="bar-head"><span>Pi CPU</span><strong>{bfmc.piCpu.usage.toFixed(0)}%</strong></div>
      <div class="track"><div class="fill" style:width={`${Math.min(100, bfmc.piCpu.usage)}%`}></div></div>
    </div>
    <div class="bar-item">
      <div class="bar-head"><span>Pi Memory</span><strong>{bfmc.piMemory.toFixed(0)}%</strong></div>
      <div class="track"><div class="fill" style:width={`${Math.min(100, bfmc.piMemory)}%`}></div></div>
    </div>
    <div class="bar-item">
      <div class="bar-head"><span>Pi Temp</span><strong>{bfmc.piCpu.temp}°C</strong></div>
      <div class="track"><div class="fill temp" style:width={`${Math.min(100, bfmc.piCpu.temp)}%`}></div></div>
    </div>
  </div>

  {#if bfmc.resourceMonitor}
    <div class="nucleo">
      <span class="sub">Nucleo ResourceMonitor</span>
      <pre>{JSON.stringify(bfmc.resourceMonitor, null, 2)}</pre>
    </div>
  {/if}
</div>

<style>
  .sys-widget {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px;
    gap: 10px;
    box-sizing: border-box;
    overflow: auto;
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .bars {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .bar-head {
    display: flex;
    justify-content: space-between;
    font-size: 0.78rem;
    margin-bottom: 4px;
  }
  .track {
    height: 6px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--accent, #4f8cff);
  }
  .fill.temp {
    background: #f39c12;
  }
  .nucleo {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .sub {
    font-size: 0.72rem;
    opacity: 0.7;
  }
  pre {
    margin: 0;
    padding: 8px;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.25);
    font-size: 0.72rem;
    overflow: auto;
  }
</style>
