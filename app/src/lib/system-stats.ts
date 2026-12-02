import type { SystemData, ThermalLevel, ThermalZone } from "$lib/hardware-types"

const LEVEL_RANK: Record<ThermalLevel, number> = { normal: 0, warm: 1, hot: 2, critical: 3 }

export function hottest(zones: ThermalZone[]): ThermalZone | null {
  return zones.reduce<ThermalZone | null>(
    (max, zone) => (!max || zone.celsius > max.celsius ? zone : max),
    null,
  )
}

export function worstLevel(zones: ThermalZone[]): ThermalLevel {
  return zones.reduce<ThermalLevel>(
    (worst, zone) => (LEVEL_RANK[zone.level] > LEVEL_RANK[worst] ? zone.level : worst),
    "normal",
  )
}

/**
 * Zones whose level rose since the previous sample. Cooling back down returns nothing, so a
 * sensor that stays hot produces one alert, not one per sample.
 */
export function risingZones(previous: Map<string, ThermalLevel>, zones: ThermalZone[]): ThermalZone[] {
  return zones.filter((zone) => LEVEL_RANK[zone.level] > LEVEL_RANK[previous.get(zone.name) ?? "normal"])
}

export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"]
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit++
  }
  return `${value.toFixed(value >= 100 || unit === 0 ? 0 : 1)} ${units[unit]}`
}

export function formatRate(bytesPerSecond: number): string {
  return `${formatBytes(bytesPerSecond)}/s`
}

export function formatUptime(seconds: number): string {
  const days = Math.floor(seconds / 86400)
  const hours = Math.floor((seconds % 86400) / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  if (days > 0) return `${days}d ${hours}h`
  if (hours > 0) return `${hours}h ${minutes}m`
  return `${minutes}m`
}

export function memoryPercent(system: SystemData): number | null {
  if (!system.memory || system.memory.total_bytes === 0) return null
  return (system.memory.used_bytes / system.memory.total_bytes) * 100
}

export function storagePercent(storage: SystemData["storage"][number]): number {
  return storage.total_bytes === 0 ? 0 : (storage.used_bytes / storage.total_bytes) * 100
}
