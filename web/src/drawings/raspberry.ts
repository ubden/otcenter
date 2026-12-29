/** Raspberry Pi computers inside a keyboard and the Raspberry Pi displays. */
import { box, label, led, line, type PartKind, part, path, type Scene, screen, type Template } from './kit.ts'
import { pin } from './pcb.ts'

const INK = '#4A5056'
const RED = '#C31C4A'

/** One key: where it is, the letters on it and, in red, what it does together with Fn. */
interface Key {
  x: number
  y: number
  w: number
  h: number
  /** Lines from the top; two lines are the shifted sign and the plain one. */
  text: string[]
  fn?: string
}

/** Arrows and the power sign as lines: not every font has them. */
const SIGN: Record<string, string> = {
  '\u2190': 'M1.5 0H-1.5M-0.5 -1L-1.5 0L-0.5 1',
  '\u2192': 'M-1.5 0H1.5M0.5 -1L1.5 0L0.5 1',
  '\u2191': 'M0 1.5V-1.5M-1 -0.5L0 -1.5L1 -0.5',
  '\u2193': 'M0 -1.5V1.5M-1 0.5L0 1.5L1 0.5',
  '\u23fb': 'M0 -1.6V0M-0.9 -1.1A1.4 1.4 0 1 0 0.9 -1.1',
}
const POWER = '\u23fb'
const drawnSign = (sign: string, x: number, y: number, color: string, size = 1) =>
  `<g transform="translate(${x.toFixed(2)} ${y.toFixed(2)}) scale(${size})">${path(SIGN[sign]!, { stroke: color, sw: 0.35 })}</g>`

const cap = ({ x, y, w, h, text, fn }: Key) => {
  const low = h < 12
  const long = Math.max(...text.map((t) => t.length)) > 1
  // Single signs are large, words are small.
  const size = long ? 2.1 : text.length > 1 ? 3.1 : 3.9
  const room = w - 2.6
  const color = text[0] === 'Fn' ? RED : INK
  const line = (t: string, i: number) => {
    const middle = x + w / 2
    if (SIGN[t])
      return low
        ? drawnSign(t, middle, y + h / 2 - (fn ? 1.7 : 0.4), t === POWER ? RED : INK, fn ? 0.85 : 1)
        : drawnSign(t, x + 3.8, y + 4.1, t === POWER ? RED : INK, 1.05)
    if (low) return label(middle, y + h / 2 + (fn ? -0.3 : 0.6), t, { size, color, anchor: 'middle', max: room })
    const top = long ? 4.2 : text.length > 1 ? 4.6 : 5.4
    return label(x + 2.1, y + top + i * (long ? 2.7 : 5.6), t, { size, color, max: room - 0.8 })
  }
  const second = () => {
    if (!fn) return ''
    if (SIGN[fn]) return drawnSign(fn, x + w / 2, y + h - 3, RED, 0.6)
    return low
      ? label(x + w / 2, y + h - 1.9, fn, { size: 1.9, color: RED, anchor: 'middle', max: room })
      : label(x + w - 1.9, y + h - 2.6, fn, { size: 2.5, color: RED, anchor: 'end', max: room })
  }
  return part(
    'button',
    box(x, y + 0.5, w, h, { fill: '#9AA0A5', r: 1.7 }) +
      box(x, y, w, h, { fill: '#FCFCFB', r: 1.7, stroke: '#B9BEC2', sw: 0.25 }) +
      box(x + 0.9, y + 0.7, w - 1.8, h - 1.9, { fill: '#FFFFFF', r: 1.2, stroke: '#E4E6E8', sw: 0.2 }) +
      text.map(line).join('') +
      second(),
    text[0] === POWER ? 'Power' : text.join(' '),
  )
}

/** Signs of the four letter rows of the US layout; two characters are the shifted and the plain sign. */
const SIGNS = [
  '~` !1 @2 #3 $4 %5 ^6 &7 *8 (9 )0 _- +='.split(' '),
  'Q W E R T Y U I O P {[ }] |\\'.split(' '),
  'A S D F G H J K L :; "\''.split(' '),
  'Z X C V B N M <, >. ?/'.split(' '),
]
const sign = (s: string) => [...s]

