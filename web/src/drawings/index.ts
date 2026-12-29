import type { DeviceStatus, Model } from '../api/types.ts'
import { abb } from './abb.ts'
import { delta } from './delta.ts'
import { deltaHmi } from './delta-hmi.ts'
import { fatek } from './fatek.ts'
import { generic, unknown } from './generic.ts'
import { DARK, type Lamps, type Scene, type Template } from './kit.ts'
import { ls } from './ls.ts'
import { mitsubishi } from './mitsubishi.ts'
import { omron } from './omron.ts'
import { rockwell } from './rockwell.ts'
import { schneider } from './schneider.ts'
import { siemensHmi } from './siemens-hmi.ts'
import { siemensPlc } from './siemens-plc.ts'
import { weintek } from './weintek.ts'

export type { Lamps } from './kit.ts'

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
    warning: s.condition === 'warning' && s.diagnostics.length > 0,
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

const cache = new Map<string, string>()

/**
 * The drawing as an image address. Equal devices share one image, which keeps
 * a plant view with hundreds of devices fast.
 */
export function deviceImage(model: Model, lamps: Lamps): string {
  const key = `${model.id}|${Object.values(lamps).map(Number).join('')}`
  let url = cache.get(key)
  if (!url) {
    url = `data:image/svg+xml,${encodeURIComponent(drawDevice(model, lamps))}`
    cache.set(key, url)
  }
  return url
}
