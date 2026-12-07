<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"

  let time = $state(2)
  let speed = $state(20)
  let steer = $state(0)
  let lastSent = $state("")

  function submit(e: SubmitEvent) {
    e.preventDefault()
    bfmc.sendTimedControl({ Time: time, Speed: speed, Steer: steer })
    lastSent = `Sent ${speed} cm/s, ${steer}° for ${time}s`
  }
</script>

<form class="timed-widget" onsubmit={submit}>
  <div class="header">
    <span class="title">Timed Move</span>
    {#if lastSent}
      <span class="sent">{lastSent}</span>
    {/if}
  </div>

  <div class="fields">
    <label>
      <span>Time (s)</span>
      <input type="number" min="0.1" max="30" step="0.1" bind:value={time} />
    </label>
    <label>
      <span>Speed (-50..50 cm/s)</span>
      <input type="number" min="-50" max="50" step="1" bind:value={speed} />
    </label>
    <label>
      <span>Steer (-25..25°)</span>
      <input type="number" min="-25" max="25" step="1" bind:value={steer} />
    </label>
  </div>

  <button type="submit" disabled={bfmc.state !== "connected"}>
    Run Timed Move
  </button>
</form>

<style>
  .timed-widget {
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
  .sent {
    font-size: 0.72rem;
    color: #2ecc71;
  }
  .fields {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.74rem;
    opacity: 0.85;
  }
  input {
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(0, 0, 0, 0.25);
    color: inherit;
    font-family: monospace;
  }
  button {
    margin-top: auto;
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid var(--accent, #4f8cff);
    background: rgba(79, 140, 255, 0.2);
    color: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