/** Red signs of the Raspberry Pi 400: what these keys give while Num Lock is on. */
const NUMBERS: Record<string, string> = {
  '&7': '7',
  '*8': '8',
  '(9': '9',
  ')0': '*',
  U: '4',
  I: '5',
  O: '6',
  P: '-',
  J: '1',
  K: '2',
  L: '3',
  ':;': '+',
  M: '0',
  '>.': '.',
  '?/': '/',
}

/** Raspberry Pi 400 and 500: the same flat keyboard, measured key by key. */
function flatKeys(old: boolean): Key[] {
  const at = (x0: number, x1: number, y0: number, y1: number, text: string[], fn?: string): Key => ({
    x: (x0 - 21) / 4.168,
    y: (y0 - 31) / 4.148,
    w: (x1 - x0) / 4.168,
    h: (y1 - y0) / 4.148,
    text,
    fn,
  })
  const run = (from: number, step: number, y0: number, signs: string[]) =>
    signs.map((s, i) => at(from + i * step, from + i * step + 68, y0, y0 + 66, sign(s), old ? NUMBERS[s] : undefined))
  const top = old
    ? ['Esc', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'Num Lock', 'PrtScn', 'Delete']
    : ['Esc', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'PrtScn', 'Delete', '\u23fb']
  const second: Record<string, string> = old
    ? { F1: 'F11', F2: 'F12', F10: '\u23fb', PrtScn: 'SysRq', Delete: 'Ins' }
    : { F1: 'F11', F2: 'F12', PrtScn: 'SysRq', Delete: 'Ins' }
  return [
    ...top.map((t, i) => at(46 + i * 82.7, i === 13 ? 1187 : 113 + i * 82.7, 76, 115, [t], second[t])),
    ...run(48, 79.3, 126, SIGNS[0]!),
    at(1077, 1187, 126, 191, ['Backspace']),
    at(47, 158, 203, 269, ['Tab']),
    ...run(169.5, 79.1, 203, SIGNS[1]!),
    at(47, 178, 280, 346, ['Caps Lock']),
    ...run(190, 79, 280, SIGNS[2]!),
    at(1059, 1187, 280, 346, ['Enter']),
    at(47, 218, 357, 423, ['Shift']),
    ...run(229.5, 79.1, 357, SIGNS[3]!),
    at(1019, 1187, 357, 423, ['Shift']),
    at(47, 121, 434, 514, ['Ctrl']),
    at(133, 206, 434, 514, ['Fn']),
    at(217, 290, 434, 514, ['Raspberry', 'key']),
    at(302, 373, 434, 514, ['Alt']),
    at(385, 789, 434, 514, [' ']),
    at(802, 872, 434, 514, ['Alt']),
    at(884, 956, 434, 514, ['Ctrl']),
    at(968, 1033, 473, 511, ['\u2190'], 'Home'),
    at(1045, 1110, 433, 471, ['\u2191'], 'PgUp'),
    at(1045, 1110, 473, 511, ['\u2193'], 'PgDn'),
    at(1122, 1188, 473, 511, ['\u2192'], 'End'),
  ]
}

/** Raspberry Pi 500+: 84 separate key caps, 16 units of 19.05 mm wide. */
function tallKeys(): Key[] {
  const u = 19.05
  const [left, top] = [3.6, 4.35]
  const row = (y: number, keys: [string[], number?][]) => {
    let x = 0
    return keys.map(([text, w = 1]) => {
      const key: Key = { x: left + x * u + 0.6, y: top + y * u + 0.6, w: w * u - 1.2, h: u - 1.2, text }
      x += w
      return key
    })
  }
  const signs = (i: number) => SIGNS[i]!.map((s) => [sign(s)] as [string[]])
  return [
    ...row(0, [
      [['Esc']],
      ...Array.from({ length: 12 }, (_, i) => [[`F${i + 1}`]] as [string[]]),
      [['PrtScn']],
      [['Delete']],
      [['\u23fb']],
    ]),
    ...row(1, [...signs(0), [['Backspace'], 2], [['PgUp']]]),
    ...row(2, [[['Tab'], 1.5], ...signs(1).slice(0, 12), [['|', '\\'], 1.5], [['PgDn']]]),
    ...row(3, [[['Caps Lock'], 1.75], ...signs(2), [['Enter'], 2.25], [['Home']]]),
    ...row(4, [[['Shift'], 2.25], ...signs(3), [['Shift'], 1.75], [['\u2191']], [['End']]]),
    ...row(5, [
      [['Ctrl'], 1.25],
      [['Raspberry', 'key'], 1.25],
      [['Alt'], 1.25],
      [[' '], 6.25],
      [['Alt']],
      [['Fn']],
      [['Ctrl']],
      [['\u2190']],
      [['\u2193']],
      [['\u2192']],
    ]),
  ]
}

