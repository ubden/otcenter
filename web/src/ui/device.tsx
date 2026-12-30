import type { DeviceStatus, Model } from '../api/types'
import { deviceImage, type Lamps, lampsFrom, MARGIN, SHOWCASE } from '../drawings'
import { useI18n } from '../i18n'
import { alarming, RESTS, type Shown } from './attention'
import { cx } from './base'

export { alarming, type Shown, shown, URGENCY, worst } from './attention'

export const STATE_COLOR: Record<Shown, string> = {
  ok: 'text-ok',
  reachable: 'text-ink-3',
  warning: 'text-warn',
  fault: 'text-fault',
  offline: 'text-offline',
  told: 'text-warn',
  unknown: 'text-ink-3',
  none: 'text-ink-3',
}

/** Why a device is in its state: what it reports itself, or why it does not answer. */
export function useReason() {
  const { t, text, ago } = useI18n()
  return (s: DeviceStatus | undefined) => {
    const seen = (severity: string) => s?.diagnostics.find((x) => x.severity === severity)
    // Without a finding, the trouble that nobody could look for this time is the reason.
    const known = s?.condition === 'fault' || s?.condition === 'warning' ? [...s.told.faults, ...s.told.warnings] : []
    const found = seen('fault') ?? seen('warning') ?? known[0]
    if (found) return text(found.text)
    const failed = s?.error_kind ? t(`err_device_${s.error_kind}`) : ''
    if (s?.condition !== 'unknown') return failed
    // Nobody hears the device now. What it had last must not be out of sight.
    const last = s.told.faults[0] ?? s.told.warnings[0]
    const had = last ? `${text(last.text)} (${ago(last.since)})` : RESTS.includes(s.told.mode) && t(`m_${s.told.mode}`)
    return [had, failed].filter(Boolean).join(' · ')
  }
}

/** Every state has its own shape, so colour is never the only signal. */
export function Mark({ c, size = 14, className }: { c: Shown; size?: number; className?: string }) {
  return (
    <svg
      viewBox="0 0 16 16"
      width={size}
      height={size}
      className={cx('shrink-0', STATE_COLOR[c], className)}
      aria-hidden="true"
    >
      {c === 'ok' && <circle cx="8" cy="8" r="4" fill="currentColor" />}
      {c === 'reachable' && <circle cx="8" cy="8" r="3.6" fill="none" stroke="currentColor" strokeWidth="2" />}
      {c === 'warning' && (
        <>
          <path d="M8 1.2 15.4 14.6H.6Z" fill="currentColor" />
          <path d="M8 6v4.2M8 11.8v1.4" stroke="var(--panel)" strokeWidth="1.7" />
        </>
      )}
      {c === 'fault' && (
        <>
          <rect x="1.2" y="1.2" width="13.6" height="13.6" rx="2" fill="currentColor" />
          <path d="M8 4v5M8 10.6v1.7" stroke="var(--panel)" strokeWidth="1.9" />
        </>
      )}
      {c === 'offline' && (
        <>
          <circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" strokeWidth="2" />
          <path d="M3.8 12.2 12.2 3.8" stroke="currentColor" strokeWidth="2" />
        </>
      )}
      {c === 'told' && (
        <>
          <path
            d="M8 2.4 14.4 14H1.6Z"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            strokeDasharray="2.9 1.7"
            strokeLinejoin="round"
          />
          <path d="M8 6.4v3.2M8 11v1.3" stroke="currentColor" strokeWidth="1.6" />
        </>
      )}
      {c === 'unknown' && (
        <circle cx="8" cy="8" r="4.6" fill="none" stroke="currentColor" strokeWidth="1.8" strokeDasharray="2.6 2.2" />
      )}
      {c === 'none' && <path d="M4 8h8" stroke="currentColor" strokeWidth="2" />}
    </svg>
  )
}

export function StateLabel({ c, className }: { c: Shown; className?: string }) {
  const { t } = useI18n()
  return (
    <span className={cx('inline-flex items-center gap-1.5', className)}>
      <Mark c={c} />
      <span className={alarming(c) ? cx(STATE_COLOR[c], 'font-medium') : 'text-ink-2'}>{t(`c_${c}`)}</span>
    </span>
  )
}

interface ArtProps {
  model: Model | undefined
  /** Shows live lamps. Without it the drawing looks like a healthy device. */
  status?: DeviceStatus | null
  /** Pixels per millimetre. */
  scale?: number
  /** Or: the box the drawing has to fit into. */
  fit?: { w: number; h: number; max?: number }
  className?: string
}

/** The drawing of a model at the true proportion to every other drawing. */
export function DeviceArt({ model, status, scale = 1, fit, className }: ArtProps) {
  if (!model)
    return (
      <div
        className={cx(
          'grid size-16 place-items-center rounded border border-dashed border-line-strong text-ink-3',
          className,
        )}
      >
        ?
      </div>
    )
  const w = model.size.width + 2 * MARGIN
  const h = model.size.height + 2 * MARGIN
  const k = fit ? Math.min(fit.w / w, fit.h / h, fit.max ?? Infinity) : scale
  const lamps: Lamps = status === undefined ? SHOWCASE : lampsFrom(status ?? undefined)
  return (
    <img
      src={deviceImage(model, lamps)}
      width={w * k}
      height={h * k}
      alt={model.name}
      draggable={false}
      className={cx('block max-w-none shrink-0', className)}
    />
  )
}
