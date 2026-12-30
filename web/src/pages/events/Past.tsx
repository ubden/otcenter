import { memo, useMemo } from 'react'
import { Link } from 'react-router'
import { useDevices } from '../../api/queries'
import type { Device } from '../../api/types'
import { useI18n } from '../../i18n'
import { Mark } from '../../ui/device'
import { RecipeChange } from '../device/data/RecipeChange'
import { Day } from '../log/Day'
import { byDay, startOfDay } from '../log/days'
import { useMoments } from '../log/time'
import { endingsIn, endingsOf, eventMark, type Group, grouped, type Incident, isSame } from './incidents'
import { useEnding } from './useEnding'
import { useSpans } from './words'

/** From this many on, the same thing on the same day is one line. */
const FLAPS = 3

/** What was seen or did not need anybody, day by day on a line. */
export function Past({ list }: { list: Incident[] }) {
  const devices = useDevices().data
  const ending = useEnding()
  const now = Date.now()
  const byId = useMemo(() => new Map(devices?.map((d) => [d.id, d])), [devices])
  const days = useMemo(
    () => byDay(list, (x) => x.event.at).map(([day, all]) => [day, grouped(all, FLAPS)] as const),
    [list],
  )
  return days.map(([day, groups]) => (
    <Day key={day} at={day} lines={groups.length}>
      <ol className="past-line relative">
        {groups.map((g) => (
          <PastLine
            key={g.at(-1)!.event.id}
            group={g}
            device={byId.get(g[0].event.device_id ?? '')}
            ends={endingsOf(g, ending, now)}
          />
        ))}
      </ol>
    </Day>
  ))
}

interface LineProps {
  group: Group
  device: Device | undefined
  /** See `endingsOf`. */
  ends: string
}

const PastLine = memo(function PastLine({ group, device, ends }: LineProps) {
  const { t, event } = useI18n()
  const { time } = useMoments()
  const [newest] = group
  const e = newest.event
  const { at, range, length, repeated } = useSpans(e.at)
  const endings = endingsIn(ends)
  const end = endings[0]!
  const later = newest.to !== null && startOfDay(newest.to) !== startOfDay(e.at)
  const seen = ({ event: { acknowledged_by: who, acknowledged_at: when } }: Incident) =>
    who && when && t('acknowledged_at', { who, when: at(when, true) })
  const told = (...parts: (string | false | null | 0)[]) => parts.filter(Boolean).join(' · ')
  const notes = told(
    // The end is told already when the event itself is the end.
    e.severity !== 'info' && length(newest, end),
    later && t('ev_until', { when: at(newest.to!, true) }),
    seen(newest),
  )
  return (
    <li
      id={`olay-${e.id}`}
      data-ids={group.map((x) => x.event.id).join(' ')}
      className="jump-mark relative grid grid-cols-[2.75rem_16px_minmax(0,1fr)] gap-x-3 rounded-lg pb-4 last:pb-0"
    >
      <time
        dateTime={new Date(e.at).toISOString()}
        className="text-right text-[13px] leading-[21px] text-ink-3 tabular-nums"
      >
        {time(e.at)}
      </time>
      <span className="z-1 grid h-5.5 place-items-center self-start bg-sheet">
        {/* Colour is kept for what still waits. */}
        <Mark c={eventMark(e)} className="opacity-75 grayscale" />
      </span>
      <div className="min-w-0">
        <p className="break-words text-ink-2">
          {device ? (
            <Link to={`/cihaz/${device.id}`} viewTransition className="font-medium text-ink hover:underline">
              {device.name}
            </Link>
          ) : (
            <span className="font-medium text-ink">OTCenter</span>
          )}
          <span className="ml-2">{event(e)}</span>
          {group.length > 1 && (
            <span className="ml-2 font-medium text-ink tabular-nums">{t('times_n', { n: group.length })}</span>
          )}
        </p>
        <RecipeChange event={e} />
        {notes && group.length === 1 && <p className="text-[13px] text-ink-3">{notes}</p>}
        {group.length > 1 && (
          <details className="text-[13px] text-ink-3">
            <summary className="w-fit py-0.5 hover:text-ink">{repeated(group)}</summary>
            <ul className="mt-1 columns-[22rem] tabular-nums">
              {group.map((x, i) => (
                <li key={x.event.id}>{told(range(x), length(x, endings[i]!), seen(x))}</li>
              ))}
            </ul>
          </details>
        )}
      </div>
    </li>
  )
}, isUnchanged)

function isUnchanged(a: LineProps, b: LineProps) {
  return a.device === b.device && a.ends === b.ends && isSame(a.group, b.group)
}
