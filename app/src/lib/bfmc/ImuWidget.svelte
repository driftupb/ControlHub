<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"

  function fmt(v: number | null | undefined, digits = 2): string {
    return typeof v === "number" && Number.isFinite(v) ? v.toFixed(digits) : "—"
  }
</script>

<div class="imu-widget">
  <div class="header">
    <span class="title">IMU &amp; Localization</span>
    {#if bfmc.imuAck}
      <span class="pill">Ack: {bfmc.imuAck}</span>
    {/if}
  </div>

  <div class="section">
    <span class="section-label">Orientation (deg)</span>
    <div class="row">
      <div class="cell"><span>Roll</span><strong>{fmt(bfmc.imuData?.roll)}</strong></div>
      <div class="cell"><span>Pitch</span><strong>{fmt(bfmc.imuData?.pitch)}</strong></div>
      <div class="cell"><span>Yaw</span><strong>{fmt(bfmc.imuData?.yaw)}</strong></div>
    </div>
  </div>

  <div class="section">
    <span class="section-label">Acceleration</span>
    <div class="row">
      <div class="cell"><span>X</span><strong>{fmt(bfmc.imuData?.accelX)}</strong></div>
      <div class="cell"><span>Y</span><strong>{fmt(bfmc.imuData?.accelY)}</strong></div>
      <div class="cell"><span>Z</span><strong>{fmt(bfmc.imuData?.accelZ)}</strong></div>
    </div>
  </div>

  <div class="section">
    <span class="section-label">Locsys Position</span>
    {#if bfmc.location}
      <div class="row">
        <div class="cell"><span>X</span><strong>{fmt(bfmc.location.x)}</strong></div>
        <div class="cell"><span>Y</span><strong>{fmt(bfmc.location.y)}</strong></div>
        <div class="cell"><span>Yaw</span><strong>{fmt(bfmc.location.yaw)}</strong></div>
      </div>
    {:else}
      <div class="empty">No Locsys data</div>
    {/if}
  </div>
</div>

<style>
  .imu-widget {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px;
    gap: 10px;
    box-sizing: border-box;
  }
  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .pill {
    font-size: 0.72rem;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
  }
  .section {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .section-label {
    font-size: 0.72rem;
    opacity: 0.7;
  }
  .row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .cell {
    padding: 6px 8px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.04);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .cell span {
    font-size: 0.7rem;
    opacity: 0.65;
  }
  .cell strong {
    font-family: monospace;
    font-size: 0.9rem;
  }
  .empty {
    font-size: 0.78rem;
    opacity: 0.55;
  }
</style>
