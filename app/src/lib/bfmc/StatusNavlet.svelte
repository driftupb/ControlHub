<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="navlet">
  <span class="dot" class:ok={bfmc.state === "connected"} class:warn={bfmc.state === "connecting"}></span>
  <span>{bfmc.state === "connected" ? `KL${bfmc.klem} · ${bfmc.drivingMode}` : bfmc.state}</span>
</div>

<style>
  .navlet {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 0.78rem;
    font-weight: 500;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #e74c3c;
  }
  .dot.warn {
    background: #f39c12;
  }
  .dot.ok {
    background: #2ecc71;
  }
</style>
