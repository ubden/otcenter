import { type ReactNode, useMemo } from 'react'
import type { Element, Rung } from '../api/types'
import type { Instruction, Marks } from './diff'
import { isTag, operand } from './operands'

/** Width of one character of the names. */
const CH = 7.2
/** Height of one line of names, and of one operand in a box. */
const LINE = 14
const ROW = 17
/** Half the height of a contact. */
const BAR = 8
/** Half the height of the title of a box; the wire enters there. */
const HEAD = 11
/** From the corner of a branch to its first element. */
const EDGE = 12
/** Between the lines of a rung that is too long for one. */
const FOLD = 16
/** Room for the sign that a folded rung goes on. */
const TURN = 18

const WIRE = { stroke: 'var(--ink-3)', strokeWidth: 1, fill: 'none' }
const METAL = { stroke: 'var(--ink)', strokeWidth: 2, fill: 'none' }
const NAME = { fontSize: 12, fontWeight: 500, fill: 'var(--ink)' }
const SMALL = { fontSize: 11, fill: 'var(--ink-3)' }

export type Tone = 'added' | 'removed'

/** A measured part of a rung. `y` is always the height of the wire that runs through it. */
interface Part {
  w: number
  up: number
  down: number
  draw: (x: number, y: number) => ReactNode
}

interface Look {
  marks: Marks | undefined
  tone: Tone | undefined
  logix: boolean
}

/** Breaks a long name where its parts meet. */
function broken(name: string, max: number): string[] {
  if (name.length <= max) return [name]
  const at = Math.max(...['.', '_', ' ', ',', '+', '-', '*', '/'].map((c) => name.lastIndexOf(c, max - 1))) + 1
  const cut = at > max / 3 ? at : max
  return [name.slice(0, cut), ...broken(name.slice(cut), max)]
}

const longest = (lines: string[]) => Math.max(...lines.map((x) => x.length)) * CH
const even = (n: number) => Math.ceil(n / 2) * 2

/** New parts stand in a full frame, removed ones in a dashed one: not only the colour tells them apart. */
function Frame({ x, y, w, h, tone }: { x: number; y: number; w: number; h: number; tone: Tone }) {
  const color = tone === 'added' ? 'var(--add)' : 'var(--del)'
  return (
    <rect
      x={x + 0.75}
      y={y + 0.75}
      width={w - 1.5}
      height={h - 1.5}
      rx="5"
      fill={`color-mix(in srgb, ${color} 13%, transparent)`}
      stroke={color}
      strokeWidth="1.5"
      strokeDasharray={tone === 'removed' ? '5 3.5' : undefined}
    />
  )
}

/** Contacts and coils: the name above, a second name such as the address below. */
function symbol(e: Instruction, look: Look): Part {
  const [first = e.op, second] = e.args
  const names = broken(second ?? first, 20)
  const w = even(Math.max(44, longest(names) + 16, second ? first.length * 6.6 + 16 : 0))
  const up = BAR + 6 + names.length * LINE
  const down = second ? BAR + 18 : BAR + 4
  const contact = e.shape === 'open' || e.shape === 'closed'
  const half = contact ? 5 : 8
  // Rockwell latches and unlatches, the others set and reset.
  const letter =
    e.shape === 'set' ? (e.op === 'OTL' ? 'L' : 'S') : e.shape === 'reset' ? (e.op === 'OTU' ? 'U' : 'R') : ''
  return {
    w,
    up,
    down,
    draw: (x, y) => {
      const c = x + w / 2
      return (
        <g data-tag={first}>
          <title>{`${e.op} ${e.args.join(' ')}`}</title>
          {look.marks?.has(e) && look.tone && <Frame x={x + 1} y={y - up} w={w - 2} h={up + down} tone={look.tone} />}
          <rect className="tag-back" x={x + 3} y={y - up + 2} width={w - 6} height={names.length * LINE + 1} rx="4" />
          {names.map((line, i) => (
            <text key={i} x={c} y={y - up + 13 + i * LINE} textAnchor="middle" {...NAME}>
              {line}
            </text>
          ))}
          <path d={`M${x} ${y + 0.5}H${c - half}M${c + half} ${y + 0.5}H${x + w}`} {...WIRE} />
          <path
            d={
              contact
                ? `M${c - 5} ${y - BAR}V${y + BAR}M${c + 5} ${y - BAR}V${y + BAR}`
                : `M${c - 5} ${y - BAR}A10.5 10.5 0 0 0 ${c - 5} ${y + BAR}M${c + 5} ${y - BAR}A10.5 10.5 0 0 1 ${c + 5} ${y + BAR}`
            }
            {...METAL}
          />
          {e.shape === 'closed' && (
            <path d={`M${c - 9} ${y + BAR}L${c + 9} ${y - BAR}`} {...METAL} strokeWidth="1.5" strokeLinecap="round" />
          )}
          {letter && (
            <text x={c} y={y + 4} textAnchor="middle" fontSize="11" fontWeight="500" fill="var(--ink)">
              {letter}
            </text>
          )}
          {second && (
            <text x={c} y={y + BAR + 13} textAnchor="middle" {...SMALL}>
              {first}
            </text>
          )}
        </g>
      )
    },
  }
}

