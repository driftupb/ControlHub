/// <reference types="bun" />
import { describe, expect, test } from "bun:test"
import type { ThermalZone } from "$lib/hardware-types"
import { formatBytes, formatUptime, hottest, risingZones, worstLevel } from "./system-stats"

const zone = (name: string, celsius: number, level: ThermalZone["level"]): ThermalZone => ({
  name, label: name, celsius, level,
})

describe("system stats", () => {
  test("finds the hottest zone and the worst level", () => {
    const zones = [zone("CPU-therm", 72, "normal"), zone("tj-therm", 88, "hot"), zone("GPU-therm", 60, "normal")]
    expect(hottest(zones)?.name).toBe("tj-therm")
    expect(worstLevel(zones)).toBe("hot")
    expect(hottest([])).toBeNull()
    expect(worstLevel([])).toBe("normal")
  })

  test("alerts only when a zone rises to a higher level", () => {
    const previous = new Map([["tj-therm", "normal" as const]])
    const zones = [zone("tj-therm", 88, "hot")]
    expect(risingZones(previous, zones).map((z) => z.name)).toEqual(["tj-therm"])
    // Still hot on the next sample: no repeat alert.
    expect(risingZones(new Map([["tj-therm", "hot" as const]]), zones)).toEqual([])
    // Cooling down is not an alert.
    expect(risingZones(new Map([["tj-therm", "hot" as const]]), [zone("tj-therm", 70, "normal")])).toEqual([])
  })

  test("formats bytes, rates and uptime", () => {
    expect(formatBytes(512)).toBe("512 B")
    expect(formatBytes(1536 * 1024)).toBe("1.5 MB")
    expect(formatBytes(64 * 1024 ** 3)).toBe("64.0 GB")
    expect(formatBytes(512 * 1024 ** 3)).toBe("512 GB")
    expect(formatUptime(90)).toBe("1m")
    expect(formatUptime(3 * 3600 + 120)).toBe("3h 2m")
    expect(formatUptime(2 * 86400 + 3600)).toBe("2d 1h")
  })
})
