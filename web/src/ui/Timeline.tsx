import { Link } from 'react-router'
import { useDevices, useEvents, useRetry } from '../api/queries'
import { useI18n } from '../i18n'
import { RecipeChange } from '../pages/device/data/RecipeChange'
import { eventMark } from '../pages/Events'
import { isOf } from '../pages/events/loaded'
import { ErrorNote, Loading } from './base'
import { Mark } from './device'

/** The latest events of the plant or of one device on a line, newest first. */
export function Timeline({ device: only, limit }: { device?: string; limit: number }) {
  const { t, ago, when, event } = useI18n()
  const devices = useDevices().data
  const { data, error } = useEvents(only, limit)
  const events = devices ? data?.filter(isOf(devices)) : data
  const retry = useRetry()
  if (error && !events) return <ErrorNote error={error} onRetry={retry} />
  if (!events) return <Loading className="px-0 py-2 sm:px-0" />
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
            {only ? (
              <div className="min-w-0 flex-1">
                <p className="flex items-baseline justify-between gap-3">
                  <span className="min-w-0 break-words">{event(e)}</span>
                  {time}
                </p>
                <RecipeChange event={e} />
              </div>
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
                <p className="break-words text-ink-2">{event(e)}</p>
                <RecipeChange event={e} />
              </div>
            )}
          </li>
        )
      })}
    </ol>
  )
}
