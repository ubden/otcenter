import type { DeviceStatus, Model } from '../api/types.ts'
import { isPart, isRow } from '../technical/resolve.ts'
import type { Face } from '../technical/types.ts'
import { abb } from './abb.ts'
import { boards } from './boards.ts'
import { delta } from './delta.ts'
import { deltaHmi } from './delta-hmi.ts'
import { esp } from './esp.ts'
import { bodyColor, drawConnections, drawSide, faceSize, inkFor, inkOn, type Placed } from './faces.ts'
import { fatek } from './fatek.ts'
import { generic, unknown } from './generic.ts'
import { DARK, type Lamps, type Scene, type Template, type Terminals, withParts, withTerminals } from './kit.ts'
import { ls } from './ls.ts'
import { mitsubishi } from './mitsubishi.ts'
import { omron } from './omron.ts'
import { raspberry } from './raspberry.ts'
import { raspberryIndustrial } from './raspberry-industrial.ts'
import { rockwell } from './rockwell.ts'
import { schneider } from './schneider.ts'
import { shelly } from './shelly.ts'
import { siemensHmi } from './siemens-hmi.ts'
import { siemensPlc } from './siemens-plc.ts'
import { software } from './software.ts'
import { sonoff } from './sonoff.ts'
import { weintek } from './weintek.ts'
import { zigbeeCoordinators } from './zigbee-coordinators.ts'
import { zigbeeDevices } from './zigbee-devices.ts'

export { faceSize, knowsPlaces, type Placed } from './faces.ts'
export type { Lamps, PartKind, Terminals } from './kit.ts'

export const templates: Record<string, Template> = {
  ...generic,
  ...siemensPlc,
  ...siemensHmi,
  ...rockwell,
  ...mitsubishi,
  ...omron,
  ...schneider,
  ...delta,
  ...deltaHmi,
  ...abb,
  ...ls,
  ...fatek,
  ...weintek,
  ...boards,
  ...esp,
  ...raspberry,
  ...raspberryIndustrial,
  ...shelly,
  ...software,
  ...sonoff,
  ...zigbeeCoordinators,
  ...zigbeeDevices,
}

/** Lamps of a healthy running device, for the library. */
export const SHOWCASE: Lamps = { power: true, run: true, stop: false, error: false, warning: false, link: true }

/** Lights only what the device itself reported. */
export function lampsFrom(s: DeviceStatus | undefined): Lamps {
  if (!s || s.condition === 'offline') return DARK
  const mode = s.mode
  return {
    power: true,
    link: true,
    run: mode === 'run' || mode === 'monitor' || mode === 'startup',
    stop: mode === 'stop' || mode === 'program' || mode === 'pause',
    error: s.condition === 'fault',
    warning: s.condition === 'warning' && s.diagnostics.length + s.told.warnings.length > 0,
  }
}

/** Stands around the body so that rail clips and shadows are not cut off. */
export const MARGIN = 3

export function drawDevice(model: Model, lamps: Lamps): string {
  const { width: w, height: h } = model.size
  const scene: Scene = {
    w,
    h,
    model,
    lamps,
    param: <T>(key: string, fallback: T) => (model.drawing.params[key] ?? fallback) as T,
    shadow: { top: 0, r: 2 },
  }
  const art = (templates[model.drawing.template] ?? unknown)(scene)
  const { top, r } = scene.shadow
  const m = MARGIN
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-m} ${-m} ${w + 2 * m} ${h + 2 * m}" width="${w + 2 * m}mm" height="${h + 2 * m}mm"` +
    ` font-family="Arial,Helvetica,'Liberation Sans',sans-serif">` +
    `<rect x="0.8" y="${top + 1.4}" width="${w}" height="${h - top}" rx="${r}" opacity="0.18"/>${art}</svg>`
  )
}

/** The drawing with its lamps, sockets and display as named elements, to put into a page. */
export const drawParts = (model: Model, lamps: Lamps) => withParts(() => drawDevice(model, lamps))

/**
 * One side of the device with everything that is connected there, each as an element with the id of
 * its connection. On the front only that is added which the drawing does not show by itself.
 */
