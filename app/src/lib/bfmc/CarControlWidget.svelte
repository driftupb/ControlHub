<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
  import { bfmcDrive } from "./bfmc-drive.svelte"
  import type { DrivingModeValue, KlemLevel } from "./types"

  const klemLevels: { level: KlemLevel; label: string; hint: string }[] = [
    { level: "0", label: "KL 0", hint: "Off" },
    { level: "15", label: "KL 15", hint: "Sensors" },
    { level: "30", label: "KL 30", hint: "Drive" },
  ]

  const modes: { id: DrivingModeValue; label: string }[] = [
    { id: "stop", label: "Stop" },
    { id: "manual", label: "Manual" },
    { id: "auto", label: "Auto" },
    { id: "legacy", label: "Legacy" },
  ]
</script>

<div class="control-widget">
  <div class="header">
    <span class="title">Car Power &amp; Mode</span>
    <span class="serial" class:ok={bfmc.serialConnected}>
      Nucleo: {bfmc.serialConnected ? "Connected" : "Offline"}
    </span>
  </div>

  <div class="group">
    <span class="group-label">Battery Status (KL)</span>
    <div class="seg-row">
      {#each klemLevels as item}
        <button
          class="seg-btn"
          class:active={bfmc.klem === item.level}
          onclick={() => bfmc.setKlem(item.level)}
          disabled={bfmc.state !== "connected"}
        >
          <strong>{item.label}</strong>
          <small>{item.hint}</small>
        </button>
      {/each}
    </div>
  </div>

  <div class="group">
    <span class="group-label">Driving Mode</span>
    <div class="seg-row">
      {#each modes as mode}
        <button
          class="seg-btn"
          class:active={bfmc.drivingMode === mode.id}
          onclick={() => bfmc.setDrivingMode(mode.id)}
          disabled={bfmc.state !== "connected"}
        >
          {mode.label}
        </button>
      {/each}
    </div>
  </div>

  <button
    class="estop"
    onclick={() => bfmcDrive.emergencyStop()}
    disabled={bfmc.state !== "connected"}
  >
    EMERGENCY STOP (Brake + Stop)
  </button>

  <div class="note">
    Tip: Arm ESC (press once), set <strong>KL 30</strong>, then click <strong>Manual</strong>.
  </div>
</div>

<style>
  .control-widget {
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
  .serial {
    font-size: 0.72rem;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(231, 76, 60, 0.16);
    color: #ff6b6b;
  }
  .serial.ok {
    background: rgba(46, 204, 113, 0.16);
    color: #2ecc71;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .group-label {
    font-size: 0.75rem;
    opacity: 0.7;
  }
  .seg-row {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(60px, 1fr));
    gap: 6px;
  }
  .seg-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 7px 6px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    color: inherit;
    cursor: pointer;
    font-size: 0.8rem;
  }
  .seg-btn small {
    font-size: 0.68rem;
    opacity: 0.7;
  }
  .seg-btn.active {
    border-color: var(--accent, #4f8cff);
    background: rgba(79, 140, 255, 0.22);
  }
  .seg-btn:disabled,
  .estop:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .estop {
    margin-top: auto;
    padding: 10px;
    border-radius: 8px;
    border: 1px solid rgba(231, 76, 60, 0.6);
    background: rgba(231, 76, 60, 0.24);
    color: #ff7675;
    font-weight: 700;
    font-size: 0.82rem;
    cursor: pointer;
  }
  .estop:hover:not(:disabled) {
    background: rgba(231, 76, 60, 0.36);
  }
  .note {
    font-size: 0.72rem;
    opacity: 0.65;
  }
</style>
