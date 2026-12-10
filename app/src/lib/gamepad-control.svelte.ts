import { bfmcDrive } from "$lib/bfmc/bfmc-drive.svelte"

export const gamepadState = $state({
  connected: false,
  id: "No gamepad connected",
  axes: [0, 0, 0, 0] as number[],
  buttons: Array.from({ length: 17 }, () => false) as boolean[],
})

let frame: number | null = null
let lastStop = false
let controlling = false
let requireRelease = true

const DEADZONE = 0.12

function applyDeadzone(value: number): number {
  if (Math.abs(value) < DEADZONE) return 0
  return Math.sign(value) * ((Math.abs(value) - DEADZONE) / (1 - DEADZONE))
}

function sameList<T>(a: readonly T[], b: readonly T[]): boolean {
  return a.length === b.length && a.every((v, i) => v === b[i])
}

export function releaseGamepad() {
  if (controlling) bfmcDrive.releaseGamepad()
  controlling = false
  requireRelease = true
}

function poll() {
  const pad = Array.from(navigator.getGamepads?.() ?? []).find(p => p?.connected)
  if (gamepadState.connected !== Boolean(pad)) gamepadState.connected = Boolean(pad)
  const id = pad?.id ?? "No gamepad connected"
  if (gamepadState.id !== id) gamepadState.id = id
  const axes = Array.from(pad?.axes ?? [0, 0, 0, 0])
  if (!sameList(gamepadState.axes, axes)) gamepadState.axes = axes
  const buttons = Array.from(pad?.buttons ?? [], b => b.pressed)
  if (!sameList(gamepadState.buttons, buttons)) gamepadState.buttons = buttons

  if (!pad || document.hidden || !document.hasFocus()) {
    releaseGamepad()
    lastStop = false
  } else {
    // Standard Xbox-style mapping:
    // Left stick X (axis 0) = steer
    // Right trigger (button 7) - Left trigger (button 6) OR Left stick Y (axis 1) = throttle
    // Left bumper (button 4) = deadman, B (button 1) = brake / E-stop
    const deadman = Boolean(pad.buttons[4]?.pressed || pad.buttons[5]?.pressed)
    const stopPressed = Boolean(pad.buttons[1]?.pressed)
    if (stopPressed && !lastStop) {
      releaseGamepad()
      bfmcDrive.emergencyStop()
    }
    lastStop = stopPressed

    if (!deadman) {
      releaseGamepad()
      requireRelease = false
    } else if (!requireRelease && !stopPressed) {
      const steer = applyDeadzone(axes[0] ?? 0)
      const rt = pad.buttons[7]?.value ?? 0
      const lt = pad.buttons[6]?.value ?? 0
      const triggerThrottle = rt - lt
      const stickThrottle = applyDeadzone(-(axes[1] ?? 0))
      const throttle = Math.abs(triggerThrottle) > 0.05 ? triggerThrottle : stickThrottle
      controlling = true
      bfmcDrive.setGamepad(throttle, steer)
    }
  }

  frame = requestAnimationFrame(poll)
}

export function startGamepad() {
  if (frame === null) {
    requireRelease = true
    poll()
  }
}

export function stopGamepad() {
  if (frame !== null) cancelAnimationFrame(frame)
  frame = null
  releaseGamepad()
}
