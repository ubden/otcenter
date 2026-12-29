import { ArrowRight } from 'lucide-react'
import { useMemo } from 'react'
import { Link } from 'react-router'
import { useAreas, useBackupList, useDevices, useLibrary, useRetry, useStatuses, useStatusList } from '../api/queries'
import { type Key, useI18n } from '../i18n'
import { cx, ErrorNote, Heading, Loading } from '../ui/base'
import { alarming, DeviceArt, Mark, type Shown, STATE_COLOR, shown, URGENCY, useReason } from '../ui/device'
import { Failed } from '../ui/Failed'
import { DISPLAY, StageLoading, StageSurface } from '../ui/stage'
import { Timeline } from '../ui/Timeline'
import { backupOf } from './device/history/way'
import { FirstDevice } from './devices/FirstDevice'
import { type Row, Stage } from './overview/Stage'

const HEADLINES = ['fault', 'offline', 'warning', 'unknown'] as const
/** Devices in trouble that are named one by one. */
const NAMED = 8

export function Overview() {
  const { t } = useI18n()
  const areas = useAreas().data ?? []
  const { data: devices, error } = useDevices()
  const retry = useRetry()
  const statuses = useStatuses()
  // Without the states the headline would claim something about the plant that nobody knows yet.
  const asking = useStatusList().isPending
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

  if (!devices || !lib.ready || asking) {
    const failed = error ?? lib.error
    if (failed) return <Failed error={failed} onRetry={retry} />
    return (
      <>
        <StageLoading className="min-h-[500px]" />
        <Loading />
      </>
    )
  }
  if (!devices.length) {
    return (
      <StageSurface className="min-h-full">
        <span aria-hidden="true" className="din-rail absolute inset-x-0 top-1/3 h-4 opacity-70" />
        <div className="relative z-2 flex min-h-[70dvh] flex-col items-start justify-end gap-5 px-5 pb-12 sm:px-8">
          <div>
            <p className="text-ink-2">{plant?.name}</p>
            <h1 className={cx('mt-1', DISPLAY)}>{t('overview_empty_h')}</h1>
          </div>
          <FirstDevice onStage />
        </div>
      </StageSurface>
    )
  }

  const worst = HEADLINES.find((c) => count(c))
  // Nothing is said about devices that OTCenter was told not to contact.
  const calm = count('none') === rows.length ? 'hl_none' : count('none') ? 'hl_ok_watched' : 'hl_ok'
  const attention = rows.filter((r) => alarming(r.c))
  return (
    <>
      <Stage rows={wall} areas={areas}>
        <div className="flex flex-wrap items-end justify-between gap-x-10 gap-y-5">
          <div>
            <p className="text-ink-2">{plant?.name}</p>
            <h1 className={cx('mt-1 max-w-3xl', DISPLAY)}>
              {worst ? t(count(worst) === 1 ? `hl_${worst}_one` : `hl_${worst}`, { n: count(worst) }) : t(calm)}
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
        <section className="min-w-0">
          <Heading to="/olaylar">{t('overview_events')}</Heading>
          <Timeline limit={9} />
        </section>
      </div>
    </>
  )
}

function Attention({ rows }: { rows: Row[] }) {
  const { t, ago } = useI18n()
  const areas = useAreas().data ?? []
  const reason = useReason()
  const named = rows.slice(0, rows.length > NAMED + 1 ? NAMED : rows.length)
  return (
    <section>
      <Heading>{t('overview_attention')}</Heading>
      <ul className="divide-y divide-line border-y border-line">
        {named.map(({ d, s, c, entry }) => {
          const why = reason(s) || (s && s.mode !== 'unknown' ? t(`m_${s.mode}`) : '')
          const state = (
            <>
              <Mark c={c} />
              {t(`c_${c}`)}
            </>
          )
          return (
            <li key={d.id}>
              <Link
                to={`/cihaz/${d.id}`}
                viewTransition
                className="group flex items-center gap-5 py-4 transition-colors hover:bg-raised max-sm:gap-4 sm:-mx-4 sm:rounded-xl sm:px-4"
              >
                <span className="grid h-20 w-24 shrink-0 place-items-center transition-transform duration-300 group-hover:scale-105">
                  <DeviceArt model={entry?.model} status={s ?? null} fit={{ w: 96, h: 80 }} />
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-base font-semibold">{d.name}</span>
                  <span className={cx('flex items-center gap-1.5 font-medium sm:hidden', STATE_COLOR[c])}>{state}</span>
                  <span className="block text-ink-2">{why}</span>
                  <span className="block truncate text-[13px] text-ink-3">
                    {[areas.find((a) => a.id === d.area_id)?.name, d.asset_tag, s && ago(s.since)]
                      .filter(Boolean)
                      .join(' · ')}
                  </span>
                </span>
                <span className={cx('flex shrink-0 items-center gap-1.5 font-medium max-sm:hidden', STATE_COLOR[c])}>
                  {state}
                </span>
              </Link>
            </li>
          )
        })}
      </ul>
      {named.length < rows.length && (
        <Link
          to="/cihazlar?sirala=condition"
          viewTransition
          className="mt-3 inline-flex min-h-8 items-center gap-1 text-[13px] font-medium text-ink-2 hover:text-ink"
        >
          {t('attention_more', { n: rows.length - named.length })}
          <ArrowRight size={14} />
        </Link>
      )}
    </section>
  )
}

