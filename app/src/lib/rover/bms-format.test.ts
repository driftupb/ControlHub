import { describe, expect, test } from "bun:test"
import type { BmsTelemetry } from "$lib/hardware-types"
import { bmsAge, bmsCurrent, bmsPower, bmsVoltage } from "./bms-format"

const live: BmsTelemetry = {
  boot_id: "id", connected: true, data_valid: true, frame_counter: 3,
  voltage_v: 22.08, current_a: -5, output_current_a: 5,
  telemetry_age_s: 0.4, observation_monotonic_ns: 1, detail: "ok",
}
const stale: BmsTelemetry = {
  ...live, data_valid: false, frame_counter: 0,
  voltage_v: null, current_a: null, output_current_a: null, telemetry_age_s: 4.2,
}

describe("BMS formatting never shows stale numbers", () => {
  test("live reading shows values", () => {
    expect(bmsVoltage(live)).toBe("22.08 V")
    expect(bmsCurrent(live.current_a, live)).toBe("-5.00 A")
    expect(bmsPower(live)).toBe("110.4 W")
    expect(bmsAge(live)).toBe("0.4 s old")
  })

  test("stale telemetry shows a dash even when an age is known", () => {
    expect(bmsVoltage(stale)).toBe("–")
    expect(bmsCurrent(stale.current_a, stale)).toBe("–")
    expect(bmsPower(stale)).toBe("–")
    expect(bmsAge(stale)).toBe("4.2 s old")
  })

  test("no telemetry at all", () => {
    expect(bmsVoltage(null)).toBe("–")
    expect(bmsPower(undefined)).toBe("–")
    expect(bmsAge(null)).toBe("no frame yet")
  })
})
