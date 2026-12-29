/**
 * Programs that OTCenter manages like a device. They have no body, so each is drawn as its own
 * working window: an example program, with the state of the runtime at its nodes.
 */
import { box, each, group, housing, label, led, line, path, recess, type Scene, type Template } from './kit.ts'

const INK = '#22282C'
const WIRE = '#8C979E'

/** One node of the example program: colour, name, and whether it has an entry and an exit. */
interface Node {
  x: number
  y: number
  w: number
  fill: string
  name: string
  from?: boolean
  to?: boolean
  /** Kind of the small sign on its left. */
  sign: 'wave' | 'code' | 'gauge' | 'lines' | 'plug'
}

const SIGNS: Record<Node['sign'], string> = {
  wave: path('M-1.7 0.8C-1 -1.6 -0.2 -1.6 0 0S1 1.6 1.7 -0.8', { stroke: '#FFFFFF', sw: 0.45 }),
  code: path('M-0.7 -1.3L-1.8 0L-0.7 1.3M0.7 -1.3L1.8 0L0.7 1.3', { stroke: '#FFFFFF', sw: 0.45 }),
  gauge: path('M-1.7 0.9A1.8 1.8 0 1 1 1.7 0.9M0 0.6L0.9 -0.6', { stroke: '#FFFFFF', sw: 0.45 }),
  lines: path('M-1.6 -1.1H1.6M-1.6 0H1.6M-1.6 1.1H0.4', { stroke: '#FFFFFF', sw: 0.45 }),
  plug: path('M-1.7 0H-0.7M0.7 0H1.7M-0.7 -1.1V1.1H0.1A1.1 1.1 0 0 0 0.1 -1.1Z', { stroke: '#FFFFFF', sw: 0.4 }),
}

const H = 8

const node = (n: Node) =>
  group(
    n.x,
    n.y,
    box(0.4, 0.6, n.w, H, { fill: '#000000', r: 1.4, opacity: 0.18 }) +
      box(0, 0, n.w, H, { fill: n.fill, r: 1.4, stroke: '#5E686E', sw: 0.3 }) +
      path(`M6 0.15H1.4A1.25 1.25 0 0 0 0.15 1.4V${H - 1.4}A1.25 1.25 0 0 0 1.4 ${H - 0.15}H6Z`, {
        fill: '#000000',
        opacity: 0.16,
      }) +
      group(3.1, H / 2, SIGNS[n.sign]) +
      label(8, H / 2 + 1.05, n.name, { size: 3, color: INK, max: n.w - 10 }) +
      (n.from ? box(-1, H / 2 - 1, 2, 2, { fill: '#E3E8EA', r: 0.4, stroke: '#5E686E', sw: 0.3 }) : '') +
      (n.to ? box(n.w - 1, H / 2 - 1, 2, 2, { fill: '#E3E8EA', r: 0.4, stroke: '#5E686E', sw: 0.3 }) : ''),
  )

const wire = (a: Node, b: Node, lit: boolean) => {
  const [x1, y1, x2, y2] = [a.x + a.w + 1, a.y + H / 2, b.x - 1, b.y + H / 2]
  const bend = Math.max(6, (x2 - x1) * 0.55)
  return path(`M${x1} ${y1}C${x1 + bend} ${y1} ${x2 - bend} ${y2} ${x2} ${y2}`, {
    stroke: lit ? '#5B8FB0' : WIRE,
    sw: 0.9,
  })
}

