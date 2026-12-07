import { io, type Socket } from "socket.io-client"
import type {
  ConnectionState,
  ConsoleLogEntry,
  DrivingModeValue,
  ImuReading,
  KlemLevel,
  LocationReading,
  PiCpuStats,
  ResourceMonitorReading,
  SteeringLimits,
  TelemetryToggles,
  TimedControlCommand,
} from "./types"

const STORAGE_URL_KEY = "bfmc_server_url"
export const DEFAULT_BFMC_URL = "http://192.168.50.1:5005"
export const BFMC_URL_PRESETS = [
  { label: "Car Wi-Fi (192.168.50.1)", url: "http://192.168.50.1:5005" },
  { label: "ZeroTier (192.168.191.238)", url: "http://192.168.191.238:5005" },
] as const
const MAX_CONSOLE_LOGS = 400
const ANSI_RE = /\x1b\[[0-9;]*m/g

function loadSavedUrl(): string {
  if (typeof window === "undefined") return DEFAULT_BFMC_URL
  return window.localStorage.getItem(STORAGE_URL_KEY) || DEFAULT_BFMC_URL
}

function parseNumber(value: unknown): number | null {
  if (typeof value === "number" && Number.isFinite(value)) return value
  if (typeof value === "string") {
    const parsed = Number.parseFloat(value)
    if (Number.isFinite(parsed)) return parsed
  }
  return null
}

function parseImu(raw: unknown): ImuReading | null {
  if (raw == null) return null
  if (typeof raw === "object") {
    const obj = raw as Record<string, unknown>
    return {
      raw: JSON.stringify(obj),
      roll: parseNumber(obj.roll ?? obj.r),
      pitch: parseNumber(obj.pitch ?? obj.p),
      yaw: parseNumber(obj.yaw ?? obj.y),
      accelX: parseNumber(obj.accelx ?? obj.accelX ?? obj.ax),
      accelY: parseNumber(obj.accely ?? obj.accelY ?? obj.ay),
      accelZ: parseNumber(obj.accelz ?? obj.accelZ ?? obj.az),
    }
  }
  const text = String(raw)
  try {
    const parsed = JSON.parse(text)
    if (parsed && typeof parsed === "object") return parseImu(parsed)
  } catch {
    // BFMC Nucleo IMU string can be semicolon or comma separated numbers.
  }
  const nums = text
    .split(/[;,:\s]+/)
    .map(part => Number.parseFloat(part))
    .filter(n => Number.isFinite(n))
  return {
    raw: text,
    roll: nums[0] ?? null,
    pitch: nums[1] ?? null,
    yaw: nums[2] ?? null,
    accelX: nums[3] ?? null,
    accelY: nums[4] ?? null,
    accelZ: nums[5] ?? null,
  }
}

class BfmcConnection {
  url = $state(loadSavedUrl())
  state = $state<ConnectionState>("disconnected")
  lastError = $state("")
  sessionGranted = $state<boolean | null>(null)
  serialConnected = $state(false)

  // Commanded vehicle state
  klem = $state<KlemLevel>("0")
  drivingMode = $state<DrivingModeValue>("stop")
  recording = $state(false)
  brightness = $state(0)
  contrast = $state(1)
  toggles = $state<TelemetryToggles>({
    battery: true,
    instant: true,
    imu: true,
    resourceMonitor: true,
  })

  // Nucleo & Brain telemetry
  batteryLvl = $state<number | null>(null)
  currentSpeed = $state<number | null>(null)
  currentSteer = $state<number | null>(null)
  instantConsumption = $state<number | null>(null)
  imuData = $state<ImuReading | null>(null)
  imuAck = $state<string | null>(null)
  resourceMonitor = $state<ResourceMonitorReading | null>(null)
  steeringLimits = $state<SteeringLimits>({ left: -25, right: 25 })
  aliveSignal = $state<boolean | null>(null)
  shutDownSignal = $state<string | null>(null)
  enableButton = $state<boolean | null>(null)
  warningSignal = $state<string | null>(null)
  stateChange = $state<string | null>(null)

  // Camera & perception
  cameraFrame = $state<string | null>(null)
  cameraFps = $state(0)
  laneKeeping = $state<number | null>(null)
  signal = $state<string | null>(null)
  location = $state<LocationReading | null>(null)

  // Raspberry Pi host metrics
  piCpu = $state<PiCpuStats>({ usage: 0, temp: 0 })
  piMemory = $state<number>(0)

  // Console logs
  consoleLogs = $state<ConsoleLogEntry[]>([])

  private socket: Socket | null = null
  private wakeSocket: WebSocket | null = null
  private logId = 0
  private frameTimestamps: number[] = []
  private lastWakeAttempt = 0

  private closeWakeSocket() {
    if (this.wakeSocket) {
      try {
        this.wakeSocket.close()
      } catch {
        // ignore
      }
      this.wakeSocket = null
    }
  }

  private wakeBrainIfNeeded() {
    // Stock BFMC quickstart's brain-monitor polls `netstat` every 5s for an ESTABLISHED
    // TCP connection on port 4200 before launching Brain (port 5005). A short HTTP fetch
    // closes too quickly to be caught; opening a WebSocket to Angular's dev-server on :4200
    // holds a real ESTABLISHED TCP socket long enough for brain-monitor to wake Brain,
    // without loading the Angular dashboard (so it never steals `session_access`).
    const now = Date.now()
    if (now - this.lastWakeAttempt < 8000) return
    this.lastWakeAttempt = now
    try {
      const parsed = new URL(this.url)
      const wsProtocol = parsed.protocol === "https:" ? "wss:" : "ws:"
      const wakeWsUrl = `${wsProtocol}//${parsed.hostname}:4200/ng-cli-ws`
      this.closeWakeSocket()
      const ws = new WebSocket(wakeWsUrl)
      this.wakeSocket = ws
      ws.onerror = () => {
        if (this.wakeSocket === ws) this.wakeSocket = null
      }
      ws.onclose = () => {
        if (this.wakeSocket === ws) this.wakeSocket = null
      }
      // Also fire a quick HTTP ping as fallback in case /ng-cli-ws isn't upgraded.
      const wakeHttpUrl = `${parsed.protocol}//${parsed.hostname}:4200/`
      void fetch(wakeHttpUrl, { mode: "no-cors", cache: "no-store" }).catch(() => {})
    } catch {
      // ignore invalid URL
    }
  }

  setUrl(nextUrl: string) {
    const cleaned = nextUrl.trim() || DEFAULT_BFMC_URL
    this.url = cleaned
    if (typeof window !== "undefined") {
      window.localStorage.setItem(STORAGE_URL_KEY, cleaned)
    }
    if (this.socket) {
      this.disconnect()
      this.connect()
    }
  }

  connect() {
    if (typeof window === "undefined") return
    if (this.socket) {
      this.socket.disconnect()
      this.socket = null
    }
    this.state = "connecting"
    this.lastError = ""
    this.sessionGranted = null

    const socket = io(this.url, {
      transports: ["polling", "websocket"],
      reconnection: true,
      reconnectionDelay: 1000,
      reconnectionDelayMax: 5000,
      timeout: 6000,
    })
    this.socket = socket

    socket.on("connect", () => {
      this.closeWakeSocket()
      this.state = "connected"
      this.lastError = ""
      this.sendMessage("SessionAccess", true)
      this.sendMessage("GetCurrentSerialConnectionState", true)
      this.sendMessage("RequestSteerLimits", true)
    })

    socket.on("disconnect", reason => {
      this.state = "disconnected"
      this.sessionGranted = null
      this.serialConnected = false
      if (reason && reason !== "io client disconnect") {
        this.lastError = `Disconnected: ${reason}`
      }
    })

    socket.on("connect_error", err => {
      this.state = "error"
      this.lastError = err?.message || "Cannot reach BFMC car"
      this.wakeBrainIfNeeded()
    })

    socket.on("session_access", (payload: { data?: boolean }) => {
      this.sessionGranted = Boolean(payload?.data)
      if (!this.sessionGranted) {
        this.lastError = "Session denied: another dashboard client is active"
      }
    })

    socket.on("heartbeat", () => {
      this.sendMessage("Heartbeat", "Heartbeat")
    })

    socket.on("heartbeat_disconnect", () => {
      this.sessionGranted = false
      this.lastError = "Session lost (heartbeat timeout)"
    })

    socket.on("current_serial_connection_state", (payload: { data?: boolean }) => {
      this.serialConnected = Boolean(payload?.data)
    })

    socket.on("SerialConnectionState", (payload: { value?: boolean }) => {
      this.serialConnected = Boolean(payload?.value)
    })

    socket.on("BatteryLvl", (payload: { value?: unknown }) => {
      const n = parseNumber(payload?.value)
      if (n !== null) this.batteryLvl = n
    })

    socket.on("CurrentSpeed", (payload: { value?: unknown }) => {
      const n = parseNumber(payload?.value)
      if (n !== null) this.currentSpeed = n
    })

    socket.on("CurrentSteer", (payload: { value?: unknown }) => {
      const n = parseNumber(payload?.value)
      if (n !== null) this.currentSteer = n
    })

    socket.on("InstantConsumption", (payload: { value?: unknown }) => {
      const n = parseNumber(payload?.value)
      if (n !== null) this.instantConsumption = n
    })

    socket.on("ImuData", (payload: { value?: unknown }) => {
      this.imuData = parseImu(payload?.value)
    })

    socket.on("ImuAck", (payload: { value?: unknown }) => {
      if (payload?.value != null) this.imuAck = String(payload.value)
    })

    socket.on("ResourceMonitor", (payload: { value?: unknown }) => {
      if (payload?.value && typeof payload.value === "object") {
        this.resourceMonitor = payload.value as ResourceMonitorReading
      } else if (typeof payload?.value === "string") {
        try {
          this.resourceMonitor = JSON.parse(payload.value)
        } catch {
          this.resourceMonitor = { raw: payload.value }
        }
      }
    })

    socket.on("SteeringLimits", (payload: { value?: Record<string, unknown> }) => {
      const val = payload?.value
      if (!val || typeof val !== "object") return
      const left = parseNumber(val.left ?? val.min ?? val.upperLimit)
      const right = parseNumber(val.right ?? val.max ?? val.lowerLimit)
      if (left !== null && right !== null) {
        this.steeringLimits = {
          left: Math.min(left, right),
          right: Math.max(left, right),
        }
      }
    })

    socket.on("AliveSignal", (payload: { value?: unknown }) => {
      this.aliveSignal = Boolean(payload?.value)
    })

    socket.on("ShutDownSignal", (payload: { value?: unknown }) => {
      if (payload?.value != null) this.shutDownSignal = String(payload.value)
    })

    socket.on("EnableButton", (payload: { value?: unknown }) => {
      this.enableButton = Boolean(payload?.value)
    })

    socket.on("WarningSignal", (payload: { value?: unknown }) => {
      if (payload?.value != null) this.warningSignal = String(payload.value)
    })

    socket.on("StateChange", (payload: { value?: unknown }) => {
      if (payload?.value != null) {
        const next = String(payload.value)
        this.stateChange = next
        const lower = next.toLowerCase()
        if (lower === "stop" || lower === "manual" || lower === "auto" || lower === "legacy") {
          this.drivingMode = lower
        }
      }
    })

    socket.on("serialCamera", (payload: { value?: string }) => {
      if (!payload?.value) return
      this.cameraFrame = `data:image/jpeg;base64,${payload.value}`
      const now = performance.now()
      this.frameTimestamps.push(now)
      while (this.frameTimestamps.length > 0 && now - this.frameTimestamps[0] > 1000) {
        this.frameTimestamps.shift()
      }
      this.cameraFps = this.frameTimestamps.length
    })

    socket.on("Recording", (payload: { value?: unknown }) => {
      this.recording = Boolean(payload?.value)
    })

    socket.on("LaneKeeping", (payload: { value?: unknown }) => {
      const n = parseNumber(payload?.value)
      if (n !== null) this.laneKeeping = n
    })

    socket.on("Signal", (payload: { value?: unknown }) => {
      if (payload?.value != null) this.signal = String(payload.value)
    })

    socket.on("Location", (payload: { value?: unknown }) => {
      if (payload?.value && typeof payload.value === "object") {
        this.location = payload.value as LocationReading
      }
    })

    socket.on("cpu_channel", (payload: { data?: { usage?: number; temp?: number } }) => {
      if (!payload?.data) return
      this.piCpu = {
        usage: Number(payload.data.usage ?? 0),
        temp: Number(payload.data.temp ?? 0),
      }
    })

    socket.on("memory_channel", (payload: { data?: number }) => {
      if (payload?.data != null) this.piMemory = Number(payload.data)
    })

    socket.on("console_log", (payload: { data?: string }) => {
      if (!payload?.data) return
      this.consoleLogs.push({
        id: ++this.logId,
        timestamp: Date.now(),
        text: String(payload.data).replace(ANSI_RE, ""),
      })
      if (this.consoleLogs.length > MAX_CONSOLE_LOGS) {
        this.consoleLogs.splice(0, this.consoleLogs.length - MAX_CONSOLE_LOGS)
      }
    })
  }

  disconnect() {
    this.closeWakeSocket()
    if (this.socket) {
      if (this.socket.connected) {
        this.sendMessage("SessionEnd", true)
      }
      this.socket.disconnect()
      this.socket = null
    }
    this.state = "disconnected"
    this.sessionGranted = null
    this.serialConnected = false
  }

  sendMessage(name: string, value: unknown) {
    if (!this.socket?.connected) return false
    this.socket.emit("message", JSON.stringify({ Name: name, Value: value }))
    return true
  }

  setKlem(level: KlemLevel) {
    this.klem = level
    this.sendMessage("Klem", level)
  }

  setDrivingMode(mode: DrivingModeValue) {
    this.drivingMode = mode
    this.sendMessage("DrivingMode", mode)
  }

  setSpeed(cmPerSec: number) {
    const clamped = Math.max(-50, Math.min(50, cmPerSec))
    // Brain/Nucleo expects SpeedMotor in mm/s (cm/s * 10, range -500..500)
    this.sendMessage("SpeedMotor", String(Math.round(clamped * 10)))
  }

  setSteer(degrees: number) {
    const min = this.steeringLimits.left
    const max = this.steeringLimits.right
    const clamped = Math.max(min, Math.min(max, degrees))
    // Brain/Nucleo expects SteerMotor in tenths of a degree (degrees * 10)
    this.sendMessage("SteerMotor", String(Math.round(clamped * 10)))
  }

  brake() {
    this.sendMessage("Brake", "0")
    this.sendMessage("SpeedMotor", "0")
  }

  emergencyStop() {
    this.brake()
    this.setDrivingMode("stop")
  }

  sendTimedControl(cmd: TimedControlCommand) {
    this.sendMessage("Control", {
      Time: String(cmd.Time),
      Speed: String(Math.round(cmd.Speed * 10)),
      Steer: String(Math.round(cmd.Steer * 10)),
    })
  }

  setRecord(enabled: boolean) {
    this.recording = enabled
    this.sendMessage("Record", enabled ? "1" : "0")
  }

  setBrightness(value: number) {
    this.brightness = value
    this.sendMessage("Brightness", String(value))
  }

  setContrast(value: number) {
    this.contrast = value
    this.sendMessage("Contrast", String(value))
  }

  setTelemetryToggle(key: keyof TelemetryToggles, enabled: boolean) {
    this.toggles[key] = enabled
    const messageMap: Record<keyof TelemetryToggles, string> = {
      battery: "ToggleBatteryLvl",
      instant: "ToggleInstant",
      imu: "ToggleImuData",
      resourceMonitor: "ToggleResourceMonitor",
    }
    this.sendMessage(messageMap[key], enabled ? "1" : "0")
  }

  clearConsole() {
    this.consoleLogs = []
  }
}

export const bfmc = new BfmcConnection()
