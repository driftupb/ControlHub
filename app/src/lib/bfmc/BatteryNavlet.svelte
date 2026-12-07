<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="navlet" class:low={bfmc.batteryLvl !== null && bfmc.batteryLvl <= 20}>
  <span>Bat: {bfmc.batteryLvl !== null ? `${bfmc.batteryLvl}%` : "—"}</span>
</div>

<style>
  .navlet {
    font-size: 0.78rem;
    font-family: monospace;
  }
  .navlet.low {
    color: #ff6b6b;
    font-weight: 700;
  }
</style>