const nodeRed: Template = (s: Scene) => {
  const { w, h, lamps } = s
  s.shadow = { top: 0, r: 2.5 }
  const bar = 10
  const side = 27
  const source: Node = { x: 35, y: 27, w: 28, fill: '#D8BFD8', name: 'mqtt in', sign: 'wave', to: true }
  const plc: Node = { x: 35, y: 55, w: 28, fill: '#E9967A', name: 'modbus', sign: 'plug', to: true }
  const code: Node = { x: 76, y: 38, w: 28, fill: '#FDD0A2', name: 'function', sign: 'code', from: true, to: true }
  const gauge: Node = { x: 116, y: 24, w: 28, fill: '#3FADB5', name: 'gauge', sign: 'gauge', from: true }
  const debug: Node = { x: 116, y: 50, w: 28, fill: '#87A980', name: 'debug', sign: 'lines', from: true }
  const well = lamps.link && !lamps.error && !lamps.warning
  // The nodes are an example, so their own marks stay grey: OTCenter does not know such connections.
  const state = (n: Node) =>
    box(n.x + 0.7, n.y + H + 2.1, 1.8, 1.8, { fill: '#B4BDC2', r: 0.9 }) +
    box(n.x + 4, n.y + H + 2.4, 13, 1.2, { fill: '#B4BDC2', r: 0.6 })
  return (
    housing(0, 0, w, h, '#F4F6F7', 2.5) +
    // Title bar with the button that starts a new program.
    path(`M0 ${bar}V2.5A2.5 2.5 0 0 1 2.5 0H${w - 2.5}A2.5 2.5 0 0 1 ${w} 2.5V${bar}Z`, { fill: '#7F1D1D' }) +
    label(6, 6.7, 'Node-RED', { size: 4.6, color: '#FFFFFF', weight: 600 }) +
    box(w - 36, 2.2, 22, 5.6, { fill: '#B4403A', r: 0.8 }) +
    label(w - 25, 6.1, 'Deploy', { size: 3, color: '#FFFFFF', anchor: 'middle', weight: 600 }) +
    each(3, (i) => line(w - 9.5, 3.4 + i * 1.6, w - 4.5, 3.4 + i * 1.6, '#FFFFFF', 0.5)) +
    // Kinds of nodes to choose from.
    box(0.2, bar, side, h - bar - 0.6, { fill: '#E4E8EA' }) +
    recess(3, bar + 3, side - 6, 4.4, '#FFFFFF', 0.8) +
    ['#A6BBCF', '#87A980', '#FDD0A2', '#E2D96E', '#D8BFD8', '#E9967A', '#3FADB5']
      .map((fill, i) => box(5, bar + 11.5 + i * 8.4, side - 10, 5.6, { fill, r: 1, stroke: '#7E888E', sw: 0.25 }))
      .join('') +
    // Sheet with its grid.
    box(side, bar, w - side - 0.6, h - bar - 0.8, { fill: '#FFFFFF' }) +
    each(Math.floor((w - side) / 8), (i) => line(side + 4 + i * 8, bar + 6, side + 4 + i * 8, h - 1, '#E3E8EA', 0.2)) +
    each(Math.floor((h - bar - 6) / 8), (i) =>
      line(side, bar + 10 + i * 8, w - 0.6, bar + 10 + i * 8, '#E3E8EA', 0.2),
    ) +
    box(side, bar, w - side - 0.6, 6, { fill: '#D5DBDE' }) +
    path(
      `M${side + 3} ${bar + 6}V${bar + 2.4}A1 1 0 0 1 ${side + 4} ${bar + 1.4}H${side + 26}A1 1 0 0 1 ${side + 27} ${bar + 2.4}V${bar + 6}Z`,
      {
        fill: '#FFFFFF',
      },
    ) +
    label(side + 15, bar + 4.9, 'Flow 1', { size: 2.7, color: INK, anchor: 'middle' }) +
    [wire(source, code, well), wire(plc, code, well), wire(code, gauge, well), wire(code, debug, well)].join('') +
    [source, plc, code, gauge, debug].map(node).join('') +
    state(source) +
    state(plc) +
    // One lamp for the whole program, where the editor marks a node with a problem.
    led(code.x + code.w - 1.5, code.y - 0.5, lamps.link, lamps.error ? 'red' : lamps.warning ? 'yellow' : 'green', {
      r: 1.2,
      off: '#C6CED2',
      name: 'Node-RED',
    }) +
    // Messages of the debug node.
    recess(35, 74, w - 41, h - 79, '#1B2226', 1) +
    each(2, (i) => box(39, 77.6 + i * 4.4, [52, 34][i]!, 1.3, { fill: well ? '#7FC59B' : '#4C565C', r: 0.6 }))
  )
}

export const software: Record<string, Template> = { 'openjs-node-red': nodeRed }
