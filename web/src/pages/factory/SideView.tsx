import { ArrowRight, ChevronLeft, ChevronRight, Monitor, X } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { Link, useViewTransitionState } from 'react-router'
import { fullName, useAreas, useBackupList, useScreen } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, cx, Facts, IconButton } from '../../ui/base'
import { alarming, DeviceArt, Mark, STATE_COLOR, shown, useReason } from '../../ui/device'
import { LiveDrawing } from '../../ui/LiveDrawing'
import { StageSurface } from '../../ui/stage'
import { backupOf } from '../device/history/way'
import { hasScreen } from '../device/ScreenTab'
import { flagName, isReporter } from '../device/values/readings'
import { useReadings } from '../device/values/Values'
import { SIDE } from './island'
import type { DeviceNode } from './PlanNodes'

type Data = DeviceNode['data']

interface Props {
  device: Data | undefined
  /** Which of how many devices on this plan. */
  place: string
  onStep: (by: 1 | -1) => void
  onClose: () => void
  onTakeOff?: () => void
}

/** The chosen device beside the plan, on a phone below it. Stays mounted until it has moved out. */
export function SideView({ device, place, ...rest }: Props) {
  const [last, setLast] = useState<{ device: Data; place: string }>()
  if (device && (device !== last?.device || place !== last.place)) setLast({ device, place })
  if (!last) return null
  return (
    <aside
      data-island
      data-side
      data-open={!!device}
      inert={!device}
      aria-label={last.device.device.name}
      onTransitionEnd={(e) => {
        if (e.target === e.currentTarget && !device) setLast(undefined)
      }}
      className="plan-side absolute z-20 flex flex-col overflow-hidden rounded-[20px] border border-line bg-panel shadow-pop max-md:inset-x-2 max-md:bottom-2 max-md:max-h-[58%] md:top-18 md:right-4 md:max-h-[calc(100%-13.25rem)]"
      style={{ '--side': `${SIDE}px` } as React.CSSProperties}
    >
      <Details {...rest} data={last.device} place={last.place} />
    </aside>
  )
}