/** Everything else: a box with its name and operands. */
function box(e: Instruction, look: Look): Part {
  const rows = e.args.map((arg, i) => {
    const [name, value] = operand(e.op, arg, i, look.logix)
    return { name, lines: broken(value, 30) }
  })
  const names = Math.max(0, ...rows.map((r) => r.name.length)) * 6.6
  const values = Math.max(0, ...rows.map((r) => longest(r.lines)))
  const inner = even(Math.max(56, e.op.length * CH + 24, names + values + (names ? 34 : 20)))
  const down = HEAD + rows.reduce((h, r) => h + r.lines.length * ROW, 0) + (rows.length ? 6 : 0)
  const differs = look.marks?.get(e)
  const color = look.tone === 'added' ? 'var(--add)' : 'var(--del)'
  return {
    w: inner + 24,
    up: HEAD + (differs ? 5 : 1),
    down: down + (differs ? 5 : 1),
    draw: (x, y) => {
      const left = x + 12
      let at = y + HEAD + 3
      return (
        <>
          <path d={`M${x} ${y + 0.5}H${left}M${left + inner} ${y + 0.5}h12`} {...WIRE} />
          {differs && look.tone && (
            <Frame x={left - 4} y={y - HEAD - 4} w={inner + 8} h={HEAD + down + 8} tone={look.tone} />
          )}
          <rect x={left} y={y - HEAD} width={inner} height={HEAD + down} rx="2" fill="var(--panel)" />
          <rect x={left} y={y - HEAD} width={inner} height={2 * HEAD} rx="2" fill="var(--raised)" />
          <path d={`M${left} ${y + HEAD + 0.5}h${inner}`} stroke="var(--line-strong)" />
          <rect x={left} y={y - HEAD} width={inner} height={HEAD + down} rx="2" {...METAL} strokeWidth="1.5" />
          <text x={left + inner / 2} y={y + 4} textAnchor="middle" {...NAME} fontWeight="600">
            {e.op}
          </text>
          {rows.map((r, i) => {
            const top = at
            const h = r.lines.length * ROW
            at += h
            return (
              <g key={i} data-tag={isTag(e.args[i]!) ? e.args[i] : undefined}>
                <rect
                  className="tag-back"
                  x={left + 4}
                  y={top}
                  width={inner - 8}
                  height={h}
                  rx="4"
                  style={differs?.has(i) ? { fill: `color-mix(in srgb, ${color} 30%, transparent)` } : undefined}
                />
                {r.name && (
                  <text x={left + 10} y={top + 12} {...SMALL}>
                    {r.name}
                  </text>
                )}
                {r.lines.map((line, k) => (
                  <text
                    key={k}
                    x={names ? left + inner - 10 : left + 10}
                    y={top + 12 + k * ROW}
                    textAnchor={names ? 'end' : 'start'}
                    {...NAME}
                    fontWeight="400"
                  >
                    {line}
                  </text>
                ))}
              </g>
            )
          })}
        </>
      )
    },
  }
}

function parallel(branches: Element[][], look: Look): Part {
  const parts = branches.map((b) => row(b.map((e) => part(e, look))))
  const inner = Math.max(24, ...parts.map((p) => p.w))
  const w = inner + 2 * EDGE
  const wires = [0]
  for (let i = 1; i < parts.length; i++) wires.push(wires[i - 1]! + parts[i - 1]!.down + 6 + parts[i]!.up)
  const last = wires.at(-1)!
  return {
    w,
    up: parts[0]!.up,
    down: last + parts.at(-1)!.down,
    draw: (x, y) => (
      <>
        <path
          d={`M${x} ${y + 0.5}h${EDGE}M${x + w - EDGE} ${y + 0.5}h${EDGE}M${x + EDGE + 0.5} ${y}V${y + last + 1}M${x + w - EDGE - 0.5} ${y}V${y + last + 1}`}
          {...WIRE}
        />
        {parts.map((p, i) => (
          <g key={i}>
            {p.draw(x + EDGE, y + wires[i]!)}
            {p.w < inner && <path d={`M${x + EDGE + p.w} ${y + wires[i]! + 0.5}H${x + w - EDGE}`} {...WIRE} />}
          </g>
        ))}
      </>
    ),
  }
}

