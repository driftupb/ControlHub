<script lang="ts">
  import { rover as display } from "$lib/data/rover.svelte"
  import { bfmcDrive } from "$lib/bfmc/bfmc-drive.svelte"
</script>

<div class="gamepad-widget">
  <div class="header">
    <span class="title">Gamepad</span>
    <span class="badge" class:ok={display.gamepadConnected}>
      {display.gamepadConnected ? "Connected" : "No controller"}
    </span>
  </div>

  <div class="id">{display.gamepadId}</div>

  <div class="mapping">
    <div><strong>LB / RB:</strong> Deadman (hold to drive)</div>
    <div><strong>Left Stick X:</strong> Steer</div>
    <div><strong>RT / LT or Left Stick Y:</strong> Throttle / Reverse</div>
    <div><strong>B:</strong> Emergency Stop</div>
  </div>

  <div class="live">
    <div><span>Throttle</span><strong>{bfmcDrive.targetSpeed} cm/s</strong></div>
    <div><span>Steer</span><strong>{bfmcDrive.targetSteer}°</strong></div>
    <div><span>Source</span><strong>{bfmcDrive.activeSource ?? "idle"}</strong></div>
  </div>
</div>

<style>
  .gamepad-widget {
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
  .badge {
    font-size: 0.72rem;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    color: #aaa;
  }
  .badge.ok {
    background: rgba(46, 204, 113, 0.18);
    color: #2ecc71;
  }
  .id {
    font-size: 0.74rem;
    opacity: 0.7;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mapping {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.78rem;
    padding: 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
  }
  .live {
    margin-top: auto;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .live > div {
    padding: 6px 8px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.04);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .live span {
    font-size: 0.7rem;
    opacity: 0.65;
  }
  .live strong {
    font-family: monospace;
    font-size: 0.85rem;
  }
</style>
