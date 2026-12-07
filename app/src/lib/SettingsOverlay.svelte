<script lang="ts">
  import Portal from "svelte-portal"
  import { bfmc, DEFAULT_BFMC_URL } from "$lib/bfmc/bfmc-connection.svelte"
  import { bfmcDrive } from "$lib/bfmc/bfmc-drive.svelte"
  import { THEMES, theme, type ThemeId } from "$lib/theme.svelte"

  let { show = false, onclose }: { show?: boolean; onclose?: () => void } = $props()
  let urlInput = $state(bfmc.url)

  function handleKeydown(e: KeyboardEvent) {
    if (show && e.key === "Escape") onclose?.()
  }

  function saveUrl(e: SubmitEvent) {
    e.preventDefault()
    bfmc.setUrl(urlInput)
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if show}
  <Portal>
    <div class="backdrop" role="presentation" onclick={() => onclose?.()}></div>
    <div class="settings" role="dialog" aria-modal="true" aria-label="Settings">
      <header>
        <h2>BFMC Settings</h2>
        <button class="close" onclick={() => onclose?.()} aria-label="Close settings">✕</button>
      </header>
      <div class="body">
        <section>
          <h3>Theme</h3>
          <div class="themes">
            {#each THEMES as t}
              <button
                class="chip"
                class:active={theme.current === t.id}
                onclick={() => theme.apply(t.id as ThemeId)}
              >
                {t.name}
              </button>
            {/each}
          </div>
        </section>

        <section>
          <h3>Car Connection</h3>
          <form onsubmit={saveUrl} class="row-form">
            <input type="url" bind:value={urlInput} placeholder={DEFAULT_BFMC_URL} />
            <button type="submit" class="chip active">Save &amp; Connect</button>
          </form>
        </section>

        <section>
          <h3>Drive Speed Cap ({bfmcDrive.speedCap} cm/s)</h3>
          <input type="range" min="10" max="50" step="5" bind:value={bfmcDrive.speedCap} />
        </section>
      </div>
    </div>
  </Portal>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    z-index: 1000;
  }
  .settings {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(480px, 92vw);
    background: var(--bg-1, #181a20);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 12px;
    padding: 16px;
    z-index: 1001;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
    font-size: 1rem;
  }
  h3 {
    margin: 0 0 6px;
    font-size: 0.82rem;
    opacity: 0.75;
  }
  .close {
    background: transparent;
    border: none;
    color: inherit;
    font-size: 1rem;
    cursor: pointer;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .themes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    padding: 6px 10px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.05);
    color: inherit;
    cursor: pointer;
    font-size: 0.8rem;
  }
  .chip.active {
    border-color: var(--accent, #4f8cff);
    background: rgba(79, 140, 255, 0.22);
  }
  .row-form {
    display: flex;
    gap: 8px;
  }
  .row-form input {
    flex: 1;
    padding: 7px 9px;
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(0, 0, 0, 0.25);
    color: inherit;
    font-family: monospace;
  }
</style>
