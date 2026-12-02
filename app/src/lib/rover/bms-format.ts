import type { BmsTelemetry } from "$lib/hardware-types"

// Numeric values are null when stale, so an old reading can never look live.
export function bmsVoltage(t: BmsTelemetry | null | undefined): string {
  return t?.data_valid && t.voltage_v != null ? `${t.voltage_v.toFixed(2)} V` : "–"
}

export function bmsCurrent(value: number | null | undefined, t: BmsTelemetry | null | undefined): string {
  return t?.data_valid && value != null ? `${value.toFixed(2)} A` : "–"
}

export function bmsPower(t: BmsTelemetry | null | undefined): string {
  return t?.data_valid && t.voltage_v != null && t.output_current_a != null
    ? `${(t.voltage_v * t.output_current_a).toFixed(1)} W`
    : "–"
}

export function bmsAge(t: BmsTelemetry | null | undefined): string {
  if (!t || t.telemetry_age_s == null) return "no frame yet"
  return `${t.telemetry_age_s.toFixed(1)} s old`
}
