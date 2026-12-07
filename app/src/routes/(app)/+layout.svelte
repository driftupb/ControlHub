<script lang="ts">
  import { onMount, setContext, type Snippet } from "svelte"
  import Topbar from "$lib/Topbar.svelte"
  import { manager } from "$lib/grid/widgets.svelte"
  import { bfmc } from "$lib/bfmc/bfmc-connection.svelte"
  import { bfmcDrive } from "$lib/bfmc/bfmc-drive.svelte"
  import { startGamepad, stopGamepad, releaseGamepad } from "$lib/gamepad-control.svelte"

  setContext("manager", manager.manager)

  onMount(() => {
    bfmc.connect()
    bfmcDrive.start()
    startGamepad()

    const handleVisibility = () => {
      if (document.hidden) {
        releaseGamepad()
        bfmcDrive.emergencyStop()
      }
    }

    document.addEventListener("visibilitychange", handleVisibility)

    return () => {
      document.removeEventListener("visibilitychange", handleVisibility)
      stopGamepad()
      bfmcDrive.stop()
      bfmc.disconnect()
    }
  })

  let { children }: { children?: Snippet } = $props()
</script>

<section>
  <Topbar />

  {@render children?.()}
</section>

<style>
  section {
    overflow-y: auto;
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
</style>