/** Sockets of the rear side: kind, middle, width and name. They are only hinted at the edge. */
type Rear = [PartKind | 'lock', number, number, string]

const REAR: Record<string, { gpio: number; sockets: Rear[] }> = {
  '400': {
    gpio: 191.1,
    sockets: [
      ['lock', 31.6, 7, 'Lock'],
      ['ethernet', 53.1, 15, 'Ethernet'],
      ['usb_a', 70, 12.5, 'USB 2.0'],
      ['usb_a', 86.1, 12.5, 'USB 3.0'],
      ['usb_a', 102.3, 12.5, 'USB 3.0'],
      ['usb_c', 118, 8.9, 'Power'],
      ['hdmi', 131.6, 7.4, 'HDMI 1'],
      ['hdmi', 143.8, 7.4, 'HDMI 0'],
      ['card', 156.7, 11.5, 'microSD'],
    ],
  },
  '500': {
    gpio: 98.7,
    sockets: [
      ['lock', 34, 7, 'Lock'],
      ['ethernet', 58.8, 15, 'Ethernet'],
      ['hdmi', 133.8, 7.4, 'HDMI 1'],
      ['hdmi', 146.7, 7.4, 'HDMI 0'],
      ['usb_c', 160.8, 8.9, 'Power'],
      ['card', 175.3, 11.5, 'microSD'],
      ['usb_a', 190.9, 12.5, 'USB 3.0'],
      ['usb_a', 208.2, 12.5, 'USB 3.0'],
      ['usb_a', 224.6, 12.5, 'USB 2.0'],
    ],
  },
  '500-plus': {
    gpio: 108.4,
    sockets: [
      ['ethernet', 69.4, 15, 'Ethernet'],
      ['hdmi', 143, 7.4, 'HDMI 1'],
      ['hdmi', 156.2, 7.4, 'HDMI 0'],
      ['usb_c', 170.3, 8.9, 'Power'],
      ['card', 184.8, 11.5, 'microSD'],
      ['usb_a', 200.8, 12.5, 'USB 3.0'],
      ['usb_a', 217.6, 12.5, 'USB 3.0'],
      ['usb_a', 234.8, 12.5, 'USB 2.0'],
    ],
  },
}

const socket = ([kind, cx, w, name]: Rear, deep: number, letters: number) => {
  const art =
    box(cx - w / 2 - 0.6, 0, w + 1.2, deep, { fill: '#7F878D', r: 0.4 }) +
    box(cx - w / 2, 0, w, deep - 0.5, { fill: '#1B2023', r: 0.3 }) +
    (kind === 'lock' || kind === 'card'
      ? ''
      : box(cx - w * 0.34, 0, w * 0.68, deep * 0.45, { fill: '#C3C9CD' }) +
        (name === 'USB 3.0' ? box(cx - w * 0.3, 0.1, w * 0.6, deep * 0.3, { fill: '#2B6CC4' }) : ''))
  return (
    (kind === 'lock' ? art : part(kind, art, name)) +
    (letters ? label(cx, deep + letters + 0.3, name, { size: letters, color: '#7B8389', anchor: 'middle' }) : '')
  )
}

