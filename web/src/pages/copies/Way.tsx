import type { ReactNode } from 'react'
import { type Place, placeImage } from '../../drawings/places'
import { cx } from '../../ui/base'
import { Mark, type Shown } from '../../ui/device'

/** A place in the size of its box, standing on the lower edge. Its name is written beside it. */
export function PlaceArt({
  place,
  on = true,
  busy = false,
  className,
}: {
  place: Place
  on?: boolean
  busy?: boolean
  className?: string
}) {
  const { src } = placeImage(place, { on, busy })
  return (
    <img
      src={src}
      alt=""
      draggable={false}
      className={cx('block shrink-0 object-contain object-bottom', className ?? 'h-24 w-28')}
    />
  )
}

/** `whole` has everything over there, `open` has something left, `cut` leads nowhere now. */
export type Wire = 'whole' | 'open' | 'cut' | 'none'

interface End {
  place: Place
  name: string
  on: boolean
}

/**
 * The way of the copies from one place to the other. It says nothing that is not also written
 * below it, so a screen reader passes by.
 */
export function Way({
  from,
  to,
  wire,
  share,
  busy = false,
  mark,
  says,
  large,
}: {
  from: End
  to: End
  wire: Wire
  /** How much of the running work is done, from 0 to 1. `null` is work whose size is not known yet. */
  share?: number | null
  busy?: boolean
  /** Stands in the middle of a wire that leads nowhere. */
  mark?: Shown
  says?: ReactNode
  /** Fills a stage of its own instead of the head of a card. */
  large?: boolean
}) {
  const art = large ? 'h-24 w-28 md:h-36 md:w-40' : 'h-20 w-22 sm:h-28 sm:w-34'
  const runs = share !== undefined
  return (
    <div aria-hidden="true" className="grid grid-cols-[auto_minmax(2rem,1fr)_auto] gap-x-2 sm:gap-x-4">
      <PlaceArt place={from.place} on={from.on} busy={busy} className={cx('look-device', art)} />
      <span className="relative self-center pt-6">
        <span className="absolute inset-x-0 bottom-4 text-center text-[13px] font-medium text-ink-2 tabular-nums">
          {says}
        </span>
        <span
          className={cx(
            'relative block h-1.5 overflow-hidden rounded-full',
            runs ? 'bg-ink/16' : wire === 'whole' ? 'bg-ink/60' : wire === 'none' ? 'dashed-line text-ink/18' : '',
            !runs && (wire === 'open' || wire === 'cut') && 'dashed-line text-ink/40',
          )}
        >
          {share === null && <span className="reaching absolute inset-y-0 left-0 w-1/3 rounded-full bg-ink" />}
          {typeof share === 'number' && (
            <span
              className="absolute inset-0 origin-left bg-ink transition-transform duration-700"
              style={{ transform: `scaleX(${share})` }}
            />
          )}
        </span>
        {mark && !runs && (
          <span className="absolute bottom-[3px] left-1/2 grid size-8 -translate-x-1/2 translate-y-1/2 place-items-center rounded-full bg-panel ring-1 ring-line-strong">
            <Mark c={mark} size={16} />
          </span>
        )}
      </span>
      <PlaceArt place={to.place} on={to.on} busy={busy} className={cx('look-device', art)} />
      <span className="mt-2.5 max-w-34 text-center text-[13px] leading-snug text-ink-2">{from.name}</span>
      <span />
      <span className="mt-2.5 max-w-34 justify-self-center text-center text-[13px] leading-snug font-medium break-words">
        {to.name}
      </span>
    </div>
  )
}
