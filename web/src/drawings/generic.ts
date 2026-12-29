import {
  box,
  button,
  cardSlot,
  cover,
  each,
  group,
  housing,
  label,
  led,
  ledColumn,
  portCount,
  railClip,
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  statusLeds,
  type Template,
  terminals,
  usb,
  vents,
} from './kit.ts'

/** Panel with an even frame; most operator panels without keys look like this. */
export function plainPanel(
  s: Scene,
  o: { frame?: string; glass?: string; accent?: string; mono?: boolean; name?: string; lamp?: boolean } = {},
) {
  const { w, h, model, lamps } = s
  const { frame = '#3A4046', glass = '#14181B', name = '' } = o
  const inches = model.screen?.inches ?? Math.hypot(w, h) / 32
  const ratio = (model.screen?.px_width ?? 16) / (model.screen?.px_height ?? 9)
  let sh = (inches * 25.4) / Math.hypot(ratio, 1)
  let sw = sh * ratio
  const fit = Math.min(1, (w * 0.94) / sw, (h * 0.88) / sh)
  sw *= fit
  sh *= fit
  const x = (w - sw) / 2
  const y = (h - sh) / 2
  const rim = Math.min(3, x * 0.5, y * 0.5)
  return (
    housing(0, 0, w, h, frame, 3) +
    box(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, { fill: glass, r: 1 }) +
    screen(x, y, sw, sh, lamps.link, { mono: o.mono, accent: o.accent }) +
    label(x, y - rim - (y - rim) * 0.32, name, {
      size: Math.min(4.2, (y - rim) * 0.5),
      color: '#E8ECEF',
      weight: 600,
      max: sw * 0.7,
    }) +
    (o.lamp === false ? '' : led(w - x, (y - rim) / 2, lamps.power, 'green', { r: Math.min(1.1, y * 0.12) }))
  )
}

const plc: Template = ({ w, h, model, lamps, param }) => {
  const modular = param('modular', false)
  const leds = statusLeds(['PWR', 'RUN', 'STOP', 'ERR'], lamps)
  if (modular) {
    return (
      housing(0, 0, w, h, '#454D54') +
      label(w / 2, 8, 'PLC', { size: 5, anchor: 'middle', color: '#F1F4F6', weight: 700 }) +
      recess(5, 13, w - 10, 30, '#2A3035') +
      ledColumn(11, 19, 6, leds, { size: 3, color: '#DDE3E7', r: 1.2 }) +
      cover(5, 48, w - 10, h - 54, '#525B63') +
      rj45(w / 2 - 7, 56, { link: lamps.link }) +
      rj45(w / 2 - 7, 74, { link: lamps.link }) +
      terminals(8, h - 24, Math.floor((w - 16) / 6), { pitch: 6, height: 9, type: 'plug' })
    )
  }
  const count = Math.floor((w - 12) / 6)
  return (
    railClip(w * 0.25, -1.6) +
    railClip(w * 0.65, -1.6) +
    housing(0, 0, w, h, '#4A535A') +
    terminals(6, 4, count, { pitch: 6, height: 11 }) +
    terminals(6, h - 15, count, { pitch: 6, height: 11 }) +
    box(4, 19, w - 8, h - 38, { fill: '#D5DADD', r: 1.2, stroke: '#0B0F12', sw: 0.25 }) +
    ledColumn(12, 28, 6.4, leds, { size: 3.2, color: '#2A3137', r: 1.3 }) +
    label(w * 0.36, 32, 'PLC', { size: 7, weight: 700, color: '#2A3137' }) +
    each(model.digital_inputs ?? 8, (i) => led(w * 0.36 + i * 3.6, 42, false, 'green', { r: 0.8, io: ['in', i] })) +
    each(model.digital_outputs ?? 6, (i) => led(w * 0.36 + i * 3.6, 50, false, 'green', { r: 0.8, io: ['out', i] })) +
    rj45(w - 24, h / 2 - 1, { link: lamps.link })
  )
}

const hmi: Template = (s) => plainPanel(s)

const ipc: Template = ({ w, h, model, lamps }) =>
  housing(0, 0, w, h, '#9AA3A9', 2) +
  vents(6, 4, w - 12, 10, 34, { vertical: true }) +
  box(5, 20, w - 10, h - 26, { fill: '#2B3136', r: 1.5 }) +
  button(12, 34, 12, 12, '#495259') +
  led(18, 52, lamps.power, 'green', { r: 1.4 }) +
  led(18, 60, lamps.link, 'blue', { r: 1.4 }) +
  each(portCount(model, 'usb_a'), (i) => usb(34 + (i % 2) * 17, 32 + Math.floor(i / 2) * 14, 'a')) +
  each(portCount(model, 'ethernet'), (i) => rj45(78 + i * 20, 36, { link: lamps.link, w: 16, h: 14 })) +
  box(126, 38, 16, 7, { fill: '#0C0F11', stroke: '#AEB6BB', sw: 0.6, r: 1 }) +
  cardSlot(154, 44, { w: 26, name: 'SD' }) +
  terminals(w - 40, 34, 4, { pitch: 7, height: 14, type: 'plug' })

const gateway: Template = ({ w, h, model, lamps }) =>
  housing(0, 0, w, h, '#3F474D') +
  terminals(3, 5, 4, { pitch: (w - 6) / 4, height: 9 }) +
  ledColumn(6, 23, 5.4, statusLeds(['PWR', 'RUN', 'ERR'], lamps), { size: 2.8, color: '#E3E8EB', r: 1.1 }) +
  seam(0, 40, w, 40) +
  each(Math.max(1, portCount(model, 'ethernet')), (i) => rj45((w - 14) / 2, 46 + i * 17, { link: lamps.link })) +
  terminals(3, h - 16, 4, {
    pitch: (w - 6) / 4,
    height: 10,
    type: 'plug',
    names: ['A', 'B', 'G', 'S'],
    nameColor: '#E3E8EB',
  })

/** Shown for a device whose own drawing is missing. */
export const unknown: Template = ({ w, h, model, lamps }) =>
  housing(0, 0, w, h, '#59636B') +
  group(
    0,
    0,
    [
      [4, 4],
      [w - 4, 4],
      [4, h - 4],
      [w - 4, h - 4],
    ]
      .map(([x, y]) => screw(x!, y!, 1.5))
      .join(''),
  ) +
  led(w - 10, 12, lamps.run, 'green') +
  label(w / 2, h / 2, model.name, {
    size: Math.min(6, w / 8),
    anchor: 'middle',
    color: '#FFFFFF',
    weight: 600,
    max: w - 8,
  })

export const generic: Record<string, Template> = {
  'generic-plc': plc,
  'generic-hmi': hmi,
  'generic-ipc': ipc,
  'generic-gateway': gateway,
}
