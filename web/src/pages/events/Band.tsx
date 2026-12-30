import { type KeyboardEvent, memo, useMemo, useRef, useState } from 'react'
import { useDevices } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { Mark, STATE_COLOR } from '../../ui/device'
import { useWidth } from '../../ui/scroll'
import { useMoments } from '../log/time'
import { type DayRow, dayRows, eventMark, type Incident, isEndless, type Piece } from './incidents'
import { hourOf } from './loaded'
import { useEnding } from './useEnding'
import { useSpans } from './words'

const DAYS = 7
const HOUR = 3_600_000
const HOURS = Array.from({ length: 24 }, (_, i) => i)
/** Height of one lane, for a full week and for the first days, and the room above and below the lanes. */
const LANE = { week: 10, days: 15 }
const AIR = 6
/** Two marks closer than this many pixels stand below each other. */
const APART = 13

/**
 * The last days as strips of hours below each other, so that something that comes back at the
 * same hour stands in one column. Colour is left only where nobody has looked yet.
 */
export function Band(props: Props) {
  const ending = useEnding()
  const { list } = props
  const running = useMemo(() => list.filter((x) => !x.moment && (x.to === null || x.blind)), [list])
  const endless = running.filter((x) => isEndless(ending(x))).map((x) => x.event.id)
  // Every device that speaks asks for this again, and hardly ever is anything else to be drawn.
  return <Strips {...props} endless={endless.join(' ')} minute={Math.floor(Date.now() / 60_000)} />
}

interface Props {
  list: Incident[]
  /** Before this moment not everything is here. */
  since: number
  /** There is more on the server from before that. */
  more: boolean
  onPick: (x: Incident) => void
  onDay: (day: number) => void
}

const Strips = memo(function Strips({
  list,
  since,
  more,
  onPick,
  onDay,
  endless,
  minute,
}: Props & {
  /** The ids of those without a known end. */
  endless: string
  /** The strip only has to move on once a minute. */
  minute: number
}) {
  const { t, event } = useI18n()
  const { dayShort } = useMoments()
  const { range } = useSpans()
  const devices = useDevices().data
  const names = useMemo(() => new Map(devices?.map((d) => [d.id, d.name])), [devices])
  const nameOf = (p: Piece) => names.get(p.x.event.device_id ?? '') ?? 'OTCenter'
  const box = useRef<HTMLDivElement>(null)
  const track = useRef<HTMLDivElement>(null)
  const width = useWidth(track)
  const [active, setActive] = useState<Piece>()
  const now = Date.now()
  const rows = useMemo(() => {
    // A bar up to now would say that it lasts. Without a known end only the beginning is shown.
    const open = new Set(endless.split(' '))
    const until = (x: Incident) => (open.has(String(x.event.id)) ? x.from : (x.to ?? now))
    // Days that are not loaded are drawn as well, or they would seem to have had nothing.
    return dayRows(list, more ? 0 : since, now, DAYS, (APART / (width || 800)) * 24 * HOUR, until)
  }, [list, since, more, minute, width, endless])
  const tall = rows.length < 3 ? LANE.days : LANE.week
  // The one that Tab reaches: what waits, or else the newest.
  const first = useMemo(() => {
    const all = rows.flatMap((r) => r.pieces.toReversed())
    return all.find((p) => p.x.open) ?? all[0]
  }, [rows])
  const reached = active && rows.some((r) => r.pieces.includes(active)) ? active : first

  const step = (e: KeyboardEvent) => {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key]
    if (!by) return
    e.preventDefault()
    const all = [...(box.current?.querySelectorAll<HTMLElement>('[data-at]') ?? [])].sort(
      (a, b) => Number(a.dataset.at) - Number(b.dataset.at),
    )
    all[all.indexOf(e.target as HTMLElement) + by]?.focus()
  }

  return (
    <section aria-label={t('events_band')} aria-description={t('events_band_keys')}>
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the marks inside are buttons, this only moves between them */}
      <div ref={box} className="relative flex flex-col gap-[3px]" onKeyDown={step}>
        {rows.map((row, i) => (
          <div key={row.day} className="flex items-stretch gap-3">
            <button
              type="button"
              onClick={() => onDay(row.day)}
              className="w-14 shrink-0 truncate text-left text-[13px] text-ink-2 hover:text-ink sm:w-20"
            >
              {dayShort(row.day)}
            </button>
            <div
              ref={i ? undefined : track}
              className="relative min-w-0 flex-1"
              style={{ height: row.lanes * tall + AIR * 2 }}
            >
              <Hours row={row} since={since} now={now} more={more} />
              {row.pieces.map((p) => (
                <PieceMark
                  key={p.x.event.id}
                  p={p}
                  label={[nameOf(p), event(p.x.event), range(p.x)].join(', ')}
                  row={row}
                  tall={tall}
                  reached={p === reached}
                  onActive={setActive}
                  onPick={() => onPick(p.x)}
                />
              ))}
              {active && row.pieces.includes(active) && (
                <Tip p={active} name={nameOf(active)} row={row} below={i === 0} />
              )}
            </div>
          </div>
        ))}
      </div>
      <div className="mt-1 ml-17 flex justify-between text-xs text-ink-3 tabular-nums sm:ml-23" aria-hidden="true">
        {['00', '06', '12', '18', '24'].map((h) => (
          <span key={h}>{h}</span>
        ))}
      </div>
    </section>
  )
})

