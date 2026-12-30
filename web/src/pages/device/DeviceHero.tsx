import { ArrowRight, HardDriveDownload, Monitor, RefreshCw } from 'lucide-react'
import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import {
  type Entry,
  familyName,
  fullName,
  useAreas,
  useBackupList,
  useCan,
  useChange,
  useSamples,
  useScreen,
} from '../../api/queries'
import type { Device, DeviceStatus, Sample } from '../../api/types'
import { useI18n } from '../../i18n'
import { cx, DriverSays, working } from '../../ui/base'
import { alarming, DeviceArt, Mark, type Shown, STATE_COLOR, shown, useReason } from '../../ui/device'
import { LiveDrawing } from '../../ui/LiveDrawing'
import { DISPLAY, STAGE_ACTION, STAGE_PRIMARY } from '../../ui/stage'
import { useBackupNow } from './history/useBackupNow'
import { backupOf } from './history/way'
import { hasScreen } from './ScreenTab'
import { isReporter } from './values/readings'
import { useReadings, Values } from './values/Values'

interface HeroProps {
  device: Device
  status: DeviceStatus | undefined
  entry: Entry | undefined
  /** Offers the way to the page of the device, for places outside of it. */
  open?: boolean
  /** One line, for tabs that need the room themselves. */
  compact?: boolean
}

/** A device on the stage: its drawing, what it says about itself now and what can be done. */
export function DeviceHero({ device: d, status: s, entry, open, compact }: HeroProps) {
  const { t, ago, duration } = useI18n()
  const area = useAreas().data?.find((a) => a.id === d.area_id)
  const c = shown(d, s)
  const bad = alarming(c)
  const reporter = isReporter(entry, d.driver)
  const why = useReason()(s)
  const where = (
    <>
      <Link to={`/fabrika?bolum=${d.area_id}`} className="hover:text-ink hover:underline">
        {area?.name}
      </Link>
      {d.asset_tag && ` · ${d.asset_tag}`}
    </>
  )
  const state = (
    <>
      <Mark c={c} size={16} />
      {t(`c_${c}`)}
      {/* For the last known trouble this would be the time since nobody hears the device. */}
      {s && c !== 'told' && <span className="font-normal text-ink-3">{duration(Date.now() - s.since)}</span>}
    </>
  )
  const name = { viewTransitionName: `device-${d.id}` }

  if (compact) {
    return (
      <div className="flex flex-wrap items-center gap-x-6 gap-y-4">
        <span className="look-device grid h-20 w-28 shrink-0 place-items-center" style={name}>
          <DeviceArt model={entry?.model} status={s ?? null} fit={{ w: 112, h: 80 }} />
        </span>
        <div className="min-w-0 flex-1 basis-60">
          <p className="truncate text-[13px] text-ink-2">{where}</p>
          <h1 className="text-2xl leading-tight font-[620] tracking-[-0.02em] [font-stretch:112%]">{d.name}</h1>
          <p
            className={cx(
              'mt-0.5 flex flex-wrap items-center gap-x-2 font-medium',
              bad ? STATE_COLOR[c] : 'text-ink-2',
            )}
          >
            {state}
            {why && <span className="font-normal text-ink-2">{why}</span>}
          </p>
        </div>
        <HeroActions device={d} entry={entry} c={c} />
      </div>
    )
  }
  return (
    <div className="grid flex-1 grid-cols-1 items-center gap-x-14 gap-y-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]">
      <div className="relative grid min-h-72 grid-cols-1 items-center lg:min-h-[23rem]">
        {bad && <span aria-hidden="true" className={cx('stage-halo look-halo', STATE_COLOR[c])} />}
        <div className="look-device relative w-full" style={name}>
          {entry ? (
            <LiveDrawing
              model={entry.model}
              status={s ?? null}
              fit={{ w: 460, h: 320, max: reporter ? 5 : 3 }}
              lampList
            />
          ) : (
            <DeviceArt model={undefined} className="mx-auto" />
          )}
        </div>
      </div>
      <div className="look-in min-w-0">
        <p className="text-ink-2">{where}</p>
        <h1 className={cx('mt-1 break-words', DISPLAY)}>{d.name}</h1>
        <p className="mt-1 text-ink-2">
          {entry ? [fullName(entry), familyName(entry)].filter(Boolean).join(' · ') : d.model_id}
        </p>
        <p className={cx('mt-4 flex items-center gap-2 text-base font-medium', bad ? STATE_COLOR[c] : 'text-ink')}>
          {state}
        </p>
        {why && (
          <p className="mt-1 max-w-lg text-ink-2">
            {why}
            {c === 'offline' && ` ${t('last_seen')}: ${s?.last_seen ? ago(s.last_seen) : t('never_seen')}.`}
            <DriverSays kind={s?.error_kind} words={s?.error_text} />
          </p>
        )}
        {reporter ? <Reported device={d} status={s} /> : <Readouts device={d} status={s} />}
        <HeroActions device={d} entry={entry} c={c} open={open} className="mt-8" />
      </div>
    </div>
  )
}

const MANY = 6

/** A sensor has no program and no response time of its own; its values are what counts. */
function Reported({ device: d, status: s }: { device: Device; status: DeviceStatus | undefined }) {
  const { t, ago } = useI18n()
  const { flags, values, heard, error } = useReadings(d, s)
  return (
    <div className="mt-7 border-t border-ink/12 pt-6">
      {flags.length + values.length > 0 && (
        <Values
          flags={flags.slice(0, MANY)}
          values={values.slice(0, Math.max(0, MANY - flags.length))}
          stale={!!error || shown(d, s) === 'offline'}
        />
      )}
      <p className="mt-6 text-[13px] text-ink-3">
        {heard ? t('values_heard', { t: ago(heard) }) : t('values_heard_unknown')}
      </p>
    </div>
  )
}

