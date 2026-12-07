<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"

  const lowBattery = $derived(bfmc.batteryLvl !== null && bfmc.batteryLvl > 0 && bfmc.batteryLvl <= 20)
</script>

<div class="telemetry-widget">
  <div class="header">
    <span class="title">Nucleo Telemetry</span>
    {#if bfmc.warningSignal}
      <span class="warn">{bfmc.warningSignal}</span>
    {/if}
  </div>

  <div class="grid">
    <div class="card" class:alert={lowBattery}>
      <span class="k">Battery</span>
      <span class="v">{bfmc.batteryLvl !== null ? `${bfmc.batteryLvl}%` : "—"}</span>
    </div>
    <div class="card">
      <span class="k">Speed</span>
      <span class="v">{bfmc.currentSpeed !== null ? `${bfmc.currentSpeed.toFixed(1)} cm/s` : "—"}</span>
    </div>
    <div class="card">
      <span class="k">Steer</span>
      <span class="v">{bfmc.currentSteer !== null ? `${bfmc.currentSteer.toFixed(1)}°` : "—"}</span>
    </div>
    <div class="card">
      <span class="k">Consumption</span>
      <span class="v">
        {bfmc.instantConsumption !== null ? `${bfmc.instantConsumption.toFixed(2)} A` : "—"}
      </span>
    </div>
    <div class="card">
      <span class="k">Steer Limits</span>
      <span class="v">{bfmc.steeringLimits.left}° .. {bfmc.steeringLimits.right}°</span>
    </div>
    <div class="card">
      <span class="k">Enable / Alive</span>
      <span class="v">
        {bfmc.enableButton === null ? "—" : bfmc.enableButton ? "ON" : "OFF"} /
        {bfmc.aliveSignal === null ? "—" : bfmc.aliveSignal ? "OK" : "NO"}
      </span>
    </div>
  </div>

  <div class="toggles">
    <label>
      <input
        type="checkbox"
        checked={bfmc.toggles.battery}
        onchange={e => bfmc.setTelemetryToggle("battery", e.currentTarget.checked)}
        disabled={bfmc.state !== "connected"}
      />
      Battery
    </label>
    <label>
      <input
        type="checkbox"
        checked={bfmc.toggles.instant}
        onchange={e => bfmc.setTelemetryToggle("instant", e.currentTarget.checked)}
        disabled={bfmc.state !== "connected"}
      />
      Current
    </label>
    <label>
      <input
        type="checkbox"
        checked={bfmc.toggles.imu}
        onchange={e => bfmc.setTelemetryToggle("imu", e.currentTarget.checked)}
        disabled={bfmc.state !== "connected"}
      />
      IMU
    </label>
    <label>
      <input
        type="checkbox"
        checked={bfmc.toggles.resourceMonitor}
        onchange={e => bfmc.setTelemetryToggle("resourceMonitor", e.currentTarget.checked)}
        disabled={bfmc.state !== "connected"}
      />
      Resources
    </label>
  </div>
</div>

<style>
  .telemetry-widget {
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
    gap: 8px;
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .warn {
    font-size: 0.72rem;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(243, 156, 18, 0.2);
    color: #f39c12;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
    gap: 8px;
    flex: 1;
    align-content: start;
  }
  .card {
    padding: 8px 10px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .card.alert {
    border-color: rgba(231, 76, 60, 0.5);
    background: rgba(231, 76, 60, 0.14);
  }
  .k {
    font-size: 0.72rem;
    opacity: 0.7;
  }
  .v {
    font-family: monospace;
    font-size: 0.95rem;
    font-weight: 600;
  }
  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    font-size: 0.76rem;
    opacity: 0.85;
  }
  .toggles label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
