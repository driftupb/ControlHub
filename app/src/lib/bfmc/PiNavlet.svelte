<script lang="ts">
  import { bfmc } from "./bfmc-connection.svelte"
</script>

<div class="navlet">
  <span>Pi {bfmc.piCpu.usage.toFixed(0)}% · {bfmc.piCpu.temp}°C · RAM {bfmc.piMemory.toFixed(0)}%</span>
</div>

<style>
  .navlet {
    font-size: 0.76rem;
    font-family: monospace;
    opacity: 0.85;
  }
</style>