/** The horizontal header: seen from above pin 1 is on the left, in the row that is the upper one on the rear side. */
const gpio = (s: Scene, cx: number, y: number, gap = 2.54) => {
  const left = cx - 9.5 * 2.54
  return (
    box(left - 2.2, 0, 19 * 2.54 + 4.4, y + gap + 1, { fill: '#2A2F33', r: 0.6 }) +
    box(left - 1.27, y - gap / 2, 20 * 2.54, 2 * gap, { fill: '#14171A', r: 0.25 }) +
    (s.model.pins[0]?.pins ?? [])
      .slice(0, 40)
      .map((p, i) => pin(p, left + Math.floor(i / 2) * 2.54, y + (i % 2 ? 0 : gap), 'header', i === 0))
      .join('')
  )
}

const keyboard: Template = (s) => {
  const kind = s.param<string>('layout', '500')
  const { gpio: header, sockets } = REAR[kind] ?? REAR['500']!
  const plus = kind === '500-plus'
  s.shadow = { top: 0, r: plus ? 5 : 6 }
  const body =
    (kind === '400' ? box(0, 0, s.w, s.h - 1, { fill: RED, r: 6 }) : '') +
    box(0, kind === '400' ? 0.9 : 0, s.w, s.h - (kind === '400' ? 0.9 : 0), {
      fill: '#F1F2F1',
      r: plus ? 5 : 6,
      stroke: '#B4B9BD',
      sw: 0.35,
    }) +
    box(1, kind === '400' ? 1.9 : 1, s.w - 2, s.h - (kind === '400' ? 2.9 : 2), {
      stroke: '#FFFFFF',
      sw: 0.6,
      r: plus ? 4.2 : 5.2,
    }) +
    line(7, s.h - 0.9, s.w - 7, s.h - 0.9, '#C9CDD0', 0.5)
  if (plus) {
    // The caps fill the whole top; the sockets are below the first row of keys.
    return (
      body +
      box(3.1, 3.9, 305.8, 115.3, { fill: '#D3D7DA', r: 2.4 }) +
      sockets.map((r) => socket(r, 2.8, 0)).join('') +
      gpio(s, header, 0.95, 1.8) +
      tallKeys()
        .map((k) => cap(k))
        .join('') +
      led(300.6, 18.6, s.lamps.power, 'green', { r: 0.8, name: 'Power' })
    )
  }
  const lamps: [string, boolean][] = [
    ['Num Lock', false],
    ['Caps Lock', false],
    ['Power', s.lamps.power],
  ]
  return (
    body +
    sockets.map((r) => socket(r, 3.2, 2)).join('') +
    gpio(s, header, 1.9) +
    lamps.map(([name, on], i) => led(243.8 + i * 8, 6.75, on, 'green', { r: 0.65, off: '#3A4046', name })).join('') +
    flatKeys(kind === '400')
      .map((k) => cap(k))
      .join('')
  )
}

/** Black glass over the whole front; what is connected sits on the rear side. */
const display: Template = (s) => {
  const r = s.param('r', 5)
  const [x, y, w, h] = s.param<[number, number, number, number]>('active', [10, 10, s.w - 20, s.h - 20])
  s.shadow = { top: 0, r }
  return (
    box(0, 0, s.w, s.h, { fill: '#23282B', r }) +
    box(0.35, 0.35, s.w - 0.7, s.h - 0.7, { fill: '#0B0D0F', r: r - 0.3, stroke: '#4A5358', sw: 0.25 }) +
    path(`M${r} 0.8H${s.w - r}`, { stroke: '#FFFFFF', sw: 0.3, opacity: 0.35 }) +
    path(`M0.8 ${r}V${s.h - r}`, { stroke: '#FFFFFF', sw: 0.25, opacity: 0.18 }) +
    path(`M${s.w * 0.62} 1H${s.w * 0.8}L${s.w * 0.4} ${s.h - 1}H${s.w * 0.22}Z`, { fill: '#FFFFFF', opacity: 0.03 }) +
    box(x - 0.9, y - 0.9, w + 1.8, h + 1.8, { fill: '#050607', r: 0.4, stroke: '#1E2327', sw: 0.25 }) +
    screen(x, y, w, h, s.lamps.power, { accent: '#A3264D' })
  )
}

export const raspberry: Record<string, Template> = {
  'raspberry-pi-keyboard': keyboard,
  'raspberry-pi-display': display,
}
