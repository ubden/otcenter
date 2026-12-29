import type { Condition, Sample } from '../../api/types'

/** The checks that fall on one step of the chart. */
export interface Slot {
  index: number
  /** Middle of the times of its checks. */
  at: number
  /** The usual, the fastest and the slowest answer; `null` when no check was answered. */
  mid: number | null
  min: number
  max: number
  /** The worst state seen. */
  condition: Condition
  failed: number
  checks: number
}

export interface Span {
  from: number
  to: number
  condition: Condition
}

export interface Series {
  slots: Slot[]
  /** Stretches of answers that can be joined by a line. */
  lines: Slot[][]
  /** Neighbouring slots of the same state, as slot numbers with the end excluded. */
  states: Span[]
  failures: Span[]
  /** Times without any check. */
  gaps: [number, number][]
}

const RANK: Condition[] = ['ok', 'reachable', 'unknown', 'warning', 'offline', 'fault']
/** A pause between two checks counts as a gap from this many usual pauses on. */
const PAUSES = 5

export function median(list: number[]) {
  const sorted = list.toSorted((a, b) => a - b)
  return sorted[Math.floor(sorted.length / 2)] ?? 0
}

/** Joins the checks to `count` steps between two moments, without drawing over missing ones. */
export function seriesOf(samples: Sample[], from: number, to: number, count: number): Series {
  const step = (to - from) / count
  const pause = median(samples.slice(1).map((s, i) => s.at - samples[i]!.at))
  const long = Math.max(PAUSES * pause, step)
  const out: Series = { slots: [], lines: [], states: [], failures: [], gaps: [] }
  const extend = (list: Span[], slot: Slot, joined: boolean) => {
    const last = list.at(-1)
    if (joined && last?.condition === slot.condition && last.to === slot.index) last.to = slot.index + 1
    else list.push({ from: slot.index, to: slot.index + 1, condition: slot.condition })
  }

  let i = 0
  while (i < samples.length) {
    const index = Math.min(count - 1, Math.max(0, Math.floor((samples[i]!.at - from) / step)))
    const end = from + (index + 1) * step
    const list: Sample[] = []
    while (i < samples.length && (samples[i]!.at < end || index === count - 1)) list.push(samples[i++]!)
    const before = samples[i - list.length - 1]
    const answers = list.flatMap((s) => (s.latency_ms == null ? [] : [s.latency_ms]))
    const slot: Slot = {
      index,
      at: median(list.map((s) => s.at)),
      mid: answers.length ? median(answers) : null,
      min: Math.min(...answers),
      max: Math.max(...answers),
      condition: list.reduce<Condition>(
        (worst, s) => (RANK.indexOf(s.condition) > RANK.indexOf(worst) ? s.condition : worst),
        'ok',
      ),
      failed: list.length - answers.length,
      checks: list.length,
    }
    const gap = !!before && list[0]!.at - before.at > long
    if (gap) out.gaps.push([before.at, list[0]!.at])
    const previous = out.slots.at(-1)
    if (slot.mid != null) {
      if (!gap && previous && previous.mid != null) out.lines.at(-1)!.push(slot)
      else out.lines.push([slot])
    }
    // Slots between two checks that belong together stay empty when the chart is wide.
    const joined = !gap && !!previous
    if (joined && out.states.at(-1)) out.states.at(-1)!.to = slot.index
    extend(out.states, slot, joined)
    if (slot.failed) extend(out.failures, slot, joined)
    out.slots.push(slot)
  }
  return out
}

/** The smallest round number that is not below `peak`. */
export function niceTop(peak: number) {
  const unit = 10 ** Math.floor(Math.log10(Math.max(1, peak)))
  return [1, 2, 3, 4, 6, 8, 10].map((k) => k * unit).find((v) => v >= peak)!
}
