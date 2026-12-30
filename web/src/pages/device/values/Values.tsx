import { useLiveIo } from '../../../api/pins'
import type { Device, DeviceStatus } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { type Flag, flagName, flagsOf, type Measured, measured } from './readings'

/** What a reporting device told last. */
export function useReadings(device: Device, status: DeviceStatus | undefined, on = true) {
  const { data, error } = useLiveIo(device.id, device.updated_at, on && !!device.host)
  const flags = flagsOf(data?.live?.report.points ?? [])
  return { flags, ...measured(status), error: data?.error ?? error }
}

const NUMBER = 'leading-none font-semibold tracking-[-0.02em] tabular-nums [font-stretch:108%]'

/** Signals in words and measurements in large figures. */
export function Values({
  flags,
  values,
  stale,
  large,
}: {
  flags: Flag[]
  values: Measured['values']
  /** The device or the way to it is silent: these were true once. */
  stale: boolean
  large?: boolean
}) {
  const { t, text, locale } = useI18n()
  const amount = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 })
  const size = large ? 'text-[clamp(30px,3.6vw,46px)]' : 'text-2xl'
  return (
    <dl
      className={cx(
        'grid grid-cols-[repeat(auto-fit,minmax(9.5rem,1fr))] gap-x-8 transition-opacity duration-500',
        large ? 'gap-y-9' : 'gap-y-6',
        stale && 'opacity-55',
      )}
    >
      {flags.map((f) => (
        <div key={f.id} className="min-w-0">
          <dt className="truncate text-[13px] text-ink-3">{flagName(f, t)}</dt>
          <dd className={cx('mt-2 flex items-center gap-3', f.alarm && 'text-warn')}>
            <span
              aria-hidden="true"
              data-signal={f.alarm ? 'warning' : undefined}
              className={cx(
                'shrink-0 rounded-full',
                large ? 'size-3.5' : 'size-2.5',
                f.on && !stale ? 'lamp-lit' : 'ring-1 ring-ink-3 ring-inset',
              )}
            />
            <span className={cx(NUMBER, size)}>{f.word ? t(f.word) : '–'}</span>
          </dd>
        </div>
      ))}
      {values.map((m) => (
        <div key={m.id} className="min-w-0">
          <dt className="truncate text-[13px] text-ink-3">{text(m.label)}</dt>
          <dd className="mt-2 flex items-baseline gap-1.5">
            <span className={cx(NUMBER, size)}>{amount.format(m.value)}</span>
            <span className={cx('text-ink-3', large ? 'text-lg' : 'text-sm')}>{m.unit}</span>
          </dd>
        </div>
      ))}
    </dl>
  )
}