const part = (e: Element, look: Look): Part =>
  e.type === 'parallel' ? parallel(e.branches, look) : e.shape === 'box' ? box(e, look) : symbol(e, look)

const width = (parts: Part[]) => parts.reduce((n, p) => n + p.w, 0)

/** Parts one after the other on the same wire. */
function row(parts: Part[]): Part {
  if (!parts.length) return { w: 24, up: 10, down: 6, draw: (x, y) => <path d={`M${x} ${y + 0.5}h24`} {...WIRE} /> }
  return {
    w: width(parts),
    up: Math.max(...parts.map((p) => p.up)),
    down: Math.max(...parts.map((p) => p.down)),
    draw: (x, y) => {
      let at = x
      return parts.map((p, i) => {
        const left = at
        at += p.w
        return <g key={i}>{p.draw(left, y)}</g>
      })
    },
  }
}

const acts = (e: Element): boolean =>
  e.type === 'parallel'
    ? e.branches.every((b) => b.length > 0 && b.every(acts))
    : e.shape !== 'open' && e.shape !== 'closed'

const PAD = 10

/**
 * The parts of a rung in the lines they need: outputs stand at the right rail as in every
 * ladder editor, and what does not fit goes on in the next line.
 */
export function layout(rung: Rung, room: number, look: Look = { marks: undefined, tone: undefined, logix: false }) {
  let split = rung.series.length
  while (split > 0 && acts(rung.series[split - 1]!)) split--
  const parts = rung.series.map((e) => part(e, look))
  const lines: { left: Part[]; right: Part[] }[] = [{ left: [], right: [] }]
  const free = () => room - 2 * PAD - TURN * Math.min(1, lines.length - 1) - TURN
  parts.forEach((p, i) => {
    const line = lines.at(-1)!
    const used = width(line.left) + width(line.right)
    if (used && used + p.w > free()) lines.push({ left: [], right: [] })
    lines.at(-1)![i < split ? 'left' : 'right'].push(p)
  })
  let h = 0
  const rows = lines.map(({ left, right }, i) => {
    const whole = row([...left, ...right])
    const wire = h + whole.up + (i ? FOLD : 6)
    h = wire + whole.down + 6
    return { left: left.length ? row(left) : undefined, right: right.length ? row(right) : undefined, wire }
  })
  return { rows, h, w: Math.max(room, ...lines.map((l) => width(l.left) + width(l.right) + 2 * PAD + 2 * TURN)) }
}

/** One rung between two rails, which the surroundings draw. Wider than `room` only when a single part is. */
export function RungDrawing({
  rung,
  room,
  marks,
  tone,
  logix = false,
}: {
  rung: Rung
  room: number
  marks?: Marks
  tone?: Tone
  /** The operands follow Rockwell's notation. */
  logix?: boolean
}) {
  const { rows, h, w } = useMemo(() => layout(rung, room, { marks, tone, logix }), [rung, room, marks, tone, logix])
  if (!rung.series.length)
    return <pre className="px-4 py-2 font-mono text-[12.5px] whitespace-pre-wrap">{rung.text}</pre>
  return (
    <svg width={w} height={h} role="img" aria-label={rung.text} className="block font-mono">
      {rows.map(({ left, right, wire }, i) => {
        const start = i ? TURN : 0
        const end = i < rows.length - 1 ? w - TURN : w
        const from = start + PAD
        const to = end - PAD - (right?.w ?? 0)
        return (
          <g key={wire}>
            <path
              d={`M${start} ${wire + 0.5}H${from}M${from + (left?.w ?? 0)} ${wire + 0.5}H${to}M${end - PAD} ${wire + 0.5}H${end}`}
              {...WIRE}
            />
            {i > 0 && <path d={`M${TURN - 8} ${wire - 4}l8 4.5l-8 4.5z`} fill="var(--ink-3)" />}
            {end < w && <path d={`M${end} ${wire - 4}l8 4.5l-8 4.5z`} fill="var(--ink-3)" />}
            {left?.draw(from, wire)}
            {right?.draw(to, wire)}
          </g>
        )
      })}
    </svg>
  )
}
