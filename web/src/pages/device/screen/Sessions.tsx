import { CirclePlay, Eye, Hand, Hourglass, X } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../../api/client'
import { useAppState, useCan, useChange } from '../../../api/queries'
import type { Device, ScreenSeat, ScreenSession } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, Heading, IconButton } from '../../../ui/base'
import { useMoments } from '../../log/time'

/** Who is at the panel through OTCenter at this moment, and who waits for a place. */
export function Now({ device, seats }: { device: Device; seats: ScreenSeat[] }) {
  const { t, ago } = useI18n()
  const engineer = useCan('engineer')
  const me = useAppState().data?.user?.username
  const stop = useChange((seat: string) => api('DELETE', `/devices/${device.id}/screen/seats/${seat}`), 'screen')
  if (!seats.length) return null
  return (
    <section>
      <Heading>{t('screen_now')}</Heading>
      <ul className="divide-y divide-line border-y border-line">
        {seats.map((x) => {
          const Icon = !x.active ? Hourglass : x.control ? Hand : Eye
          return (
            <li key={x.id} className="flex items-center gap-3 py-2.5">
              <Icon size={17} aria-hidden="true" className={x.active ? 'text-ink' : 'text-ink-3'} />
              <span className="min-w-0 flex-1">
                <span className="font-medium">{x.user}</span>{' '}
                <span className="text-ink-2">
                  {t(x.active ? (x.control ? 'screen_controls' : 'screen_watches') : 'screen_waits')}
                </span>
                <span className="block text-[13px] text-ink-3">{t('screen_since', { t: ago(x.since) })}</span>
              </span>
              {(engineer || x.user === me) && (
                <IconButton label={t('screen_end_of', { name: x.user })} onClick={() => stop.mutate(x.id)}>
                  <X size={16} />
                </IconButton>
              )}
            </li>
          )
        })}
      </ul>
      <ErrorNote error={stop.error} />
    </section>
  )
}

/** Sessions that are shown at first. */
const FEW = 5

/** Past sessions. Somebody who took control left a reason, and mostly a recording. */
export function Past({ device, list }: { device: Device; list: ScreenSession[] }) {
  const { t, when, duration } = useI18n()
  const { on } = useMoments()
  const engineer = useCan('engineer')
  const [all, setAll] = useState(false)
  return (
    <section>
      <Heading>{t('screen_sessions')}</Heading>
      {list.length ? (
        <ul className="divide-y divide-line border-y border-line">
          {list.slice(0, all ? undefined : FEW).map((s) => {
            const Icon = s.control ? Hand : Eye
            const unusual = s.ending && s.ending !== 'left' && s.ending !== 'panel'
            return (
              <li key={s.id} className="flex items-start gap-3 py-3">
                <Icon size={17} aria-hidden="true" className={cx('mt-0.5', s.control ? 'text-ink' : 'text-ink-3')} />
                <span className="min-w-0 flex-1">
                  <span className="block">
                    <span className="font-medium">{s.user}</span>{' '}
                    <span className="text-ink-2">{t(s.control ? 'screen_controlled' : 'screen_watched')}</span>
                  </span>
                  {s.reason && <q className="block break-words">{s.reason}</q>}
                  <span className="block text-[13px] text-ink-3 tabular-nums" title={when(s.started_at)}>
                    {on(s.started_at)}
                    {s.ended_at && ` · ${duration(s.ended_at - s.started_at)}`}
                    {unusual && ` · ${t(`se_${s.ending as 'idle'}`)}`}
                  </span>
                </span>
                {engineer && s.recording != null && (
                  <Link
                    to={`/cihaz/${device.id}/kayit/${s.id}`}
                    viewTransition
                    className="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-full bg-ink/6 px-3 text-[13px] font-medium transition-colors hover:bg-ink/11"
                  >
                    <CirclePlay size={16} />
                    {t('screen_play')}
                  </Link>
                )}
              </li>
            )
          })}
        </ul>
      ) : (
        <p className="text-ink-2">{t('screen_sessions_none')}</p>
      )}
      {!all && list.length > FEW && (
        <Button variant="quiet" className="mt-2 -ml-3" onClick={() => setAll(true)}>
          {t('screen_sessions_all', { n: list.length })}
        </Button>
      )}
    </section>
  )
}
