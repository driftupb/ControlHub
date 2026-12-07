<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="camera-widget">
  <div class="header">
    <span class="title">BFMC Camera</span>
    <div class="meta">
      {#if bfmc.laneKeeping !== null}
        <span class="pill">Lane: {bfmc.laneKeeping}</span>
      {/if}
      {#if bfmc.signal}
        <span class="pill">Signal: {bfmc.signal}</span>
      {/if}
      <span class="pill">{bfmc.cameraFps} fps</span>
      <button
        class="rec-btn"
        class:recording={bfmc.recording}
        onclick={() => bfmc.setRecord(!bfmc.recording)}
        disabled={bfmc.state !== "connected"}
      >
        {bfmc.recording ? "● REC" : "Record"}
      </button>
    </div>
  </div>

  <div class="viewport">
    {#if bfmc.cameraFrame}
      <img src={bfmc.cameraFrame} alt="BFMC camera stream" />
    {:else}
      <div class="empty">
        {#if bfmc.state === "connected"}
          Waiting for camera frames (serialCamera)…
        {:else}
          Connect to car to view camera stream
        {/if}
      </div>
    {/if}
  </div>

  <div class="controls">
    <label>
      <span>Brightness ({bfmc.brightness})</span>
      <input
        type="range"
        min="-100"
        max="100"
        step="5"
        value={bfmc.brightness}
        oninput={e => bfmc.setBrightness(Number((e.currentTarget as HTMLInputElement).value))}
        disabled={bfmc.state !== "connected"}
      />
    </label>
    <label>
      <span>Contrast ({bfmc.contrast})</span>
      <input
        type="range"
        min="0"
        max="3"
        step="0.1"
        value={bfmc.contrast}
        oninput={e => bfmc.setContrast(Number((e.currentTarget as HTMLInputElement).value))}
        disabled={bfmc.state !== "connected"}
      />
    </label>
  </div>
</div>

<style>
  .camera-widget {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 10px;
    gap: 8px;
    box-sizing: border-box;
  }
  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .pill {
    font-size: 0.72rem;
    font-family: monospace;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
  }
  .rec-btn {
    font-size: 0.72rem;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    cursor: pointer;
  }
  .rec-btn.recording {
    border-color: rgba(231, 76, 60, 0.6);
    background: rgba(231, 76, 60, 0.25);
    color: #ff7675;
  }
  .viewport {
    flex: 1;
    min-height: 0;
    border-radius: 8px;
    overflow: hidden;
    background: #0a0c10;
    display: grid;
    place-items: center;
  }
  .viewport img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  .empty {
    font-size: 0.82rem;
    opacity: 0.6;
    text-align: center;
    padding: 16px;
  }
  .controls {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .controls label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 0.72rem;
    opacity: 0.8;
  }
</style>
