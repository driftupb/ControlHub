import { bfmc } from "./bfmc-connection.svelte"

export type DriveSource = "joystick" | "keyboard" | "gamepad" | null

class BfmcDriveController {
  // Normalized -1..1 demands
  throttle = $state(0)
  steering = $state(0)
  speedCap = $state(50) // cm/s (car max is 50 cm/s)
  activeSource = $state<DriveSource>(null)
  braking = $state(false)

  // Commanded physical targets
  targetSpeed = $derived(Math.round(this.throttle * this.speedCap))
  targetSteer = $derived.by(() => {
    const { left, right } = bfmc.steeringLimits
    const limit = this.steering < 0 ? Math.abs(left) : Math.abs(right)
    return Math.round(this.steering * limit)
  })

  private lastSentSpeed = Number.NaN
  private lastSentSteer = Number.NaN
  private timer: ReturnType<typeof setInterval> | null = null
  private keys = new Set<string>()

  start() {
    if (this.timer !== null) return
    this.timer = setInterval(() => this.tick(), 50) // 20 Hz
    if (typeof window !== "undefined") {
      window.addEventListener("keydown", this.onKeyDown)
      window.addEventListener("keyup", this.onKeyUp)
      window.addEventListener("blur", this.onBlur)
    }
  }

  stop() {
    if (this.timer !== null) {
      clearInterval(this.timer)
      this.timer = null
    }
    if (typeof window !== "undefined") {
      window.removeEventListener("keydown", this.onKeyDown)
      window.removeEventListener("keyup", this.onKeyUp)
      window.removeEventListener("blur", this.onBlur)
    }
    this.keys.clear()
    this.releaseAll()
  }

  setSpeedCap(cap: number) {
    this.speedCap = Math.max(10, Math.min(50, Math.round(cap)))
  }

  setJoystick(throttle: number, steering: number) {
    this.activeSource = "joystick"
    this.braking = false
    this.throttle = Math.max(-1, Math.min(1, throttle))
    this.steering = Math.max(-1, Math.min(1, steering))
  }

  releaseJoystick() {
    if (this.activeSource === "joystick") {
      this.activeSource = null
      this.throttle = 0
      this.steering = 0
      this.flushZero()
    }
  }

  setGamepad(throttle: number, steering: number) {
    if (this.activeSource === "joystick") return
    this.activeSource = "gamepad"
    this.braking = false
    this.throttle = Math.max(-1, Math.min(1, throttle))
    this.steering = Math.max(-1, Math.min(1, steering))
  }

  releaseGamepad() {
    if (this.activeSource === "gamepad") {
      this.activeSource = null
      this.throttle = 0
      this.steering = 0
      this.flushZero()
    }
  }

  brakeNow() {
    this.braking = true
    this.throttle = 0
    this.activeSource = null
    this.lastSentSpeed = 0
    bfmc.brake()
  }

  emergencyStop() {
    this.braking = true
    this.throttle = 0
    this.steering = 0
    this.activeSource = null
    this.lastSentSpeed = 0
    this.lastSentSteer = 0
    bfmc.emergencyStop()
  }

  releaseAll() {
    this.throttle = 0
    this.steering = 0
    this.activeSource = null
    this.flushZero()
  }

  private flushZero() {
    if (bfmc.state !== "connected") return
    bfmc.setSpeed(0)
    bfmc.setSteer(0)
    this.lastSentSpeed = 0
    this.lastSentSteer = 0
  }

  private tick() {
    if (bfmc.state !== "connected") return
    if (this.activeSource === "keyboard") {
      this.updateFromKeys()
    }
    if (this.braking) return

    const speed = Math.round(this.throttle * this.speedCap)
    const { left, right } = bfmc.steeringLimits
    const limit = this.steering < 0 ? Math.abs(left) : Math.abs(right)
    const steer = Math.round(this.steering * limit)
    if (speed !== this.lastSentSpeed) {
      bfmc.setSpeed(speed)
      this.lastSentSpeed = speed
    }
    if (steer !== this.lastSentSteer) {
      bfmc.setSteer(steer)
      this.lastSentSteer = steer
    }
  }

  private isTypingTarget(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false
    const tag = target.tagName
    return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable
  }

  private onKeyDown = (e: KeyboardEvent) => {
    if (this.isTypingTarget(e.target)) return
    const key = e.key.toLowerCase()
    if (key === " ") {
      e.preventDefault()
      this.brakeNow()
      return
    }
    if (key === "w" || key === "a" || key === "s" || key === "d" || key === "arrowup" || key === "arrowdown" || key === "arrowleft" || key === "arrowright") {
      this.keys.add(key)
      if (this.activeSource !== "joystick") {
        this.activeSource = "keyboard"
        this.braking = false
        this.updateFromKeys()
      }
    }
  }

  private onKeyUp = (e: KeyboardEvent) => {
    const key = e.key.toLowerCase()
    if (this.keys.delete(key) && this.activeSource === "keyboard") {
      this.updateFromKeys()
      if (this.keys.size === 0) {
        this.activeSource = null
      }
    }
  }

  private onBlur = () => {
    this.keys.clear()
    this.releaseAll()
  }

  private updateFromKeys() {
    const fwd = this.keys.has("w") || this.keys.has("arrowup") ? 1 : 0
    const rev = this.keys.has("s") || this.keys.has("arrowdown") ? 1 : 0
    const left = this.keys.has("a") || this.keys.has("arrowleft") ? 1 : 0
    const right = this.keys.has("d") || this.keys.has("arrowright") ? 1 : 0
    this.throttle = fwd - rev
    this.steering = right - left
  }
}

export const bfmcDrive = new BfmcDriveController()
