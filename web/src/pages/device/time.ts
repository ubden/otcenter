const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

type Unit = 'minute' | 'hour' | 'day' | 'month'
/** Distances between two marks of a time axis that people can count with. */
const STEPS: [Unit, number, number][] = [
  ['minute', 5, 5 * MINUTE],
  ['minute', 15, 15 * MINUTE],
  ['minute', 30, 30 * MINUTE],
  ['hour', 1, HOUR],
  ['hour', 3, 3 * HOUR],
  ['hour', 6, 6 * HOUR],
  ['hour', 12, 12 * HOUR],
  ['day', 1, DAY],
  ['day', 7, 7 * DAY],
  ['month', 1, 30 * DAY],
  ['month', 3, 91 * DAY],
  ['month', 6, 182 * DAY],
  ['month', 12, 365 * DAY],
]

export interface Tick {
  at: number
  /** What the label has to tell. */
  unit: 'time' | 'day' | 'month' | 'year'
}

/** At most `max` marks between two moments, at round local times. */
export function ticks(from: number, to: number, max: number): Tick[] {
  const [unit, by] = STEPS.find(([, , ms]) => (to - from) / ms <= max) ?? STEPS.at(-1)!
  const d = new Date(from)
  if (unit === 'minute') d.setMinutes(Math.floor(d.getMinutes() / by) * by, 0, 0)
  else if (unit === 'hour') d.setHours(Math.floor(d.getHours() / by) * by, 0, 0, 0)
  else d.setHours(0, 0, 0, 0)
  if (unit === 'day' && by === 7) d.setDate(d.getDate() - ((d.getDay() + 6) % 7))
  if (unit === 'month') d.setMonth(Math.floor(d.getMonth() / by) * by, 1)
  const out: Tick[] = []
  while (d.getTime() <= to) {
    const midnight = d.getHours() === 0 && d.getMinutes() === 0
    if (d.getTime() >= from)
      out.push({
        at: d.getTime(),
        unit: unit === 'month' ? (d.getMonth() ? 'month' : 'year') : unit === 'day' || midnight ? 'day' : 'time',
      })
    if (unit === 'minute') d.setMinutes(d.getMinutes() + by)
    else if (unit === 'hour') d.setHours(d.getHours() + by)
    else if (unit === 'day') d.setDate(d.getDate() + by)
    else d.setMonth(d.getMonth() + by)
  }
  return out
}

const FORMAT: Record<Tick['unit'], Intl.DateTimeFormatOptions> = {
  time: { hour: '2-digit', minute: '2-digit' },
  day: { day: 'numeric', month: 'short' },
  month: { month: 'short' },
  year: { year: 'numeric' },
}
export const tickLabel = ({ at, unit }: Tick, locale: string) => new Date(at).toLocaleString(locale, FORMAT[unit])
