import { ArrowRight } from 'lucide-react'
import { useMemo } from 'react'
import { Link } from 'react-router'
import { useAreas, useBackups, useDevices, useEvents, useLibrary, useStatuses } from '../api/queries'
import type { Event } from '../api/types'
import { type Key, useI18n } from '../i18n'
import { Button, cx, Empty } from '../ui/base'
import { DeviceArt, Mark, type Shown, STATE_COLOR, shown, URGENCY } from '../ui/device'
import { PageHead } from '../ui/Shell'
import { backupOf } from './device/HistoryTab'
import { eventMark } from './Events'
import { type Row, Stage } from './overview/Stage'

const HEADLINES = ['fault', 'offline', 'warning'] as const

export function Overview() {
  const { t } = useI18n()
  const areas = useAreas().data ?? []
  const devices = useDevices().data
  const statuses = useStatuses()
  const events = useEvents(undefined, 9).data ?? []
  const lib = useLibrary()

  // The wall keeps the order of the list: a device never leaves its place on the rail.
  const wall = useMemo<Row[]>(
    () =>
      (devices ?? []).map((d) => {
        const s = statuses.get(d.id)
        return { d, s, c: shown(d, s), entry: lib.byId.get(d.model_id) }
      }),
    [devices, statuses, lib],
  )
  const rows = useMemo(
    () => wall.toSorted((a, b) => URGENCY.indexOf(a.c) - URGENCY.indexOf(b.c) || (a.s?.since ?? 0) - (b.s?.since ?? 0)),
    [wall],
  )
  const count = (c: Shown) => rows.filter((r) => r.c === c).length
  const plant = areas.find((a) => !a.parent_id)

  if (devices && !devices.length) {
    return (
      <>
        <PageHead title={plant?.name ?? t('nav_overview')} />
        <Empty title={t('overview_empty_h')}>
          <p className="text-ink-2">{t('overview_empty_p')}</p>
          <Link to="/fabrika">
            <Button variant="primary">{t('add_device')}</Button>
          </Link>
        </Empty>
      </>
    )
  }
  if (!devices || !lib.ready) return null

  const worst = HEADLINES.find((c) => count(c))
  const attention = rows.filter((r) => ['fault', 'offline', 'warning'].includes(r.c))
  return (
    <>
      <Stage rows={wall} areas={areas}>
        <div className="flex flex-wrap items-end justify-between gap-x-10 gap-y-5">
          <div>
            <p className="text-ink-2">{plant?.name}</p>
            <h1 className="mt-1 max-w-3xl text-[clamp(28px,3.6vw,46px)] leading-[1.08] font-[620] tracking-[-0.028em] [font-stretch:112%]">
              {worst ? t(count(worst) === 1 ? `hl_${worst}_one` : `hl_${worst}`, { n: count(worst) }) : t('hl_ok')}
            </h1>
          </div>
          <ul className="flex flex-wrap gap-2">
            {URGENCY.filter((c) => count(c)).map((c) => (
              <li key={c}>
                <Link
                  to={`/cihazlar?durum=${c}`}
                  className="inline-flex h-9 items-center gap-2 rounded-full bg-ink/8 px-3.5 text-[13px] transition-colors hover:bg-ink/15"
                >
                  <Mark c={c} />
                  <span className="font-semibold tabular-nums">{count(c)}</span>
                  <span className="text-ink-2">{t(`c_${c}` as Key)}</span>
                </Link>
              </li>
            ))}
          </ul>
        </div>
      </Stage>
      <div className="grid gap-x-14 gap-y-12 px-5 py-9 sm:px-8 xl:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
        <div className="flex min-w-0 flex-col gap-12">
          {attention.length > 0 && <Attention rows={attention} />}
          <Programs rows={rows} />
        </div>
        <Timeline events={events} />
      </div>
    </>
  )
}

const Heading = ({ children, to }: { children: string; to?: string }) => {
  const { t } = useI18n()
  return (
    <div className="mb-4 flex items-baseline justify-between gap-4">
      <h2 className="text-lg font-semibold">{children}</h2>
      {to && (
        <Link
          to={to}
          className="group inline-flex items-center gap-1 text-[13px] font-medium text-ink-2 hover:text-ink"
        >
          {t('show_all')}
          <ArrowRight size={14} className="transition-transform group-hover:translate-x-0.5" />
        </Link>
      )}
    </div>
  )
}