export function drawFace(model: Model, face: Face, list: Placed[]): string {
  const front = drawDevice(model, SHOWCASE)
  const color = bodyColor(front)
  const own = list.filter((c) => c.face === face && !isPart(c.at) && !isRow(c))
  return withParts(() => {
    const { w, h } = faceSize(model, face)
    const more = drawConnections(own, { w, h }, face === 'front' ? inkOn(color) : inkFor(model, color))
    if (face === 'front') return drawDevice(model, SHOWCASE).replace(/<\/svg>$/, `${more}</svg>`)
    const m = MARGIN
    return (
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-m} ${-m} ${w + 2 * m} ${h + 2 * m}"` +
      ` font-family="Arial,Helvetica,'Liberation Sans',sans-serif">${drawSide(model, face, color, own)}${more}</svg>`
    )
  }, true)
}

/** Programs stand in the library like devices, but the size of their window says nothing. */
const PROGRAMS = ['openjs-node-red', 'zigbee2mqtt-bridge', 'mitsubishi-got-softgot']
export const isProgram = (model: Model) => PROGRAMS.includes(model.drawing.template)
/** Whether there is anything to look at closely: these programs have neither sockets nor fault codes. */
export const hasDetails = (model: Model) => !PROGRAMS.slice(0, 2).includes(model.drawing.template)

/** How many parts of each kind the front has. */
export function frontParts(model: Model): Record<string, number> {
  const out: Record<string, number> = {}
  for (const [, kind] of drawParts(model, DARK).matchAll(/<g data-part="(\w+)"/g)) out[kind!] = (out[kind!] ?? 0) + 1
  return out
}

/** The same with the lamps of these inputs and outputs lit; `data-io` tells which one a lamp belongs to. */
export const drawFront = (model: Model, lamps: Lamps, on: Terminals) => withTerminals(on, () => drawParts(model, lamps))

/** How many inputs and outputs have a lamp of their own on the front. */
export function frontLamps(model: Model): { in: number; out: number } {
  const art = drawFront(model, DARK, { in: new Set(), out: new Set() })
  const count = (side: keyof Terminals) => new Set(art.match(new RegExp(`data-io="${side}-\\d+"`, 'g'))).size
  return { in: count('in'), out: count('out') }
}

/** What a lamp stands for, as far as OTCenter reads it from the device. */
export type Signal = keyof Lamps
const SIGNALS: Signal[] = ['error', 'warning', 'stop', 'run', 'link', 'power']

/**
 * The signals behind each lamp, in the order of the drawing. Found by switching them on
 * one by one, so it holds for every template. An empty list is a lamp OTCenter cannot
 * read, such as those of the inputs and outputs.
 */
export function lampSignals(model: Model): Signal[][] {
  // Compares the whole lamp: some change their colour instead of going out.
  const lit = (lamps: Lamps) => drawParts(model, lamps).match(/<g data-part="lamp".*?<\/g>/g) ?? []
  const dark = lit(DARK)
  const powered = lit({ ...DARK, power: true })
  const out: Signal[][] = dark.map(() => [])
  for (const s of SIGNALS) {
    // Some fronts light nothing at all without power.
    const [before, after] = s === 'power' ? [dark, powered] : [powered, lit({ ...DARK, power: true, [s]: true })]
    if (before.length !== dark.length || after.length !== dark.length) return dark.map(() => [])
    for (const [i, x] of after.entries()) if (x !== before[i]) out[i]?.push(s)
  }
  return out
}

const cache = new Map<string, string>()
// Some fronts show the name, and that can depend on the language.
const keyOf = (model: Model, lamps: Lamps) => `${model.id}|${model.name}|${Object.values(lamps).map(Number).join('')}`

/** Whether the drawing is there already, so that it costs nothing to show it. */
export const isDrawn = (model: Model, lamps: Lamps) => cache.has(keyOf(model, lamps))

/**
 * The drawing as an image address. Equal devices share one image, which keeps
 * a plant view with hundreds of devices fast.
 */
export function deviceImage(model: Model, lamps: Lamps): string {
  const key = keyOf(model, lamps)
  let url = cache.get(key)
  if (!url) {
    url = `data:image/svg+xml,${encodeURIComponent(drawDevice(model, lamps))}`
    cache.set(key, url)
  }
  return url
}
