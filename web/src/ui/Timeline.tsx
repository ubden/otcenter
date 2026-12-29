import { Link } from 'react-router'
import { useDevices } from '../api/queries'
import type { Event } from '../api/types'
import { useI18n } from '../i18n'
import { eventMark } from '../pages/Events'
import { Mark } from './device'

/** Events on a line, newest first. */
export function Timeline({ events, hideDevice }: { events: Event[]; hideDevice?: boolean }) {
  const { t, ago, when, event } = useI18n()
  const devices = useDevices().data
  if (!events.length) return <p className="text-ink-2">{t('events_none')}</p>
  return (
    <ol className="relative before:absolute before:inset-y-3 before:left-[6.5px] before:w-px before:bg-line">
      {events.map((e) => {
        const device = devices?.find((d) => d.id === e.device_id)
        const time = (
          <time
            dateTime={new Date(e.at).toISOString()}
            title={when(e.at)}
            className="shrink-0 text-[13px] text-ink-3 tabular-nums"
          >
            {ago(e.at)}
          </time>
        )
        return (
          <li key={e.id} className="relative flex gap-4 pb-5 last:pb-0">
            <span className="z-10 mt-0.5 h-5 shrink-0 bg-sheet py-[3px]">
              <Mark c={eventMark(e)} />
            </span>
            {hideDevice ? (
              <p className="flex min-w-0 flex-1 items-baseline justify-between gap-3">
                <span>{event(e)}</span>
                {time}
              </p>
            ) : (
              <div className="min-w-0 flex-1">
                <p className="flex items-baseline justify-between gap-3">
                  {device ? (
                    <Link to={`/cihaz/${device.id}`} viewTransition className="truncate font-medium hover:underline">
                      {device.name}
                    </Link>
                  ) : (
                    <span className="font-medium">OTCenter</span>
                  )}
                  {time}
                </p>
                <p className="text-ink-2">{event(e)}</p>
              </div>
            )}
          </li>
        )
      })}
    </ol>
  )
}
