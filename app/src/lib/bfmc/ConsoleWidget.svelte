<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="console-widget">
  <div class="header">
    <span class="title">Brain Console</span>
    <button onclick={() => bfmc.clearConsole()}>Clear</button>
  </div>
  <div class="log-list">
    {#if bfmc.consoleLogs.length === 0}
      <div class="empty">No console logs received yet.</div>
    {:else}
      {#each bfmc.consoleLogs as entry (entry.id)}
        <div class="line">{entry.text}</div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .console-widget {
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
  }
  .title {
    font-weight: 600;
    font-size: 0.9rem;
  }
  button {
    font-size: 0.72rem;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    cursor: pointer;
  }
  .log-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.3);
    padding: 8px;
    font-family: monospace;
    font-size: 0.74rem;
    line-height: 1.4;
  }
  .line {
    white-space: pre-wrap;
    word-break: break-word;
  }
  .empty {
    opacity: 0.55;
  }
</style>
