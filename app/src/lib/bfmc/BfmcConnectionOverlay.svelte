<script lang="ts">
  import { bfmc, BFMC_URL_PRESETS, DEFAULT_BFMC_URL } from "./bfmc-connection.svelte"

  let urlInput = $state(bfmc.url)

  function applyUrl(e: SubmitEvent) {
    e.preventDefault()
    bfmc.setUrl(urlInput)
  }

  function pickPreset(url: string) {
    urlInput = url
    bfmc.setUrl(url)
  }
</script>

<div class="conn-overlay">
  <h3>BFMC Car Connection</h3>
  <div class="presets">
    {#each BFMC_URL_PRESETS as preset}
      <button
        type="button"
        class="secondary"
        class:active={bfmc.url === preset.url}
        onclick={() => pickPreset(preset.url)}
      >
        {preset.label}
      </button>
    {/each}
  </div>
  <form onsubmit={applyUrl}>
    <label>
      <span>Brain Socket.IO URL</span>
      <input type="url" bind:value={urlInput} placeholder={DEFAULT_BFMC_URL} />
    </label>
    <div class="actions">
      <button type="submit">Save &amp; Connect</button>
      {#if bfmc.state === "connected"}
        <button type="button" class="secondary" onclick={() => bfmc.disconnect()}>Disconnect</button>
      {:else}
        <button type="button" class="secondary" onclick={() => bfmc.connect()}>Reconnect</button>
      {/if}
    </div>
  </form>

  <div class="status-box">
    <div><strong>Link:</strong> {bfmc.state}</div>
    <div><strong>Session:</strong> {bfmc.sessionGranted === null ? "—" : bfmc.sessionGranted ? "Granted" : "Denied"}</div>
    <div><strong>Nucleo Serial:</strong> {bfmc.serialConnected ? "Connected" : "Offline"}</div>
    {#if bfmc.lastError}
      <div class="err">{bfmc.lastError}</div>
    {/if}
  </div>

  <div class="checklist">
    <strong>Quickstart Checklist</strong>
    <ul>
      <li>Wi-Fi: <code>BFMCDemoCar</code> (<code>supersecurepassword</code>)</li>
      <li>Press ESC button once briefly (2 short + 1 long beep)</li>
      <li>Set <strong>KL 30</strong>, then <strong>Manual</strong></li>
    </ul>
  </div>
</div>

<style>
  .conn-overlay {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 300px;
    padding: 4px;
  }
  h3 {
    margin: 0;
    font-size: 0.95rem;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.78rem;
  }
  input {
    padding: 7px 9px;
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(0, 0, 0, 0.25);
    color: inherit;
    font-family: monospace;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
  button {
    padding: 7px 10px;
    border-radius: 6px;
    border: 1px solid var(--accent, #4f8cff);
    background: rgba(79, 140, 255, 0.22);
    color: inherit;
    cursor: pointer;
    font-size: 0.8rem;
  }
  button.secondary {
    border-color: rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.06);
  }
  button.secondary.active {
    border-color: var(--accent, #4f8cff);
    background: rgba(79, 140, 255, 0.22);
  }
  .presets {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .status-box {
    font-size: 0.78rem;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.04);
  }
  .err {
    color: #ff6b6b;
    margin-top: 4px;
  }
  .checklist {
    font-size: 0.74rem;
    opacity: 0.8;
  }
  .checklist ul {
    margin: 4px 0 0;
    padding-left: 18px;
  }
</style>