function Attention({ rows }: { rows: Row[] }) {
  const { t, ago, text } = useI18n()
  const areas = useAreas().data ?? []
  return (
    <section>
      <Heading>{t('overview_attention')}</Heading>
      <ul className="divide-y divide-line border-y border-line">
        {rows.slice(0, 8).map(({ d, s, c, entry }) => {
          const found = s?.diagnostics.find((x) => x.severity !== 'info')
          const why = found
            ? text(found.text)
            : s?.error_kind
              ? t(`err_device_${s.error_kind}`)
              : s && s.mode !== 'unknown'
                ? t(`m_${s.mode}`)
                : ''
          return (
            <li key={d.id}>
              <Link
                to={`/cihaz/${d.id}`}
                viewTransition
                className="group flex items-center gap-5 py-4 transition-colors hover:bg-raised sm:-mx-4 sm:rounded-xl sm:px-4"
              >
                <span className="grid h-20 w-24 shrink-0 place-items-center transition-transform duration-300 group-hover:scale-105">
                  <DeviceArt model={entry?.model} status={s ?? null} fit={{ w: 96, h: 80 }} />
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-base font-semibold">{d.name}</span>
                  <span className="block text-ink-2">{why}</span>
                  <span className="block truncate text-[13px] text-ink-3">
                    {[areas.find((a) => a.id === d.area_id)?.name, d.asset_tag, s && ago(s.since)]
                      .filter(Boolean)
                      .join(' · ')}
                  </span>
                </span>
                <span className={cx('flex shrink-0 items-center gap-1.5 font-medium max-sm:hidden', STATE_COLOR[c])}>
                  <Mark c={c} />
                  {t(`c_${c}`)}
                </span>
              </Link>
            </li>
          )
        })}
      </ul>
    </section>
  )
}

/** One field per device: filled when its program is stored. */
function Programs({ rows }: { rows: Row[] }) {
  const { t } = useI18n()
  const backups = useBackups()
  const list = rows
    .map((r) => ({ ...r, b: backupOf(backups.get(r.d.id)) }))
    .sort((x, y) => Number(!!y.b.at) - Number(!!x.b.at) || Number(y.b.failed) - Number(x.b.failed))
  const stored = list.filter((x) => x.b.at).length
  const few = list.length <= 30
  return (
    <section>
      <Heading to="/cihazlar">{t('overview_backups')}</Heading>
      <div className="flex flex-wrap items-end gap-x-8 gap-y-4">
        <p className="leading-none">
          <span className="text-[52px] font-[620] tracking-[-0.04em] tabular-nums [font-stretch:112%]">{stored}</span>
          <span className="text-2xl text-ink-3 tabular-nums">/{list.length}</span>
        </p>
        <p className="max-w-xs pb-1 text-ink-2">{t('programs_p')}</p>
      </div>
      <ul className={cx('mt-5 flex', few ? 'gap-1' : 'flex-wrap gap-[3px]')}>
        {list.map(({ d, b }) => {
          const state = b.failed ? 'failed' : b.at ? 'stored' : 'none'
          const label = `${d.name}: ${t(`backup_state_${state}`)}`
          return (
            <li key={d.id} className={few ? 'min-w-0 flex-1' : ''}>
              <Link
                to={`/cihaz/${d.id}?sekme=history`}
                title={label}
                aria-label={label}
                className={cx(
                  'block transition-transform hover:-translate-y-0.5',
                  few ? 'h-9 rounded-[7px]' : 'size-3.5 rounded-[4px]',
                  state === 'stored' && 'bg-ink',
                  state === 'failed' && 'bg-warn',
                  state === 'none' && 'hatched',
                )}
              />
            </li>
          )
        })}
      </ul>
      <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[13px] text-ink-2">
        {(['stored', 'failed', 'none'] as const)
          .filter((s) => list.some(({ b }) => (b.failed ? 'failed' : b.at ? 'stored' : 'none') === s))
          .map((s) => (
            <li key={s} className="flex items-center gap-2">
              <span
                className={cx(
                  'size-2.5 rounded-[3px]',
                  s === 'stored' ? 'bg-ink' : s === 'failed' ? 'bg-warn' : 'hatched',
                )}
              />
              {t(`backup_state_${s}`)}
            </li>
          ))}
      </ul>
    </section>
  )
}

function Timeline({ events }: { events: Event[] }) {
  const { t, ago, when, event } = useI18n()
  const devices = useDevices().data
  return (
    <section className="min-w-0">
      <Heading to="/olaylar">{t('overview_events')}</Heading>
      {events.length ? (
        <ol className="relative before:absolute before:inset-y-3 before:left-[6.5px] before:w-px before:bg-line">
          {events.map((e) => {
            const device = devices?.find((d) => d.id === e.device_id)
            return (
              <li key={e.id} className="relative flex gap-4 pb-5 last:pb-0">
                <span className="z-10 mt-0.5 h-5 shrink-0 bg-sheet py-[3px]">
                  <Mark c={eventMark(e)} />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="flex items-baseline justify-between gap-3">
                    {device ? (
                      <Link to={`/cihaz/${device.id}`} className="truncate font-medium hover:underline">
                        {device.name}
                      </Link>
                    ) : (
                      <span className="font-medium">OTCenter</span>
                    )}
                    <time
                      dateTime={new Date(e.at).toISOString()}
                      title={when(e.at)}
                      className="shrink-0 text-[13px] text-ink-3 tabular-nums"
                    >
                      {ago(e.at)}
                    </time>
                  </p>
                  <p className="text-ink-2">{event(e)}</p>
                </div>
              </li>
            )
          })}
        </ol>
      ) : (
        <p className="text-ink-2">{t('events_none')}</p>
      )}
    </section>
  )
}