const share = (at: number, { day, end }: DayRow) => ((at - day) / (end - day)) * 100

/** Hours that have passed are filled, hours that are not loaded hatched, hours to come empty. */
function Hours({ row, since, now, more }: { row: DayRow; since: number; now: number; more: boolean }) {
  return (
    <div className="absolute inset-0 flex gap-[2px]" aria-hidden="true">
      {HOURS.map((h) => {
        const from = row.day + h * HOUR
        const gone = Math.min(1, Math.max(0, (now - from) / HOUR))
        const state = hourOf(from, since, more)
        return (
          <span
            key={h}
            className={cx(
              'relative flex-1 overflow-hidden rounded-[4px]',
              state === 'unloaded' ? 'hatched opacity-50' : 'ring-1 ring-line ring-inset',
            )}
          >
            {gone > 0 && state === 'known' && (
              <span className="absolute inset-y-0 left-0 bg-ink/7" style={{ width: `${gone * 100}%` }} />
            )}
          </span>
        )
      })}
    </div>
  )
}

function PieceMark({
  p,
  label,
  row,
  tall,
  reached,
  onActive,
  onPick,
}: {
  p: Piece
  label: string
  row: DayRow
  tall: number
  reached: boolean
  onActive: (p: Piece | undefined) => void
  onPick: () => void
}) {
  const c = eventMark(p.x.event)
  const { open, moment } = p.x
  return (
    <button
      type="button"
      data-at={p.from}
      tabIndex={reached ? 0 : -1}
      aria-label={label}
      onClick={onPick}
      onPointerEnter={() => onActive(p)}
      onPointerLeave={() => onActive(undefined)}
      onFocus={() => onActive(p)}
      onBlur={() => onActive(undefined)}
      className={cx(
        'absolute z-1 flex items-center transition-colors duration-300 before:absolute before:-inset-x-1 before:-inset-y-[3px]',
        moment ? '-translate-x-1/2 justify-center' : 'rounded-[3px]',
        open ? STATE_COLOR[c] : 'text-ink-3',
        !moment && (c === 'offline' ? 'band-gap' : 'bg-current'),
        !moment && !open && 'opacity-55',
      )}
      style={{
        left: `${share(p.from, row)}%`,
        width: moment ? 11 : `max(6px, ${share(p.to, row) - share(p.from, row)}%)`,
        top: AIR + p.lane * tall + 1,
        height: tall - 2,
      }}
    >
      {moment && (open ? <Mark c={c} size={11} /> : <span className="size-1.5 rounded-full bg-current opacity-55" />)}
    </button>
  )
}

function Tip({ p, name, row, below }: { p: Piece; name: string; row: DayRow; below: boolean }) {
  const { event } = useI18n()
  const { range, length } = useSpans()
  const ending = useEnding()
  const at = share((p.from + p.to) / 2, row)
  const more = length(p.x, ending(p.x))
  return (
    <span
      aria-hidden="true"
      className="pointer-events-none absolute z-20 w-max max-w-72 rounded-xl bg-ink px-3 py-2 text-[13px] leading-snug text-panel shadow-pop"
      style={{
        ...(at > 50 ? { right: `calc(${100 - at}% - 24px)` } : { left: `calc(${at}% - 24px)` }),
        ...(below ? { top: 'calc(100% + 6px)' } : { bottom: 'calc(100% + 6px)' }),
      }}
    >
      <span className="block font-semibold">{name}</span>
      <span className="block">{event(p.x.event)}</span>
      <span className="block opacity-75">{[range(p.x), more].filter(Boolean).join(', ')}</span>
    </span>
  )
}
