import type { DashboardComponent, Template } from "$lib/types"
import DriveJoystickWidget from "$lib/bfmc/DriveJoystickWidget.svelte"
import CarControlWidget from "$lib/bfmc/CarControlWidget.svelte"
import TimedMoveWidget from "$lib/bfmc/TimedMoveWidget.svelte"
import CameraWidget from "$lib/bfmc/CameraWidget.svelte"
import TelemetryWidget from "$lib/bfmc/TelemetryWidget.svelte"
import ImuWidget from "$lib/bfmc/ImuWidget.svelte"
import PiSystemWidget from "$lib/bfmc/PiSystemWidget.svelte"
import ConsoleWidget from "$lib/bfmc/ConsoleWidget.svelte"
import GamepadWidget from "$lib/widgets/GamepadWidget.svelte"
import StatusNavlet from "$lib/bfmc/StatusNavlet.svelte"
import BatteryNavlet from "$lib/bfmc/BatteryNavlet.svelte"
import PiNavlet from "$lib/bfmc/PiNavlet.svelte"
import WorkspacesNavlet from "$lib/navlets/WorkspacesNavlet.svelte"

export const components: DashboardComponent[] = [
  { id: "bfmc-drive", name: "Manual Drive Joystick", type: "widget", component: DriveJoystickWidget, minW: 4, minH: 4 },
  { id: "bfmc-control", name: "Car Power (KL) & Mode", type: "widget", component: CarControlWidget, minW: 4, minH: 3 },
  { id: "bfmc-timed", name: "Timed Move", type: "widget", component: TimedMoveWidget, minW: 4, minH: 3 },
  { id: "bfmc-camera", name: "BFMC Camera", type: "widget", component: CameraWidget, minW: 5, minH: 4 },
  { id: "bfmc-telemetry", name: "Nucleo Telemetry", type: "widget", component: TelemetryWidget, minW: 4, minH: 3 },
  { id: "bfmc-imu", name: "IMU & Localization", type: "widget", component: ImuWidget, minW: 4, minH: 3 },
  { id: "bfmc-pi", name: "Pi & Nucleo Resources", type: "widget", component: PiSystemWidget, minW: 4, minH: 3 },
  { id: "bfmc-console", name: "Brain Console", type: "widget", component: ConsoleWidget, minW: 4, minH: 3 },
  { id: "gamepad", name: "Gamepad", type: "widget", component: GamepadWidget, minW: 4, minH: 4 },
  { id: "status", name: "Car Status", type: "navlet", component: StatusNavlet },
  { id: "battery", name: "Battery", type: "navlet", component: BatteryNavlet },
  { id: "pi", name: "Pi Stats", type: "navlet", component: PiNavlet },
  { id: "workspaces", name: "Workspaces", type: "navlet", component: WorkspacesNavlet },
]

export function getComponent(id: string, type?: "widget" | "navlet"): DashboardComponent | undefined {
  return components.find((c) => c.id === id && (!type || c.type === type))
}

export function getComponents(type?: "widget" | "navlet"): DashboardComponent[] {
  return type ? components.filter((c) => c.type === type) : components
}

export const templates: Template[] = [
  {
    name: "BFMC Drive",
    navlets: [
      { navletID: "status" },
      { navletID: "battery" },
      { navletID: "pi" },
      { navletID: "workspaces" },
    ],
    widgets: [
      { x: 0, y: 0, w: 4, h: 6, widgets: [{ widgetID: "bfmc-drive" }] },
      { x: 4, y: 0, w: 5, h: 4, widgets: [{ widgetID: "bfmc-camera" }] },
      { x: 4, y: 4, w: 5, h: 2, widgets: [{ widgetID: "bfmc-timed" }] },
      { x: 9, y: 0, w: 3, h: 3, widgets: [{ widgetID: "bfmc-control" }] },
      { x: 9, y: 3, w: 3, h: 3, widgets: [{ widgetID: "bfmc-telemetry" }] },
      { x: 12, y: 0, w: 4, h: 3, widgets: [{ widgetID: "bfmc-imu" }] },
      { x: 12, y: 3, w: 4, h: 3, widgets: [{ widgetID: "bfmc-pi" }] },
      { x: 16, y: 0, w: 8, h: 6, widgets: [{ widgetID: "bfmc-console" }] },
    ],
  },
  {
    name: "BFMC Telemetry",
    navlets: [
      { navletID: "status" },
      { navletID: "battery" },
      { navletID: "pi" },
      { navletID: "workspaces" },
    ],
    widgets: [
      { x: 0, y: 0, w: 6, h: 4, widgets: [{ widgetID: "bfmc-camera" }] },
      { x: 0, y: 4, w: 6, h: 2, widgets: [{ widgetID: "bfmc-telemetry" }] },
      { x: 6, y: 0, w: 6, h: 3, widgets: [{ widgetID: "bfmc-imu" }] },
      { x: 6, y: 3, w: 6, h: 3, widgets: [{ widgetID: "bfmc-console" }] },
    ],
  },
]
