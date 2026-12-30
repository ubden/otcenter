import { ArrowRight, Unplug } from 'lucide-react'
import { memo, type ReactNode, useMemo } from 'react'
import { Link } from 'react-router'
import {
  useAreas,
  useBackupList,
  useDevices,
  useLibrary,
  useLostWays,
  useRetry,
  useStatuses,
  useStatusList,
} from '../api/queries'
import { useI18n } from '../i18n'
import { headline, type LostWay, lostWays } from '../ui/attention'
import { cx, ErrorNote, Heading, Loading } from '../ui/base'
import { alarming, DeviceArt, Mark, type Shown, STATE_COLOR, shown, URGENCY, useReason } from '../ui/device'
import { Failed } from '../ui/Failed'
import { DISPLAY, StageLoading, StageSurface } from '../ui/stage'
import { Timeline } from '../ui/Timeline'
import { CopyStateLine } from './copies/StateLine'
import { backupOf } from './device/history/way'
import { isReporter } from './device/values/readings'
import { FirstDevice } from './devices/FirstDevice'
import { type Row, Stage } from './overview/Stage'

/** Devices in trouble that are named one by one. */
const NAMED = 8

export function Overview() {
  const { t } = useI18n()
  const areas = useAreas().data ?? []
  const { data: devices, error } = useDevices()
  const retry = useRetry()
  const statuses = useStatuses()
  const states = useStatusList()
  const lost = useLostWays()
  // Without the states the headline would claim something about the plant that nobody knows yet.
  const asking = states.isPending || lost.isPending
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
  const ways = useMemo(() => lostWays(lost.data ?? [], devices ?? [], statuses), [lost.data, devices, statuses])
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

  const worst = headline(
    rows.map((r) => r.c),
    ways.length,
  )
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
              {worst ? t(worst.n === 1 ? `hl_${worst.c}_one` : `hl_${worst.c}`, { n: worst.n }) : t(calm)}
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
                  <span className="text-ink-2">{t(`c_${c}`)}</span>
                </Link>
              </li>
            ))}
          </ul>
        </div>
      </Stage>
      <div className="grid gap-x-14 gap-y-12 px-5 py-9 sm:px-8 xl:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
        <div className="flex min-w-0 flex-col gap-12">
          {attention.length + ways.length > 0 && <Attention ways={ways} rows={attention} />}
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

/** One entry of what needs somebody. `c` gives the mark and the colour of its state. */
function Case({
  to,
  art,
  name,
  c,
  state,
  why,
  sub,
}: {
  to: string
  art: ReactNode
  name: string
  c: Shown
  state: string
  why: string
  sub: string
}) {
  const said = (
    <>
      <Mark c={c} />
      {state}
    </>
  )
  return (
    <li>
      <Link
        to={to}
        viewTransition
        className="group flex items-center gap-5 py-4 transition-colors hover:bg-raised max-sm:gap-4 sm:-mx-4 sm:rounded-xl sm:px-4"
      >
        <span className="grid h-20 w-24 shrink-0 place-items-center transition-transform duration-300 group-hover:scale-105">
          {art}
        </span>
        <span className="min-w-0 flex-1">
          <span className="block truncate text-base font-semibold">{name}</span>
          <span className={cx('flex items-center gap-1.5 font-medium sm:hidden', STATE_COLOR[c])}>{said}</span>
          <span className="block text-ink-2">{why}</span>
          <span className="block truncate text-[13px] text-ink-3">{sub}</span>
        </span>
        <span className={cx('flex shrink-0 items-center gap-1.5 font-medium max-sm:hidden', STATE_COLOR[c])}>
          {said}
        </span>
      </Link>
    </li>
  )
}

/** The lost ways come first: behind each of them nobody sees whether there is more. */
function Attention({ ways, rows }: { ways: LostWay[]; rows: Row[] }) {
  const { t, ago, text } = useI18n()
  const areas = useAreas().data ?? []
  const reason = useReason()
  const named = rows.slice(0, rows.length > NAMED + 1 ? NAMED : rows.length)
  return (
    <section>
      <Heading>{t('overview_attention')}</Heading>
      <ul className="divide-y divide-line border-y border-line">
        {ways.map((w) => (
          <Case
            key={w.way}
            to="/olaylar?tur=link"
            art={<Unplug size={36} strokeWidth={1.4} className="text-ink-3" aria-hidden="true" />}
            name={w.way}
            c="offline"
            state={t('c_way')}
            why={text(w.text)}
            sub={w.devices ? t('way_behind', { n: w.devices }) : t('way_behind_some')}
          />
        ))}
        {named.map(({ d, s, c, entry }) => (
          <Case
            key={d.id}
            to={`/cihaz/${d.id}`}
            art={<DeviceArt model={entry?.model} status={s ?? null} fit={{ w: 96, h: 80 }} />}
            name={d.name}
            c={c}
            state={t(`c_${c}`)}
            why={reason(s) || (s && s.mode !== 'unknown' ? t(`m_${s.mode}`) : '')}
            sub={[areas.find((a) => a.id === d.area_id)?.name, d.asset_tag, s && c !== 'told' && ago(s.since)]
              .filter(Boolean)
              .join(' · ')}
          />
        ))}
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

/** A plant has hundreds of these, and what a device answers changes none of them. */
const Field = memo(({ id, name, kept, few }: { id: string; name: string; kept: Kept; few: boolean }) => {
  const { t } = useI18n()
  const label = `${name}: ${t(`backup_state_${kept}`)}`
  return (
    <li className={few ? 'min-w-0 flex-1' : ''}>
      <Link
        to={`/cihaz/${id}?sekme=history`}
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
})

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
      return { d: r.d, at: b.at, kept: keptOf(b), reporter: isReporter(r.entry, r.d.driver) }
    })
    // A sensor has no program that could be missing.
    .filter((x) => x.at || !x.reporter)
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
        {list.map(({ d, kept }) => (
          <Field key={d.id} id={d.id} name={d.name} kept={kept} few={few} />
        ))}
      </ul>
      <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[13px] text-ink-2">
        {KEPT_ORDER.filter((s) => list.some((x) => x.kept === s)).map((s) => (
          <li key={s} className="flex items-center gap-2">
            <span className={cx('size-2.5 rounded-[3px]', KEPT[s])} />
            {t(`backup_state_${s}`)}
          </li>
        ))}
      </ul>
      <CopyStateLine className="mt-5 border-t border-line pt-4" />
    </section>
  )
}
