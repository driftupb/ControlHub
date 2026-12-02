<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import { bmsVoltage } from "./bms-format"
  const t = $derived(rover.status?.devices.bms.data.telemetry)
  const live = $derived(Boolean(t?.data_valid))
</script>

<span class="pill" class:stale={!live} title={t?.detail || undefined}>
  <span class="label">Battery</span> {bmsVoltage(t)}
</span>

<style>
  .pill {
    border: 1px solid color-mix(in srgb, var(--success) 55%, transparent);
    border-radius: 0.4rem;
    padding: 0.35rem 0.75rem;
    background: color-mix(in srgb, var(--success) 10%, transparent);
    color: var(--textOk);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .label { opacity: 0.75; }
  .pill.stale {
    border-color: color-mix(in srgb, var(--warning) 60%, transparent);
    background: color-mix(in srgb, var(--warning) 12%, transparent);
    color: var(--textWarn);
  }
</style>
