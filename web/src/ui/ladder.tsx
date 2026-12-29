import type { ReactNode } from 'react'
import type { Element, Rung } from '../api/types'

/** Width of one character at the size used here. */
const CH = 7.25
const FONT = { fontFamily: 'var(--font-mono)', fontSize: 12, fill: 'var(--ink)' }
const WIRE = { stroke: 'var(--ink-2)', strokeWidth: 1.4, fill: 'none' }
const EDGE = 12

/** A measured part of a rung. `wire` is the height at which the current passes through it. */
interface Part {
  w: number
  h: number
  wire: number
  draw: (x: number, y: number) => ReactNode
}

type Instruction = Extract<Element, { type: 'instruction' }>

const signature = (e: Instruction) => `${e.op}(${e.args.join(',')})`

function* leaves(series: Element[]): Generator<Instruction> {
  for (const e of series) {
    if (e.type === 'instruction') yield e
    else for (const b of e.branches) yield* leaves(b)
  }
}

/** Instructions of one rung that the other rung does not have. */
export function differing(rung: Rung, other: Rung): Set<string> {
  const known = new Set([...leaves(other.series)].map(signature))
  return new Set([...leaves(rung.series)].map(signature).filter((s) => !known.has(s)))
}

function box(e: Instruction, marked: boolean): Part {
  const w = Math.max(64, Math.max(e.op.length, ...e.args.map((a) => a.length)) * CH + 18)
  const h = 24 + e.args.length * 16 + (e.args.length ? 4 : 0)
  return {
    w: w + 12,
    h,
    wire: 12,
    draw: (x, y) => (
      <>
        <path d={`M${x} ${y + 12}h6M${x + w + 6} ${y + 12}h6`} {...WIRE} />
        <rect
          x={x + 6}
          y={y + 0.5}
          width={w}
          height={h - 1}
          rx="2"
          fill={marked ? 'var(--mark)' : 'var(--raised)'}
          stroke="var(--ink-2)"
          strokeWidth="1.2"
        />
        <text x={x + 6 + w / 2} y={y + 16} textAnchor="middle" {...FONT} fontWeight="500">
          {e.op}
        </text>
        {e.args.map((a, i) => (
          <text key={i} x={x + 15} y={y + 33 + i * 16} {...FONT} fill="var(--ink-2)">
            {a}
          </text>
        ))}
      </>
    ),
  }
}

function symbol(e: Instruction, marked: boolean): Part {
  if (e.shape === 'box') return box(e, marked)
  const label = e.args.join(' ') || e.op
  const w = Math.max(56, label.length * CH + 14)
  const contact = e.shape === 'open' || e.shape === 'closed'
  const letter = e.shape === 'set' ? 'S' : e.shape === 'reset' ? 'R' : ''
  const r = contact ? 5 : 9
  return {
    w,
    h: 42,
    wire: 29,
    draw: (x, y) => {
      const c = x + w / 2
      const m = y + 29
      return (
        <>
          <title>{signature(e)}</title>
          {marked && <rect x={x + 1} y={y} width={w - 2} height="42" rx="3" fill="var(--mark)" />}
          <text x={c} y={y + 13} textAnchor="middle" {...FONT}>
            {label}
          </text>
          <path d={`M${x} ${m}H${c - r}M${c + r} ${m}H${x + w}`} {...WIRE} />
          {contact ? (
            <path
              d={`M${c - r} ${m - 9}v18M${c + r} ${m - 9}v18${e.shape === 'closed' ? `M${c - r - 3} ${m + 9}L${c + r + 3} ${m - 9}` : ''}`}
              {...WIRE}
              strokeWidth="1.8"
            />
          ) : (
            <path d={`M${c - 5} ${m - 9}q-8 9 0 18M${c + 5} ${m - 9}q8 9 0 18`} {...WIRE} strokeWidth="1.8" />
          )}
          {letter && (
            <text x={c} y={m + 4} textAnchor="middle" {...FONT} fontSize="11">
              {letter}
            </text>
          )}
        </>
      )
    },
  }
}

function parallel(branches: Element[][], marks: Set<string>): Part {
  const parts = branches.map((b) => row(b, marks))
  const inner = Math.max(24, ...parts.map((p) => p.w))
  const tops: number[] = []
  let h = 0
  for (const p of parts) {
    tops.push(h)
    h += p.h + 8
  }
  h -= 8
  const wires = parts.map((p, i) => tops[i]! + p.wire)
  const w = inner + 2 * EDGE
  return {
    w,
    h,
    wire: wires[0]!,
    draw: (x, y) => (
      <>
        <path
          d={`M${x} ${y + wires[0]!}h${EDGE}M${x + w - EDGE} ${y + wires[0]!}h${EDGE}M${x + EDGE} ${y + wires[0]!}V${y + wires.at(-1)!}M${x + w - EDGE} ${y + wires[0]!}V${y + wires.at(-1)!}`}
          {...WIRE}
        />
        {parts.map((p, i) => (
          <g key={i}>
            {p.draw(x + EDGE, y + tops[i]!)}
            <path d={`M${x + EDGE + p.w} ${y + wires[i]!}H${x + w - EDGE}`} {...WIRE} />
          </g>
        ))}
      </>
    ),
  }
}

function row(series: Element[], marks: Set<string>): Part {
  if (!series.length) return { w: 24, h: 24, wire: 12, draw: (x, y) => <path d={`M${x} ${y + 12}h24`} {...WIRE} /> }
  const parts = series.map((e) =>
    e.type === 'parallel' ? parallel(e.branches, marks) : symbol(e, marks.has(signature(e))),
  )
  const wire = Math.max(...parts.map((p) => p.wire))
  return {
    w: parts.reduce((sum, p) => sum + p.w, 0),
    h: wire + Math.max(...parts.map((p) => p.h - p.wire)),
    wire,
    draw: (x, y) => {
      let at = x
      return parts.map((p, i) => {
        const left = at
        at += p.w
        return <g key={i}>{p.draw(left, y + wire - p.wire)}</g>
      })
    },
  }
}

const acts = (e: Element): boolean =>
  e.type === 'parallel'
    ? e.branches.every((b) => b.length > 0 && b.every(acts))
    : e.shape !== 'open' && e.shape !== 'closed'

/**
 * Draws one rung between two rails, with its outputs on the right as in every ladder editor.
 * It becomes wider than `room` only when its elements need more.
 */
export function RungDrawing({ rung, room, marks = new Set() }: { rung: Rung; room: number; marks?: Set<string> }) {
  if (!rung.series.length)
    return <pre className="px-2 py-1 font-mono text-[12.5px] whitespace-pre-wrap">{rung.text}</pre>
  let split = rung.series.length
  while (split > 0 && acts(rung.series[split - 1]!)) split--
  const left = row(rung.series.slice(0, split), marks)
  const right = row(rung.series.slice(split), marks)
  const wire = Math.max(left.wire, right.wire)
  const h = wire + Math.max(left.h - left.wire, right.h - right.wire)
  const width = Math.max(room, left.w + right.w + 48)
  const end = width - 12 - right.w
  return (
    <svg width={width} height={h + 14} role="img" aria-label={rung.text} className="block">
      <path d={`M4 0v${h + 14}M${width - 4} 0v${h + 14}`} stroke="var(--ink-3)" strokeWidth="2.4" />
      <path d={`M4 ${wire + 7}h8M${12 + left.w} ${wire + 7}H${end}M${width - 12} ${wire + 7}h8`} {...WIRE} />
      {left.draw(12, wire + 7 - left.wire)}
      {right.draw(end, wire + 7 - right.wire)}
    </svg>
  )
}
