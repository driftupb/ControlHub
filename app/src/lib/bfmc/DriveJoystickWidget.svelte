<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
  import { bfmcDrive } from "./bfmc-drive.svelte"

  let padEl: HTMLDivElement | undefined = $state()
  let dragging = $state(false)
  let pointerId = $state<number | null>(null)

  function updateFromEvent(e: PointerEvent) {
    if (!padEl) return
    const rect = padEl.getBoundingClientRect()
    const cx = rect.left + rect.width / 2
    const cy = rect.top + rect.height / 2
    const radius = Math.min(rect.width, rect.height) / 2 - 22
    if (radius <= 0) return

    let dx = (e.clientX - cx) / radius
    let dy = -(e.clientY - cy) / radius
    const mag = Math.hypot(dx, dy)
    if (mag > 1) {
      dx /= mag
      dy /= mag
    }
    bfmcDrive.setJoystick(dy, dx)
  }

  function onPointerDown(e: PointerEvent) {
    if (!padEl) return
    dragging = true
    pointerId = e.pointerId
    padEl.setPointerCapture(e.pointerId)
    updateFromEvent(e)
  }

  function onPointerMove(e: PointerEvent) {
    if (!dragging || e.pointerId !== pointerId) return
    updateFromEvent(e)
  }

  function onPointerUp(e: PointerEvent) {
    if (e.pointerId !== pointerId) return
    dragging = false
    pointerId = null
    bfmcDrive.releaseJoystick()
  }

  const readyToDrive = $derived(
    bfmc.state === "connected" && bfmc.klem === "30" && bfmc.drivingMode === "manual",
  )
</script>

<div class="drive-widget">
  <div class="header">
    <span class="title">Manual Drive</span>
    <span class="badge" class:ready={readyToDrive}>
      {#if bfmc.state !== "connected"}
        Offline
      {:else if bfmc.klem !== "30"}
        Set KL 30
      {:else if bfmc.drivingMode !== "manual"}
        Set Manual
      {:else}
        Ready
      {/if}
    </span>
  </div>

  <div class="main">
    <div
      bind:this={padEl}
      class="stick-pad"
      class:active={dragging || bfmcDrive.activeSource !== null}
      role="slider"
      tabindex="0"
      aria-label="Drive joystick"
      aria-valuenow={bfmcDrive.targetSpeed}
      onpointerdown={onPointerDown}
      onpointermove={onPointerMove}
      onpointerup={onPointerUp}
      onpointercancel={onPointerUp}
    >
      <div class="crosshair-h"></div>
      <div class="crosshair-v"></div>
      <div class="ring"></div>
      <div
        class="knob"
        style:transform={`translate(${bfmcDrive.steering * 42}%, ${-bfmcDrive.throttle * 42}%)`}
      ></div>
    </div>

    <div class="readouts">
      <div class="metric">
        <span class="label">Speed</span>
        <span class="value">{bfmcDrive.targetSpeed} <small>cm/s</small></span>
      </div>
      <div class="metric">
        <span class="label">Steer</span>
        <span class="value">{bfmcDrive.targetSteer}°</span>
      </div>
      <label class="cap">
        <span>Max speed: {bfmcDrive.speedCap} cm/s</span>
        <input
          type="range"
          min="10"
          max="50"
          step="5"
          value={bfmcDrive.speedCap}
          oninput={e => bfmcDrive.setSpeedCap(Number(e.currentTarget.value))}
          onchange={e => bfmcDrive.setSpeedCap(Number(e.currentTarget.value))}
        />
      </label>
      <button class="brake-btn" onclick={() => bfmcDrive.brakeNow()}>
        BRAKE (Space)
      </button>
    </div>
  </div>

  <div class="hint">
    Drag stick, use <strong>W/A/S/D</strong> (or arrows), or hold <strong>LB/RB</strong> on gamepad.
  </div>
</div>

<style>
  .drive-widget {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 12px;
    gap: 10px;
    box-sizing: border-box;
    user-select: none;
    -webkit-user-select: none;
  }
  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .badge {
    font-size: 0.72rem;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--surface-2, rgba(255, 255, 255, 0.08));
    color: var(--text-muted, #aaa);
  }
  .badge.ready {
    background: rgba(46, 204, 113, 0.18);
    color: #2ecc71;
  }
  .main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(140px, 1fr) minmax(130px, 0.9fr);
    gap: 12px;
    align-items: center;
  }
  .stick-pad {
    position: relative;
    aspect-ratio: 1;
    width: 100%;
    max-height: 100%;
    margin: 0 auto;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(255, 255, 255, 0.04) 0%, rgba(0, 0, 0, 0.25) 100%);
    border: 1px solid rgba(255, 255, 255, 0.14);
    touch-action: none;
    cursor: grab;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .stick-pad.active {
    border-color: var(--accent, #4f8cff);
    cursor: grabbing;
  }
  .crosshair-h,
  .crosshair-v {
    position: absolute;
    background: rgba(255, 255, 255, 0.08);
    pointer-events: none;
  }
  .crosshair-h {
    width: 100%;
    height: 1px;
  }
  .crosshair-v {
    height: 100%;
    width: 1px;
  }
  .ring {
    position: absolute;
    width: 55%;
    height: 55%;
    border-radius: 50%;
    border: 1px dashed rgba(255, 255, 255, 0.12);
    pointer-events: none;
  }
  .knob {
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: var(--accent, #4f8cff);
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.45);
    pointer-events: none;
    transition: transform 40ms linear;
  }
  .readouts {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .metric {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    padding: 6px 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
  }
  .label {
    font-size: 0.75rem;
    opacity: 0.7;
  }
  .value {
    font-family: monospace;
    font-size: 1rem;
    font-weight: 600;
  }
  .cap {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.75rem;
    opacity: 0.85;
  }
  .brake-btn {
    margin-top: 2px;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid rgba(231, 76, 60, 0.5);
    background: rgba(231, 76, 60, 0.2);
    color: #ff6b6b;
    font-weight: 700;
    font-size: 0.8rem;
    cursor: pointer;
  }
  .brake-btn:hover {
    background: rgba(231, 76, 60, 0.32);
  }
  .hint {
    font-size: 0.72rem;
    opacity: 0.65;
    text-align: center;
  }
</style>