function Readouts({ device: d, status: s }: { device: Device; status: DeviceStatus | undefined }) {
  const { t, ago } = useI18n()
  const backups = useBackupList().data
  const backup = backups?.find((b) => b.device_id === d.id)
  const samples = useSamples(d.id, 24).data ?? []
  // A project file says nothing about what runs in the device.
  const project = backup?.device_version == null && backup?.project_version != null
  const version = project ? backup.project_version : backup?.device_version
  const savedAt = project ? backup.project_version_at : backup?.verified_at
  const { changed } = backupOf(backup)
  return (
    <dl className="mt-7 grid grid-cols-2 gap-x-8 gap-y-6 border-t border-ink/12 pt-6 sm:grid-cols-3">
      <Readout label={t('response_time')} className="max-sm:col-span-2">
        <span key={s?.checked_at} className="fresh">
          {s?.latency_ms != null && s.condition !== 'offline' ? Math.max(1, s.latency_ms) : '–'}
        </span>
        <span className="ml-1 text-sm font-normal text-ink-3">ms</span>
        <Trace samples={samples} />
      </Readout>
      <Readout
        label={t(project ? 'project_program' : 'device_program')}
        note={
          !savedAt ? (
            backups && t('backup_state_none')
          ) : changed ? (
            <span className="text-warn">{t(`changed_${changed}`)}</span>
          ) : (
            ago(savedAt)
          )
        }
      >
        {version ? `v${version}` : '–'}
      </Readout>
      {s && s.mode !== 'unknown' ? (
        <Readout label={t('look_mode')} note={s.identity?.firmware ? `FW ${s.identity.firmware}` : ''}>
          {t(`m_${s.mode}`)}
        </Readout>
      ) : (
        <Readout label={t('look_checked')}>
          <span className="text-base tracking-normal">{s ? ago(s.checked_at) : '–'}</span>
        </Readout>
      )}
    </dl>
  )
}

function HeroActions({
  device: d,
  entry,
  c,
  open,
  className,
}: {
  device: Device
  entry: Entry | undefined
  c: Shown
  open?: boolean
  className?: string
}) {
  const { t, error } = useI18n()
  const operator = useCan('operator')
  const backup = useBackupNow(d)
  const vnc = useScreen(d.id).data?.settings.method === 'vnc' && hasScreen(entry)
  const check = useChange(() => api('POST', `/devices/${d.id}/check`), 'status', 'samples')
  const failed = check.error ?? backup.error
  return (
    <div className={className}>
      <div className="flex flex-wrap gap-2">
        {open && (
          <Link to={`/cihaz/${d.id}`} viewTransition className={STAGE_PRIMARY}>
            {t('look_open')}
            <ArrowRight size={16} />
          </Link>
        )}
        {vnc && (
          <Link to={`/cihaz/${d.id}/ekran`} className={open ? STAGE_ACTION : STAGE_PRIMARY}>
            <Monitor size={16} />
            {t('look_screen')}
          </Link>
        )}
        {operator && c !== 'none' && (
          <button type="button" className={STAGE_ACTION} {...working(check.isPending, () => check.mutate())}>
            <RefreshCw size={16} className={check.isPending ? 'animate-spin' : ''} />
            {t('check_now')}
          </button>
        )}
        {backup.can && (
          <button type="button" className={STAGE_ACTION} {...working(backup.busy, backup.start)}>
            <HardDriveDownload size={16} />
            {t(backup.job ? 'backup_running' : 'backup_now')}
          </button>
        )}
      </div>
      {failed && (
        <p role="alert" className="mt-3 text-[13px] text-fault">
          {error(failed)}
        </p>
      )}
      {backup.question}
    </div>
  )
}

function Readout({
  label,
  note,
  children,
  className,
}: {
  label: string
  note?: ReactNode
  children: ReactNode
  className?: string
}) {
  return (
    <div className={cx('min-w-0', className)}>
      <dt className="text-[13px] text-ink-3">{label}</dt>
      <dd className="mt-1 text-2xl leading-tight font-semibold tracking-[-0.01em] tabular-nums [font-stretch:108%]">
        {children}
      </dd>
      {note && <dd className="mt-0.5 truncate text-[13px] text-ink-3">{note}</dd>}
    </div>
  )
}

const W = 160
const H = 30

/** The answers of the last 24 hours, without scales; the status tab has the full chart. */
function Trace({ samples }: { samples: Sample[] }) {
  const { t } = useI18n()
  const list = samples.slice(-120)
  if (list.length < 3) return null
  const peak = Math.max(...list.map((s) => s.latency_ms ?? 0), 1)
  const at = (i: number) => (i / (list.length - 1)) * W
  let drawing = false
  const line = list
    .map((s, i) => {
      if (s.latency_ms == null) {
        drawing = false
        return ''
      }
      const step = `${drawing ? 'L' : 'M'}${at(i).toFixed(1)} ${(H - 2 - (s.latency_ms / peak) * (H - 6)).toFixed(1)}`
      drawing = true
      return step
    })
    .join('')
  return (
    <svg
      viewBox={`0 0 ${W} ${H}`}
      className="mt-2 block h-7.5 w-full max-w-40"
      preserveAspectRatio="none"
      role="img"
      aria-label={t('look_trace', { n: list.length })}
    >
      {list.map(
        (s, i) =>
          s.condition === 'offline' && (
            <rect key={s.at} x={at(i) - 0.7} y="0" width="1.4" height={H} className="fill-offline" opacity="0.8" />
          ),
      )}
      <path
        d={line}
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinejoin="round"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  )
}
