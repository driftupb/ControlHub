export type KlemLevel = "0" | "15" | "30"
export type DrivingModeValue = "stop" | "manual" | "auto" | "legacy"
export type ConnectionState = "disconnected" | "connecting" | "connected" | "error"

export interface SteeringLimits {
  left: number
  right: number
}

export interface PiCpuStats {
  usage: number
  temp: number
}

export interface ImuReading {
  raw: string
  roll: number | null
  pitch: number | null
  yaw: number | null
  accelX: number | null
  accelY: number | null
  accelZ: number | null
}

export interface LocationReading {
  x?: number
  y?: number
  z?: number
  yaw?: number
  [key: string]: unknown
}

export interface ResourceMonitorReading {
  heap?: number
  stack?: number
  [key: string]: unknown
}

export interface TimedControlCommand {
  Time: number
  Speed: number
  Steer: number
}

export interface ConsoleLogEntry {
  id: number
  timestamp: number
  text: string
}

export interface TelemetryToggles {
  battery: boolean
  instant: boolean
  imu: boolean
  resourceMonitor: boolean
}
