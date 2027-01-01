import type { ReactNode } from 'react'
import type { Model } from '../../api/types'
import { isProgram, MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { LiveDrawing } from '../../ui/LiveDrawing'

/** A speaking drawing between the dimension lines of a data sheet. */
export function MeasuredDrawing({
  model,
  fit,
  moving,
}: {
  model: Model
  fit: { w: number; h: number; max: number }
  /** It is arriving from a shelf. */
  moving?: boolean
}) {
  const { locale } = useI18n()
  const { width, height, confirmed } = model.size
  const w = width + 2 * MARGIN
  const h = height + 2 * MARGIN
  const k = Math.min(fit.w / w, fit.h / h, fit.max)
  const mm = (v: number) => `${confirmed ? '' : '≈ '}${v.toLocaleString(locale)} mm`
  const inset = (share: number) => `${(MARGIN / share) * 100}%`
  return (
    <div className="relative mx-auto w-full px-12 pt-9">
      <div className="relative">
        {!isProgram(model) && (
          <div
            aria-hidden="true"
            className="pointer-events-none absolute top-0 left-1/2 -translate-x-1/2 text-ink-3"
            style={{ width: `min(100%, ${w * k}px)`, aspectRatio: `${w} / ${h}` }}
          >
            <Line className="-top-7 h-3" style={{ left: inset(w), right: inset(w) }}>
              {mm(width)}
            </Line>
            <Line upright className="-left-7 w-3" style={{ top: inset(h), bottom: inset(h) }}>
              {mm(height)}
            </Line>
          </div>
        )}
        <div className="look-device" style={moving ? { viewTransitionName: 'library-model' } : undefined}>
          <LiveDrawing model={model} fit={fit} lampList />
        </div>
      </div>
    </div>
  )
}

function Line({
  upright,
  className,
  style,
  children,
}: {
  upright?: boolean
  className: string
  style: React.CSSProperties
  children: ReactNode
}) {
  const stroke = cx('flex-1 bg-current/50', upright ? 'w-px' : 'h-px')
  return (
    <span
      className={cx(
        'absolute flex items-center justify-center gap-1.5 border-current/60',
        upright ? 'flex-col border-y' : 'border-x',
        className,
      )}
      style={style}
    >
      <span className={stroke} />
      <span
        className={cx(
          'text-xs whitespace-nowrap text-ink-2 tabular-nums',
          upright && 'rotate-180 [writing-mode:vertical-rl]',
        )}
      >
        {children}
      </span>
      <span className={stroke} />
    </span>
  )
}