function Details({ data, place, onStep, onClose, onTakeOff }: Omit<Props, 'device'> & { data: Data }) {
  const { t, text, ago, duration, locale } = useI18n()
  const amount = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 })
  const { device: d, status: s, entry } = data
  const area = useAreas().data?.find((a) => a.id === d.area_id)
  const backups = useBackupList().data
  const saved = backupOf(backups?.find((b) => b.device_id === d.id))
  const vnc = useScreen(d.id).data?.settings.method === 'vnc' && hasScreen(entry)
  // Only while the page of the device opens or closes; a lasting name slows the plan down.
  const leaving = useViewTransitionState(`/cihaz/${d.id}`)
  const c = shown(d, s)
  const bad = alarming(c)
  const why = useReason()(s)
  // Leaves room for the facts on a low screen
  const low = innerHeight < 820
  const answers = s?.latency_ms != null && c !== 'offline' && c !== 'none'
  const reporter = isReporter(entry, d.driver)
  const { flags, values, heard, error } = useReadings(d, s, reporter)
  // These were true once.
  const old = (!!error || c === 'offline') && 'opacity-55'
  const rows: [string, ReactNode][] = [
    ...(reporter
      ? [
          ...flags.map((f): [string, ReactNode] => [
            flagName(f, t),
            <span key={f.id} className={cx('font-medium', f.alarm && 'text-warn', old)}>
              {f.word ? t(f.word) : '–'}
            </span>,
          ]),
          ...values.map((m): [string, ReactNode] => [
            text(m.label),
            <span key={m.id} className={cx('font-medium tabular-nums', old)}>
              {`${amount.format(m.value)} ${m.unit}`}
            </span>,
          ]),
          [t('look_heard'), heard && ago(heard)] as [string, ReactNode],
        ]
      : [
          [
            t('response_time'),
            c !== 'none' && (
              <span key={s?.checked_at} className="fresh tabular-nums">
                {answers ? `${Math.max(1, s.latency_ms ?? 1)} ms` : '–'}
              </span>
            ),
          ] as [string, ReactNode],
        ]),
    [t('look_checked'), c !== 'none' && s && ago(s.checked_at)],
    [t('last_seen'), c === 'offline' && (s?.last_seen ? ago(s.last_seen) : t('never_seen'))],
    [
      t('last_backup'),
      backups &&
        (saved.at || !reporter) &&
        (saved.at ? (
          <>
            {ago(saved.at)}
            {saved.changed && <span className="block text-warn">{t(`changed_${saved.changed}`)}</span>}
          </>
        ) : (
          t(saved.failed ? 'backup_state_failed' : 'backup_state_none')
        )),
    ],
    [t('area'), area?.name],
    [t('address'), d.host && <code className="font-mono text-[13px]">{d.host}</code>],
  ]
  return (
    <>
      <StageSurface morph={false} className="shrink-0">
        <div className="relative z-2 flex items-center gap-0.5 px-2 pt-2">
          <IconButton label={t('look_previous')} onClick={() => onStep(-1)}>
            <ChevronLeft size={18} />
          </IconButton>
          <span className="min-w-12 text-center text-[13px] text-ink-3 tabular-nums">{place}</span>
          <IconButton label={t('look_next')} onClick={() => onStep(1)}>
            <ChevronRight size={18} />
          </IconButton>
          <IconButton label={t('close')} className="ml-auto" onClick={onClose}>
            <X size={17} />
          </IconButton>
        </div>
        <div key={d.id} className="look-in relative z-2 px-5 pt-1 pb-5 max-md:flex max-md:items-center max-md:gap-4">
          <div
            className={cx(
              'relative grid place-items-center max-md:min-h-0 max-md:w-28 max-md:shrink-0',
              !low && 'min-h-44',
            )}
          >
            {bad && <span aria-hidden="true" className={cx('stage-halo look-halo', STATE_COLOR[c])} />}
            <div
              className="look-device relative"
              style={leaving ? { viewTransitionName: `device-${d.id}` } : undefined}
            >
              {entry ? (
                <LiveDrawing model={entry.model} status={s ?? null} fit={{ w: 300, h: low ? 110 : 196, max: 2 }} />
              ) : (
                <DeviceArt model={undefined} />
              )}
            </div>
          </div>
          <div className="min-w-0 md:mt-4">
            <h2 className="text-xl leading-tight font-[620] tracking-[-0.02em] break-words">{d.name}</h2>
            <p className="text-[13px] text-ink-3">{entry ? fullName(entry) : d.model_id}</p>
            <p
              className={cx(
                'mt-2 flex flex-wrap items-center gap-x-2 font-medium',
                bad ? STATE_COLOR[c] : 'text-ink-2',
              )}
            >
              <Mark c={c} size={15} />
              {t(`c_${c}`)}
              {s && c !== 'none' && c !== 'told' && (
                <span className="font-normal text-ink-3">{duration(Date.now() - s.since)}</span>
              )}
            </p>
            {why && (
              <p className="mt-0.5 text-ink-2" title={s?.error_text ?? undefined}>
                {why}
              </p>
            )}
          </div>
        </div>
      </StageSurface>
      <div className="min-h-0 overflow-y-auto px-5 pt-1">
        <Facts rows={rows} className="border-t-0 text-[13px] [&>div]:py-2" />
      </div>
      <div className="shrink-0 px-5 pt-3 pb-4 max-md:border-t max-md:border-line max-md:pb-3">
        <div className="flex flex-wrap items-center gap-2">
          <Link
            to={`/cihaz/${d.id}`}
            viewTransition
            className="inline-flex h-9 items-center gap-1.5 rounded-[10px] bg-ink px-3.5 font-medium text-panel transition-colors hover:bg-ink/88"
          >
            {t('look_open')}
            <ArrowRight size={15} />
          </Link>
          {vnc && (
            <Link
              to={`/cihaz/${d.id}/ekran`}
              className="inline-flex h-9 items-center gap-1.5 rounded-[10px] border border-line px-3.5 font-medium transition-colors hover:border-line-strong"
            >
              <Monitor size={15} />
              {t('look_screen')}
            </Link>
          )}
          {onTakeOff && (
            <Button variant="quiet" className="ml-auto" onClick={onTakeOff}>
              {t('take_off')}
            </Button>
          )}
        </div>
        {onTakeOff && !low && <p className="mt-3 text-[13px] text-ink-3 max-md:hidden">{t('plan_keys')}</p>}
      </div>
    </>
  )
}
