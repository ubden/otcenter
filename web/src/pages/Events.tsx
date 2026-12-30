import { useMemo, useRef } from 'react'
import { useAreas, useDevices, useLibrary, useRetry } from '../api/queries'
import type { EventPage } from '../api/types'
import { useI18n } from '../i18n'
import { useAddress } from '../ui/address'
import { Button, Chip, Chips, Empty, ErrorNote, focusPage, Heading, Loading } from '../ui/base'
import { PageHead } from '../ui/Shell'
import { Band } from './events/Band'
import { type Incident, TOPICS, type Topic } from './events/incidents'
import { isOf, loaded, waitingKey } from './events/loaded'
import { Past } from './events/Past'
import { PlaceSelect } from './events/PlaceSelect'
import { reread } from './events/reread'
import { useSeen } from './events/useSeen'
import { Waiting } from './events/Waiting'
import { within } from './factory/areas'
import { jumpTo } from './log/jump'
import { useMoments } from './log/time'
import { usePages } from './log/usePages'

export { eventMark } from './events/incidents'

/** The most the server gives at once. */
const PAGE = 500
const rowsOf = (page: EventPage) => page.events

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
    pages,
    list: events,
    error,
    more,
    loading,
    older,
  } = usePages(device ? `/events?device=${device}` : '/events', ['events', device || 'all'], PAGE, rowsOf, reread)

  const { list: all, oldest, missing } = useMemo(() => loaded(pages ?? [], more), [pages, more])
  const here = useMemo(() => {
    if (!devices) return all
    const inside = area && areas ? within(areas, area) : undefined
    const isHere = isOf(inside ? devices.filter((d) => inside.has(d.area_id)) : devices)
    // What is about no device belongs to the plant and to none of its areas.
    return all.filter((x) => isHere(x.event) && (!inside || x.event.device_id))
  }, [all, area, areas, devices])
  const found = useMemo(
    () => here.filter((x) => (!topic || x.topic === topic) && (!waitingOnly || x.open)),
    [here, topic, waitingOnly],
  )
  const waiting = useMemo(() => found.filter((x) => x.open), [found])
  const past = useMemo(() => found.filter((x) => !x.open), [found])
  const marks = useSeen()
  // An answer from before the marking still brings what is on its way out.
  const waits = (x: Incident) => x.open && !marks.leaving.has(x.event.id)
  const open = here.filter(waits).length

  // Also while the record of a device is on its way, so that the keyboard stays where the choice was made.
  const place = devices && (
    <PlaceSelect area={area} device={device} onChange={(to) => change({ bolum: '', cihaz: '', ...to })} />
  )
  if (!events || !devices || !lib.ready) {
    const failed = (!events && error) || (!devices && devicesError) || (!lib.ready && lib.error)
    return (
      <>
        <PageHead title={t('nav_events')}>{place}</PageHead>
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
      <PageHead title={t('nav_events')} sub={t(waitingKey(open, missing), { n: open })}>
        {place}
      </PageHead>
      <div ref={box} className="flex flex-col gap-10 px-5 pb-16 sm:px-8">
        <div>
          <Chips label={t('event')} className="mb-5">
            <Chip
              on={waitingOnly}
              count={missing ? undefined : open}
              onClick={() => change({ bekleyen: waitingOnly ? '' : '1' })}
            >
              {t('events_open')}
            </Chip>
            <span aria-hidden="true" className="mx-1.5 my-1.5 w-px shrink-0 bg-line-strong" />
            {TOPICS.filter((k) => k === topic || here.some((x) => x.topic === k)).map((k) => (
              <Chip
                key={k}
                on={k === topic}
                count={here.filter((x) => x.topic === k && (!waitingOnly || waits(x))).length}
                onClick={() => change({ tur: k === topic ? '' : k })}
              >
                {t(`topic_${k}`)}
              </Chip>
            ))}
          </Chips>
          <Band
            list={found}
            since={oldest?.at ?? Date.now()}
            more={more}
            onPick={(x) => jumpTo(box.current?.querySelector(`[data-ids~="${x.event.id}"]`))}
            onDay={(day) => {
              const at = box.current?.querySelector<HTMLElement>(`[data-day="${day}"]`)
              const isBefore = !!oldest && day < oldest.at
              jumpTo(at ?? (isBefore ? box.current?.querySelector<HTMLElement>('[data-unloaded]') : undefined))
            }}
          />
          {more && oldest && (
            <p className="mt-3 max-w-prose text-[13px] text-ink-2">
              {t('events_cut', { n: events.length, when: on(oldest.at, true) })}
            </p>
          )}
        </div>
        <Waiting list={waiting} filtered={filtered} missing={missing} {...marks} />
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
              <p className="text-ink-2">
                {t(more ? 'events_past_none_here' : filtered ? 'events_past_none' : 'events_past_start')}
              </p>
            )}
          </section>
        )}
        {more && (
          <div data-unloaded className="jump-mark flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg">
            {oldest && (
              <p className="flex basis-full items-center gap-3 text-[13px] text-ink-2">
                <span aria-hidden="true" className="hatched h-3.5 w-14 shrink-0 rounded-[4px] opacity-50" />
                {t('events_unloaded', { when: on(oldest.at, true) })}
              </p>
            )}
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
