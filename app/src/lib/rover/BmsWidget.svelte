<script lang="ts">
  import { rover } from "$lib/rover-control.svelte"
  import DeviceStatus from "./DeviceStatus.svelte"
  import { bmsAge, bmsCurrent, bmsPower, bmsVoltage } from "./bms-format"
  const device = $derived(rover.status?.devices.bms)
  const t = $derived(device?.data.telemetry)
  const counters = $derived(device?.data.counters)
  const live = $derived(Boolean(t?.data_valid))
</script>
<section>
  <header class="widget-header"><strong>Battery (BMS)</strong></header>
  <DeviceStatus {device} />
  <div class="reading" class:stale={!live}>
    <span class="voltage">{bmsVoltage(t)}</span>
    <span class="badge" class:live>{live ? "LIVE" : "STALE"}</span>
  </div>
  <dl>
    <dt>Pack current</dt><dd>{bmsCurrent(t?.current_a, t)}</dd>
    <dt>Output current</dt><dd>{bmsCurrent(t?.output_current_a, t)}</dd>
    <dt>Output power</dt><dd>{bmsPower(t)}</dd>
    <dt>Frame</dt><dd>{t?.frame_counter || "-"} · {bmsAge(t)}</dd>
    <dt>Layout / address</dt><dd>{device?.data.layout ?? "-"} · {device?.data.address ?? "-"}</dd>
  </dl>
  <p class="detail">{t?.detail ?? device?.error ?? "Not started"}</p>
  <details>
    <summary>Counters</summary>
    <dl>
      <dt>Connection attempts</dt><dd>{counters?.connection_attempts ?? 0}</dd>
      <dt>Connection failures</dt><dd>{counters?.connection_failures ?? 0}</dd>
      <dt>Valid frames</dt><dd>{counters?.valid_frames ?? 0}</dd>
      <dt>Rejected frames</dt><dd>{counters?.rejected_frames ?? 0}</dd>
      <dt>Next reconnect</dt><dd>{counters ? `${counters.next_reconnect_delay_s.toFixed(0)} s` : "-"}</dd>
      <dt>Suppressed warnings</dt><dd>{counters?.warnings_suppressed_total ?? 0}</dd>
    </dl>
  </details>
  <p class="note">Current sign (discharge negative) is not yet confirmed against a meter.</p>
</section>
<style>
  section { padding: 0; height: 100%; overflow: auto; }
  .reading { display: flex; align-items: baseline; gap: .6rem; margin: .4rem 0; }
  .voltage { font-size: 2rem; font-weight: 600; font-variant-numeric: tabular-nums; }
  .reading.stale .voltage { color: var(--textMuted); }
  .badge { font-size: .7rem; letter-spacing: .05em; padding: .1rem .4rem; border-radius: .3rem; color: var(--textWarn); border: 1px solid var(--textWarn); }
  .badge.live { color: var(--textOk); border-color: var(--textOk); }
  dl { display: grid; grid-template-columns: 1fr 1fr; gap: .35rem .75rem; font-size: .85rem; margin: .4rem 0; }
  dd { margin: 0; font-variant-numeric: tabular-nums; }
  .detail, .note { font-size: .8rem; color: var(--textMuted); margin: .3rem 0; }
  details { font-size: .85rem; }
  summary { cursor: pointer; color: var(--textMuted); }
</style>
