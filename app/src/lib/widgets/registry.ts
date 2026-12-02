import type { DashboardComponent, Template } from "$lib/types"
import EmergencyWidget from "$lib/rover/EmergencyWidget.svelte"
import GamepadWidget from "$lib/widgets/GamepadWidget.svelte"
import JoystickWidget from "$lib/rover/JoystickWidget.svelte"
import ThrottleBarWidget from "$lib/rover/ThrottleBarWidget.svelte"
import SteeringBarWidget from "$lib/rover/SteeringBarWidget.svelte"
import JoystickSingleWidget from "$lib/rover/JoystickSingleWidget.svelte"
import ZedMapWidget from "$lib/rover/ZedMapWidget.svelte"
import WheelsWidget from "$lib/rover/WheelsWidget.svelte"
import RtkWidget from "$lib/rover/RtkWidget.svelte"
import RtkMapWidget from "$lib/rover/RtkMapWidget.svelte"
import ZedVideoWidget from "$lib/rover/ZedVideoWidget.svelte"
import OakCamerasWidget from "$lib/rover/OakCamerasWidget.svelte"
import D435CameraWidget from "$lib/rover/D435CameraWidget.svelte"
import KinovaViewWidget from "$lib/rover/KinovaViewWidget.svelte"
import KinovaControlsWidget from "$lib/rover/KinovaControlsWidget.svelte"
import StatusNavlet from "$lib/rover/StatusNavlet.svelte"
import BmsWidget from "$lib/rover/BmsWidget.svelte"
import BmsNavlet from "$lib/rover/BmsNavlet.svelte"
import WorkspacesNavlet from "$lib/navlets/WorkspacesNavlet.svelte"
import SystemStatsWidget from "$lib/system/SystemStatsWidget.svelte"
import TemperatureNavlet from "$lib/system/TemperatureNavlet.svelte"
import CpuNavlet from "$lib/system/CpuNavlet.svelte"
import GpuNavlet from "$lib/system/GpuNavlet.svelte"
import MemoryNavlet from "$lib/system/MemoryNavlet.svelte"
import StorageNavlet from "$lib/system/StorageNavlet.svelte"
import DiskIoNavlet from "$lib/system/DiskIoNavlet.svelte"
import UptimeNavlet from "$lib/system/UptimeNavlet.svelte"
export const components: DashboardComponent[] = [
  { id: "emergency", name: "E-stop", type: "widget", component: EmergencyWidget, minW: 3, minH: 3 },
  { id: "joystick", name: "Joystick (Bars)", type: "widget", component: JoystickWidget, minW: 4, minH: 4 },
  { id: "joystick-throttle", name: "Throttle Bar", type: "widget", component: ThrottleBarWidget, minW: 2, minH: 4 },
  { id: "joystick-steer", name: "Steering Bar", type: "widget", component: SteeringBarWidget, minW: 4, minH: 2 },
  { id: "joystick-single", name: "Joystick (Single)", type: "widget", component: JoystickSingleWidget, minW: 4, minH: 4 },
  { id: "minimap", name: "ZED Map / Pose", type: "widget", component: ZedMapWidget, minW: 6, minH: 5 },
  { id: "motors", name: "Wheel / Controller Status", type: "widget", component: WheelsWidget, minW: 6, minH: 4 },
  { id: "rtk", name: "RTK Position", type: "widget", component: RtkWidget, minW: 5, minH: 4 },
  { id: "rtk-map", name: "RTK Map (Offline)", type: "widget", component: RtkMapWidget, minW: 7, minH: 6 },
  { id: "bms", name: "Battery (BMS)", type: "widget", component: BmsWidget, minW: 4, minH: 3 },
  { id: "zed-video", name: "ZED Color / Depth", type: "widget", component: ZedVideoWidget, minW: 5, minH: 4 },
  { id: "oak-cameras", name: "OAK-D Cameras (3)", type: "widget", component: OakCamerasWidget, minW: 6, minH: 5 },
  { id: "d435-camera", name: "D435 Gripper Camera", type: "widget", component: D435CameraWidget, minW: 5, minH: 4 },
  { id: "kinova-view", name: "Kinova 3D / IK Target", type: "widget", component: KinovaViewWidget, minW: 6, minH: 5 },
  { id: "kinova-controls", name: "Kinova Manual / IK", type: "widget", component: KinovaControlsWidget, minW: 7, minH: 6 },
  { id: "gamepad", name: "Xbox Controller", type: "widget", component: GamepadWidget, minW: 5, minH: 4 },
  { id: "system-stats", name: "System Stats", type: "widget", component: SystemStatsWidget, minW: 5, minH: 5 },
  { id: "status", name: "Status", type: "navlet", component: StatusNavlet },
  { id: "battery", name: "Battery voltage", type: "navlet", component: BmsNavlet },
  { id: "workspaces", name: "Workspaces", type: "navlet", component: WorkspacesNavlet },
  { id: "temperature", name: "Temperature", type: "navlet", component: TemperatureNavlet },
  { id: "cpu", name: "CPU", type: "navlet", component: CpuNavlet },
  { id: "gpu", name: "GPU", type: "navlet", component: GpuNavlet },
  { id: "memory", name: "Memory", type: "navlet", component: MemoryNavlet },
  { id: "storage", name: "Storage", type: "navlet", component: StorageNavlet },
  { id: "disk-io", name: "Disk I/O", type: "navlet", component: DiskIoNavlet },
  { id: "uptime", name: "Uptime", type: "navlet", component: UptimeNavlet },
]

