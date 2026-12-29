import { type PointerEvent, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { DeviceStatus, IoPoint, Model } from '../../../api/types'
import { drawFront, lampsFrom, MARGIN } from '../../../drawings'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { useWidth } from '../../../ui/scroll'
import { StageSurface } from '../../../ui/stage'
import { type Front, litOn } from './front'

interface Spot {
  side: keyof Front
  index: number
  /** Centre and size as shares of the drawing. */
  x: number
  y: number
  d: number
}

const HIGH = 440
/** A lamp is a few pixels wide; this much around it still counts as pointing at it. */
const REACH = 14
const NONE = { in: new Set<number>(), out: new Set<number>() }

/** The controller with the lamps of its inputs and outputs lit as on the real front. */
export function LiveFront({
  model,
  status,
  points,
  front,
  stale,
  paused,
  at,
  onAt,
}: {
  model: Model
  status?: DeviceStatus
  points: IoPoint[]
  front: Front
  /** The device no longer answers: nothing here is true any more. */
  stale: boolean
  /** Shows the last reading and asks for no new one. */
  paused: boolean
  /** Address that is being looked at, here or in the list. */
  at?: string
  onAt: (address: string | undefined) => void
}) {
  const { t } = useI18n()
  const room = useRef<HTMLDivElement>(null)
  const drawing = useRef<HTMLDivElement>(null)
  const width = useWidth(room)
  const lamps = lampsFrom(status)
  // In STOP the values may be old and nothing drives the outputs.
  const quiet = stale || lamps.stop
  const lit = quiet ? NONE : litOn(front, points)
  const silent = points.filter((p) => p.value == null).length
  const state = [...Object.values(lamps).map(Number), 'in', ...lit.in, 'out', ...lit.out].join()
  // `state` stands for the lamps
  const art = useMemo(() => drawFront(model, lamps, lit), [model, state])
  const [spots, setSpots] = useState<Spot[]>([])

  // Asks the drawing itself, because every template places its lamps on its own.
  useLayoutEffect(() => {
    const svg = drawing.current?.querySelector('svg')
    const all = svg?.getBoundingClientRect()
    if (!svg || !all?.width) return
    setSpots(
      [...svg.querySelectorAll<SVGGElement>('[data-io]')].map((g) => {
        const [side, index] = g.dataset.io!.split('-') as [keyof Front, string]
        const r = g.getBoundingClientRect()
        return {
          side,
          index: Number(index),
          x: (r.left + r.width / 2 - all.left) / all.width,
          y: (r.top + r.height / 2 - all.top) / all.height,
          d: Math.max(r.width, r.height) / all.width,
        }
      }),
    )
  }, [art])

  const w = model.size.width + 2 * MARGIN
  const h = model.size.height + 2 * MARGIN
  const k = Math.max(0, Math.min(width / w, HIGH / h))
  const addressOf = (s: Spot) => front[s.side][s.index]

  const point = (e: PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect()
    let best: Spot | undefined
    let near = REACH
    for (const s of spots) {
      const d = Math.hypot(e.clientX - r.left - s.x * r.width, e.clientY - r.top - s.y * r.height)
      if (d < near) [best, near] = [s, d]
    }
    onAt(best && addressOf(best))
  }

  const shown = at === undefined ? undefined : spots.find((s) => addressOf(s) === at)
  const p = shown && points.find((x) => x.address === at)
  // Away from the other row of lamps, as long as there is room.
  const [sx, sy] = shown ? [shown.x * w * k, shown.y * h * k] : [0, 0]
  const above = shown?.side === 'in' ? sy > 70 : h * k - sy < 70
  return (
    <StageSurface morph={false} className="rounded-2xl px-3 py-6 sm:px-6">
      <div ref={room} className="relative z-2">
        <div
          className="relative mx-auto"
          style={{ width: w * (k || 1), height: h * (k || 1) }}
          onPointerMove={point}
          onPointerDown={point}
          // A finger that is lifted leaves as well, but its lamp stays open to be read.
          onPointerLeave={(e) => e.pointerType !== 'touch' && onAt(undefined)}
        >
          <div
            ref={drawing}
            role="img"
            aria-label={t('pins_front', { model: model.name })}
            className={cx(
              'h-full transition-opacity duration-500 [&>svg]:block [&>svg]:h-full [&>svg]:w-full',
              quiet && 'opacity-60',
            )}
            // Drawn by our own code, library texts are escaped there
            dangerouslySetInnerHTML={{ __html: art }}
          />
          {/* The list below says the same in words. */}
          {shown && p && k > 0 && (
            <span aria-hidden="true">
              {/* The dark line shows the ring on pale housings as well. */}
              <span
                className="part-ring pointer-events-none absolute rounded-full outline-[1.5px] outline-offset-[1.5px] outline-black/65"
                style={{
                  left: sx,
                  top: sy,
                  width: Math.max(shown.d * w * k + 5, 14),
                  height: Math.max(shown.d * w * k + 5, 14),
                }}
              />
              <span
                className="pointer-events-none absolute z-20 flex w-max max-w-56 flex-col rounded-xl bg-ink px-3 py-2 text-[13px] leading-snug text-panel shadow-pop"
                style={{
                  left: Math.min(Math.max(sx, 70), Math.max(w * k - 70, 70)),
                  top: above ? sy - 18 : sy + 18,
                  translate: above ? '-50% -100%' : '-50% 0',
                }}
              >
                <span className="font-mono font-semibold">{p.address}</span>
                {p.label && <span className="truncate">{p.label}</span>}
                {!quiet && (
                  <span>
                    {t(paused ? 'pins_then' : 'pins_now', {
                      value: t(p.value == null ? 'pin_no_value' : p.value ? 'pin_on' : 'pin_off'),
                    })}
                  </span>
                )}
              </span>
            </span>
          )}
        </div>
        {(quiet || silent > 0) && (
          <p className="mt-4 text-center text-[13px] text-ink-2">
            {quiet ? t('pins_front_dark') : t('pins_front_silent', { n: silent })}
          </p>
        )}
      </div>
    </StageSurface>
  )
}
