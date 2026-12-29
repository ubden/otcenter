import { ArrowRight, ChevronLeft, ChevronRight, HardDriveDownload, Monitor, RefreshCw, X } from 'lucide-react'
import { type ReactNode, useEffect, useRef } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { fullName, useBackups, useCan, useChange, useJobs, useSamples, useScreen } from '../../api/queries'
import type { Sample } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, IconButton } from '../../ui/base'
import { DeviceArt, Mark, STATE_COLOR } from '../../ui/device'
import { backupOf, useReadsProgram } from '../device/HistoryTab'
import { hasScreen } from '../device/ScreenTab'
import type { Row } from './Stage'

const PILL =
  'inline-flex h-10 shrink-0 items-center gap-2 rounded-full px-4.5 font-medium whitespace-nowrap transition-[background-color,transform] active:scale-[0.98] disabled:opacity-50'

/** One device brought to the front, with what it says about itself right now. */
export function CloserLook({
  row,
  area,
  place,
  tall,
  onStep,
  onClose,
}: {
  row: Row
  area: string
  place: string
  /** Height of the stage before; the page below must not move. */
  tall: number
  onStep: (by: number) => void
  onClose: () => void
}) {
  const { t, text, ago, duration, error } = useI18n()
  const { d, s, c, entry } = row
  const operator = useCan('operator')
  const reads = useReadsProgram(d)
  const backup = useBackups().get(d.id)
  const saved = backupOf(backup)
  const job = useJobs().data?.find((j) => j.device_id === d.id && !j.finished_at)
  const samples = useSamples(d.id, 24).data ?? []
  const vnc = useScreen(d.id).data?.settings.method === 'vnc' && hasScreen(entry)
  const check = useChange(() => api('POST', `/devices/${d.id}/check`), 'status', 'samples')
  const save = useChange(() => api('POST', `/devices/${d.id}/backup`, {}), 'jobs')
  const box = useRef<HTMLDivElement>(null)

  useEffect(() => box.current?.focus({ preventScroll: true }), [])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (document.querySelector('dialog[open]')) return
      if (e.key === 'Escape') onClose()
      if (e.key === 'ArrowLeft') onStep(-1)
      if (e.key === 'ArrowRight') onStep(1)
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [onStep, onClose])

  const found = s?.diagnostics.find((x) => x.severity !== 'info')
  const why = found ? text(found.text) : s?.error_kind ? t(`err_device_${s.error_kind}`) : ''
  const bad = c === 'fault' || c === 'offline' || c === 'warning'
  const version = backup?.device_version ?? backup?.project_version
  const failed = check.error ?? save.error
  return (
    <div
      ref={box}
      tabIndex={-1}
      className="relative flex flex-col px-5 pt-5 pb-9 outline-none sm:px-8"
      style={{ minHeight: tall }}
    >
      <div className="flex items-center gap-1">
        <IconButton label={t('look_previous')} onClick={() => onStep(-1)}>
          <ChevronLeft size={19} />
        </IconButton>
        <span className="min-w-14 text-center text-[13px] text-ink-3 tabular-nums">{place}</span>
        <IconButton label={t('look_next')} onClick={() => onStep(1)}>
          <ChevronRight size={19} />
        </IconButton>
        <Button variant="quiet" className="ml-auto" onClick={onClose}>
          <X size={16} />
          {t('look_close')}
        </Button>
      </div>
      <div className="mt-2 grid flex-1 items-center gap-x-14 gap-y-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]">
        <div className="relative grid min-h-80 place-items-center lg:min-h-[23rem]">
          {bad && <span aria-hidden="true" className={cx('stage-halo look-halo', STATE_COLOR[c])} />}
          <span className="look-device relative" style={{ viewTransitionName: `device-${d.id}` }}>
            <DeviceArt
              model={entry?.model}
              status={s ?? null}
              fit={{ w: 460, h: 340, max: 3 }}
              className="max-w-full"
            />
          </span>
        </div>
        <div className="look-in min-w-0">
          <p className="text-ink-2">{[area, d.asset_tag].filter(Boolean).join(' · ')}</p>
          <h1 className="mt-1 text-[clamp(28px,3.4vw,44px)] leading-[1.08] font-[620] tracking-[-0.028em] [font-stretch:112%]">
            {d.name}
          </h1>
          <p className="mt-1 text-ink-2">{entry ? fullName(entry) : d.model_id}</p>
          <p className={cx('mt-4 flex items-center gap-2 text-base font-medium', bad ? STATE_COLOR[c] : 'text-ink')}>
            <Mark c={c} size={16} />
            {t(`c_${c}`)}
            {s && <span className="font-normal text-ink-3">{duration(Date.now() - s.since)}</span>}
          </p>
          {why && <p className="mt-1 max-w-lg text-ink-2">{why}</p>}
          <dl className="mt-7 grid grid-cols-2 gap-x-8 gap-y-6 border-t border-ink/12 pt-6 sm:grid-cols-3">
            <Readout label={t('response_time')} className="max-sm:col-span-2">
              <span key={s?.checked_at} className="fresh">
                {s?.latency_ms != null && c !== 'offline' ? Math.max(1, s.latency_ms) : '–'}
              </span>
              <span className="ml-1 text-sm font-normal text-ink-3">ms</span>
              <Trace samples={samples} />
            </Readout>
            <Readout label={t('device_program')} note={saved.at ? ago(saved.at) : t('backup_state_none')}>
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
          <div className="mt-8 flex flex-wrap gap-2">
            <Link to={`/cihaz/${d.id}`} viewTransition className={cx(PILL, 'bg-ink text-panel hover:bg-ink/88')}>
              {t('look_open')}
              <ArrowRight size={16} />
            </Link>
            {vnc && (
              <Link to={`/cihaz/${d.id}/ekran`} className={cx(PILL, 'bg-ink/10 hover:bg-ink/18')}>
                <Monitor size={16} />
                {t('look_screen')}
              </Link>
            )}
            {operator && c !== 'none' && (
              <button
                type="button"
                className={cx(PILL, 'bg-ink/10 hover:bg-ink/18')}
                disabled={check.isPending}
                onClick={() => check.mutate()}
              >
                <RefreshCw size={16} className={check.isPending ? 'animate-spin' : ''} />
                {t('check_now')}
              </button>
            )}
            {operator && reads && (
              <button
                type="button"
                className={cx(PILL, 'bg-ink/10 hover:bg-ink/18')}
                disabled={save.isPending || !!job}
                onClick={() => save.mutate()}
              >
                <HardDriveDownload size={16} />
                {t(job ? 'backup_running' : 'backup_now')}
              </button>
            )}
          </div>
          {failed && (
            <p role="alert" className="mt-3 text-[13px] text-fault">
              {error(failed)}
            </p>
          )}
        </div>
      </div>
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
  note?: string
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

/** The answers of the last 24 hours, without scales; the page of the device has the full chart. */
function Trace({ samples }: { samples: Sample[] }) {
  const { t } = useI18n()
  const list = samples.slice(-120)
  if (list.length < 3) return null
  const peak = Math.max(...list.map((s) => s.latency_ms ?? 0), 1)
  const at = (i: number) => (i / (list.length - 1)) * W
  let open = false
  const line = list
    .map((s, i) => {
      if (s.latency_ms == null) {
        open = false
        return ''
      }
      const step = `${open ? 'L' : 'M'}${at(i).toFixed(1)} ${(H - 2 - (s.latency_ms / peak) * (H - 6)).toFixed(1)}`
      open = true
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
