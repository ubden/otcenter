import { useMemo, useRef } from 'react'
import { useAreas, useDevices, useLibrary, useRetry } from '../api/queries'
import type { Event } from '../api/types'
import { useI18n } from '../i18n'
import { useAddress } from '../ui/address'
import { Button, Chip, Chips, Empty, ErrorNote, focusPage, Heading, Loading } from '../ui/base'
import { PageHead } from '../ui/Shell'
import { Band } from './events/Band'
import { incidents, TOPICS, type Topic } from './events/incidents'
import { Past } from './events/Past'
import { PlaceSelect } from './events/PlaceSelect'
import { Waiting } from './events/Waiting'
import { within } from './factory/areas'
import { jumpTo } from './log/jump'
import { useMoments } from './log/time'
import { usePages } from './log/usePages'

export { eventMark } from './events/incidents'

/** The most the server gives at once. */
const PAGE = 500

export function EventsPage() {
  const { t } = useI18n()
  const { on } = useMoments()
  const [params, change] = useAddress()
  const area = params.get('bolum') ?? ''
  const device = params.get('cihaz') ?? ''
  const topic = (params.get('tur') ?? '') as Topic | ''
  const waitingOnly = params.has('bekleyen')
  const areas = useAreas().data
  const { data: devices, error: devicesError } = useDevices()
  const lib = useLibrary()
  const retry = useRetry()
  const box = useRef<HTMLDivElement>(null)
  // A device has its own record, which reaches further back than its share of the whole plant.
  const {
    list: events,
    error,
    more,
    loading,
    older,
  } = usePages<Event>(device ? `/events?device=${device}` : '/events', ['events', device || 'all'], PAGE)

  const all = useMemo(() => incidents(events ?? []), [events])
  const here = useMemo(() => {
    if (!area || !areas || !devices) return all
    const inside = within(areas, area)
    const ids = new Set(devices.filter((d) => inside.has(d.area_id)).map((d) => d.id))
    return all.filter((x) => ids.has(x.event.device_id ?? ''))
  }, [all, area, areas, devices])
  const found = useMemo(
    () => here.filter((x) => (!topic || x.topic === topic) && (!waitingOnly || x.open)),
    [here, topic, waitingOnly],
  )
  const waiting = useMemo(() => found.filter((x) => x.open), [found])
  const past = useMemo(() => found.filter((x) => !x.open), [found])
  const open = here.filter((x) => x.open).length

  if (!events || !devices || !lib.ready) {
    const failed = (!events && error) || (!devices && devicesError) || (!lib.ready && lib.error)
    return (
      <>
        <PageHead title={t('nav_events')} />
        {failed ? (
          <div className="px-5 sm:px-8">
            <ErrorNote error={failed} onRetry={retry} />
          </div>
        ) : (
          <Loading />
        )}
      </>
    )
  }
  const oldest = events.at(-1)
  const filtered = !!(area || device || topic || waitingOnly)
  if (!oldest && !filtered) {
    return (
      <>
        <PageHead title={t('nav_events')} />
        <Empty title={t('events_none')}>
          <p className="text-ink-2">{t('events_none_p')}</p>
        </Empty>
      </>
    )
  }
  return (
    <>
      <PageHead
        title={t('nav_events')}
        sub={open ? t(open === 1 ? 'events_waiting_one' : 'events_waiting_n', { n: open }) : t('events_clear')}
      >
        <PlaceSelect area={area} device={device} onChange={(place) => change({ bolum: '', cihaz: '', ...place })} />
      </PageHead>
      <div ref={box} className="flex flex-col gap-10 px-5 pb-16 sm:px-8">
        <div>
          <Chips label={t('event')} className="mb-5">
            <Chip on={waitingOnly} count={open} onClick={() => change({ bekleyen: waitingOnly ? '' : '1' })}>
              {t('events_open')}
            </Chip>
            <span aria-hidden="true" className="mx-1.5 my-1.5 w-px shrink-0 bg-line-strong" />
            {TOPICS.filter((k) => k === topic || here.some((x) => x.topic === k)).map((k) => (
              <Chip
                key={k}
                on={k === topic}
                count={here.filter((x) => x.topic === k && (!waitingOnly || x.open)).length}
                onClick={() => change({ tur: k === topic ? '' : k })}
              >
                {t(`topic_${k}`)}
              </Chip>
            ))}
          </Chips>
          <Band
            list={found}
            since={oldest?.at ?? Date.now()}
            cut={more}
            onPick={(x) => jumpTo(box.current?.querySelector(`[data-ids~="${x.event.id}"]`))}
            onDay={(day) => jumpTo(box.current?.querySelector(`[data-day="${day}"]`))}
          />
          {more && oldest && (
            <p className="mt-3 max-w-prose text-[13px] text-ink-2">
              {t('events_cut', { n: events.length, when: on(oldest.at, true) })}
            </p>
          )}
        </div>
        <Waiting list={waiting} filtered={filtered} />
        {!found.length && (
          <Button
            className="-mt-4 self-start"
            onClick={(e) => {
              focusPage(e.currentTarget)
              change({ bolum: '', cihaz: '', tur: '', bekleyen: '' })
            }}
          >
            {t('filters_clear')}
          </Button>
        )}
        {!waitingOnly && found.length > 0 && (
          <section>
            <Heading>{t('events_past')}</Heading>
            {past.length ? (
              <Past list={past} />
            ) : (
              <p className="text-ink-2">{t(filtered ? 'events_past_none' : 'events_past_start')}</p>
            )}
          </section>
        )}
        {more && (
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
            <Button busy={loading} onClick={() => older()}>
              {t('events_older')}
            </Button>
            <ErrorNote error={error} />
          </div>
        )}
      </div>
    </>
  )
}
