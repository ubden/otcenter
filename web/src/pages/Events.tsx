import { useState } from 'react'
import { Link } from 'react-router'
import { api } from '../api/client'
import { useCan, useChange, useDevices, useEvents } from '../api/queries'
import type { Event } from '../api/types'
import { useI18n } from '../i18n'
import { Button, cx, Empty, Panel } from '../ui/base'
import { Mark, type Shown } from '../ui/device'
import { PageHead } from '../ui/Shell'

export const eventMark = (e: Event): Shown =>
  e.kind === 'device.offline'
    ? 'offline'
    : e.severity === 'fault'
      ? 'fault'
      : e.severity === 'warning'
        ? 'warning'
        : 'ok'

export function EventRow({ e, compact, hideDevice }: { e: Event; compact?: boolean; hideDevice?: boolean }) {
  const { t, ago, when, event } = useI18n()
  const device = useDevices().data?.find((d) => d.id === e.device_id)
  const operator = useCan('operator')
  const ack = useChange(() => api('POST', `/events/${e.id}/ack`), 'events')
  const open = !e.acknowledged_at && e.severity !== 'info'
  return (
    <li
      className={cx(
        'flex flex-wrap items-start gap-x-3 gap-y-1 px-4 py-2.5',
        !open && e.severity !== 'info' && 'opacity-70',
      )}
    >
      <Mark c={eventMark(e)} className="mt-1" />
      <div className="min-w-0 flex-1 basis-52">
        {!hideDevice && device && (
          <Link to={`/cihaz/${device.id}`} className="font-medium hover:underline">
            {device.name}
          </Link>
        )}
        <p className={cx(hideDevice ? '' : 'text-[13px] text-ink-2')}>{event(e)}</p>
        {e.acknowledged_by && !compact && (
          <p className="text-[13px] text-ink-3">{t('acknowledged', { who: e.acknowledged_by })}</p>
        )}
      </div>
      <span className="ml-auto flex items-start gap-3">
        {open && operator && !compact && (
          <Button small busy={ack.isPending} onClick={() => ack.mutate()}>
            {t('acknowledge')}
          </Button>
        )}
        <time
          dateTime={new Date(e.at).toISOString()}
          title={when(e.at)}
          className="shrink-0 pt-0.5 text-right text-[13px] text-ink-3 tabular-nums"
        >
          {compact ? ago(e.at) : when(e.at)}
        </time>
      </span>
    </li>
  )
}

export function EventsPage() {
  const { t } = useI18n()
  const [openOnly, setOpenOnly] = useState(false)
  const all = useEvents(undefined, 500).data ?? []
  const list = openOnly ? all.filter((e) => !e.acknowledged_at && e.severity !== 'info') : all
  return (
    <>
      <PageHead title={t('nav_events')}>
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={openOnly}
            onChange={(e) => setOpenOnly(e.target.checked)}
            className="size-4 accent-accent"
          />
          {t('events_open')}
        </label>
      </PageHead>
      <div className="px-5 pb-6">
        <Panel>
          {list.length ? (
            <ul className="divide-y divide-line">
              {list.map((e) => (
                <EventRow key={e.id} e={e} />
              ))}
            </ul>
          ) : (
            <Empty title={t('events_none')} />
          )}
        </Panel>
      </div>
    </>
  )
}