/** The order in which the fields stand, with what they look like. */
const KEPT = {
  stored: 'bg-ink',
  maybe: 'outdated-maybe',
  changed: 'outdated',
  failed: 'bg-warn',
  none: 'hatched',
}
type Kept = keyof typeof KEPT
const KEPT_ORDER = Object.keys(KEPT) as Kept[]

const keptOf = ({ at, failed, changed }: ReturnType<typeof backupOf>): Kept =>
  failed ? 'failed' : !at ? 'none' : changed === 'sure' ? 'changed' : changed ? 'maybe' : 'stored'

/** One field per device: filled when its program is stored. */
function Programs({ rows }: { rows: Row[] }) {
  const { t } = useI18n()
  const { data, error } = useBackupList()
  const retry = useRetry()
  const backups = useMemo(() => new Map(data?.map((b) => [b.device_id, b])), [data])
  if (!data)
    return (
      <section>
        <Heading to="/cihazlar?sirala=last_backup">{t('overview_backups')}</Heading>
        {error ? <ErrorNote error={error} onRetry={retry} /> : <Loading className="px-0 py-2 sm:px-0" />}
      </section>
    )
  const list = rows
    .map((r) => {
      const b = backupOf(backups.get(r.d.id))
      return { d: r.d, at: b.at, kept: keptOf(b) }
    })
    .sort((x, y) => KEPT_ORDER.indexOf(x.kept) - KEPT_ORDER.indexOf(y.kept))
  const stored = list.filter((x) => x.at).length
  const few = list.length <= 30
  return (
    <section>
      <Heading to="/cihazlar?sirala=last_backup">{t('overview_backups')}</Heading>
      <div className="flex flex-wrap items-end gap-x-8 gap-y-4">
        <p className="leading-none">
          <span className="text-[52px] font-[620] tracking-[-0.04em] tabular-nums [font-stretch:112%]">{stored}</span>
          <span className="text-2xl text-ink-3 tabular-nums">/{list.length}</span>
        </p>
        <p className="max-w-xs pb-1 text-ink-2">{t('programs_p')}</p>
      </div>
      <ul className={cx('mt-5 flex', few ? 'gap-1' : 'flex-wrap gap-[3px]')}>
        {list.map(({ d, kept }) => {
          const label = `${d.name}: ${t(`backup_state_${kept}`)}`
          return (
            <li key={d.id} className={few ? 'min-w-0 flex-1' : ''}>
              <Link
                to={`/cihaz/${d.id}?sekme=history`}
                title={label}
                aria-label={label}
                className={cx(
                  'block transition-transform hover:-translate-y-0.5',
                  few ? 'h-9 rounded-[7px]' : 'size-3.5 rounded-[4px]',
                  KEPT[kept],
                )}
              />
            </li>
          )
        })}
      </ul>
      <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[13px] text-ink-2">
        {KEPT_ORDER.filter((s) => list.some((x) => x.kept === s)).map((s) => (
          <li key={s} className="flex items-center gap-2">
            <span className={cx('size-2.5 rounded-[3px]', KEPT[s])} />
            {t(`backup_state_${s}`)}
          </li>
        ))}
      </ul>
    </section>
  )
}