// Each workspace is 12 x 6 cells (the canvas is 3 x 2 workspaces). Every widget sits entirely
// inside one workspace, and each template fills the workspaces it uses without gaps.
export const templates: Template[] = [
  {
    name: "Rover Overview",
    navlets: [
      { navletID: "status" },
      { navletID: "battery" },
      { navletID: "workspaces" },
      { navletID: "temperature" },
      { navletID: "cpu" },
      { navletID: "gpu" },
      { navletID: "memory" },
      { navletID: "storage" },
    ],
    widgets: [
      { x: 0, y: 0, w: 4, h: 6, widgets: [{ widgetID: "joystick" }] },
      { x: 4, y: 0, w: 8, h: 6, widgets: [{ widgetID: "minimap" }] },
      { x: 12, y: 0, w: 8, h: 6, widgets: [{ widgetID: "motors" }] },
      { x: 20, y: 0, w: 4, h: 3, widgets: [{ widgetID: "emergency" }] },
      { x: 20, y: 3, w: 4, h: 3, widgets: [{ widgetID: "bms" }] },
      { x: 24, y: 0, w: 6, h: 6, widgets: [{ widgetID: "gamepad" }] },
      { x: 30, y: 0, w: 6, h: 6, widgets: [{ widgetID: "joystick-single" }] },
      { x: 0, y: 6, w: 6, h: 6, widgets: [{ widgetID: "zed-video" }] },
      { x: 6, y: 6, w: 6, h: 6, widgets: [{ widgetID: "rtk" }] },
      { x: 12, y: 6, w: 12, h: 6, widgets: [{ widgetID: "oak-cameras" }] },
      { x: 24, y: 6, w: 6, h: 6, widgets: [{ widgetID: "kinova-view" }] },
      { x: 30, y: 6, w: 6, h: 6, widgets: [{ widgetID: "d435-camera" }] },
    ],
  },
  {
    name: "Arm and Sensors",
    navlets: [
      { navletID: "status" },
      { navletID: "battery" },
      { navletID: "workspaces" },
      { navletID: "temperature" },
      { navletID: "cpu" },
      { navletID: "gpu" },
      { navletID: "memory" },
      { navletID: "storage" },
    ],
    widgets: [
      { x: 0, y: 0, w: 6, h: 6, widgets: [{ widgetID: "kinova-view" }] },
      { x: 6, y: 0, w: 6, h: 6, widgets: [{ widgetID: "d435-camera" }] },
      { x: 12, y: 0, w: 6, h: 6, widgets: [{ widgetID: "rtk" }] },
      { x: 18, y: 0, w: 6, h: 6, widgets: [{ widgetID: "zed-video" }] },
      { x: 24, y: 0, w: 12, h: 6, widgets: [{ widgetID: "rtk-map" }] },
      { x: 0, y: 6, w: 12, h: 6, widgets: [{ widgetID: "oak-cameras" }] },
      { x: 12, y: 6, w: 6, h: 6, widgets: [{ widgetID: "minimap" }] },
      { x: 18, y: 6, w: 6, h: 6, widgets: [{ widgetID: "motors" }] },
      { x: 24, y: 6, w: 4, h: 3, widgets: [{ widgetID: "emergency" }] },
      { x: 24, y: 9, w: 4, h: 3, widgets: [{ widgetID: "bms" }] },
      { x: 28, y: 6, w: 8, h: 6, widgets: [{ widgetID: "gamepad" }] },
    ],
  },
  {
    name: "Driving Focus",
    navlets: [
      { navletID: "status" },
      { navletID: "battery" },
      { navletID: "workspaces" },
      { navletID: "temperature" },
      { navletID: "cpu" },
      { navletID: "gpu" },
      { navletID: "memory" },
      { navletID: "storage" },
    ],
    widgets: [
      { x: 0, y: 0, w: 6, h: 6, widgets: [{ widgetID: "joystick" }] },
      { x: 6, y: 0, w: 6, h: 6, widgets: [{ widgetID: "minimap" }] },
      { x: 12, y: 0, w: 12, h: 6, widgets: [{ widgetID: "motors" }] },
      { x: 24, y: 0, w: 4, h: 3, widgets: [{ widgetID: "emergency" }] },
      { x: 24, y: 3, w: 4, h: 3, widgets: [{ widgetID: "bms" }] },
      { x: 28, y: 0, w: 8, h: 6, widgets: [{ widgetID: "gamepad" }] },
      { x: 0, y: 6, w: 6, h: 6, widgets: [{ widgetID: "zed-video" }] },
      { x: 6, y: 6, w: 6, h: 6, widgets: [{ widgetID: "rtk" }] },
      { x: 12, y: 6, w: 12, h: 6, widgets: [{ widgetID: "oak-cameras" }] },
      { x: 24, y: 6, w: 6, h: 6, widgets: [{ widgetID: "d435-camera" }] },
      { x: 30, y: 6, w: 6, h: 6, widgets: [{ widgetID: "kinova-view" }] },
    ],
  },
]

export function getComponent(id: string, type?: "widget" | "navlet") {
  return components.find((component) => component.id === id && (!type || component.type === type))
}

export function getComponents(type: "widget" | "navlet") {
  return components.filter((component) => component.type === type)
}
