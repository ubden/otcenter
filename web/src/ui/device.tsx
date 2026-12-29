import type { Condition, Device, DeviceStatus, Model } from '../api/types'
import { deviceImage, type Lamps, lampsFrom, MARGIN, SHOWCASE } from '../drawings'
import { type Key, useI18n } from '../i18n'
import { cx } from './base'

/** `none` is a device that OTCenter was told not to contact. */
export type Shown = Condition | 'none'

export const shown = (d: Device, s: DeviceStatus | undefined): Shown =>
  !d.driver || !d.host ? 'none' : (s?.condition ?? 'unknown')

/** Worst first, for sorting and for summing up an area. */
export const URGENCY: Shown[] = ['fault', 'offline', 'warning', 'unknown', 'reachable', 'ok', 'none']
export const worst = (list: Shown[]): Shown => URGENCY.find((c) => list.includes(c)) ?? 'none'

/** Whether a device needs somebody. Every page counts by this. */
export const alarming = (c: Shown) => c === 'fault' || c === 'offline' || c === 'warning'

export const STATE_COLOR: Record<Shown, string> = {
  ok: 'text-ok',
  reachable: 'text-ink-3',
  warning: 'text-warn',
  fault: 'text-fault',
  offline: 'text-offline',
  unknown: 'text-ink-3',
  none: 'text-ink-3',
}

/** Why a device is in its state: what it reports itself, or why it does not answer. */
export function useReason() {
  const { t, text } = useI18n()
  return (s: DeviceStatus | undefined) => {
    const found = s?.diagnostics.find((x) => x.severity !== 'info')
    return found ? text(found.text) : s?.error_kind ? t(`err_device_${s.error_kind}`) : ''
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
      <span
        className={
          ['ok', 'reachable', 'none', 'unknown'].includes(c) ? 'text-ink-2' : cx(STATE_COLOR[c], 'font-medium')
        }
      >
        {t(`c_${c}` as Key)}
      </span>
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
