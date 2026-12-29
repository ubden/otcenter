import { type PointerEvent, type ReactNode, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { DeviceStatus, Model } from '../api/types'
import {
  drawParts,
  type Lamps,
  lampSignals,
  lampsFrom,
  MARGIN,
  type PartKind,
  SHOWCASE,
  type Signal,
} from '../drawings'
import { type Key, useI18n } from '../i18n'
import { cx } from './base'

interface Part {
  kind: PartKind
  name: string
  lit: boolean
  signals: Signal[]
  /** Place on the drawing, as shares of its width and height. */
  x: number
  y: number
  w: number
  h: number
}

/** A lamp is a few pixels wide; this much around it still counts as pointing at it. */
const REACH = 13

/**
 * A drawing that can be asked: its lamps, sockets and display say what they are, and the
 * lamps say what they mean right now. `picture` is shown on its display.
 */
export function LiveDrawing({
  model,
  status,
  fit,
  picture,
  lampList,
  className,
}: {
  model: Model
  /** Without it the drawing shows a healthy device and explains its lamps in general. */
  status?: DeviceStatus | null
  fit: { w: number; h: number; max?: number }
  picture?: ReactNode
  /** Also lists the readable lamps below the drawing, for keyboards and small screens. */
  lampList?: boolean
  className?: string
}) {
  const { t } = useI18n()
  const w = model.size.width + 2 * MARGIN
  const h = model.size.height + 2 * MARGIN
  const k = Math.min(fit.w / w, fit.h / h, fit.max ?? Infinity)
  const lamps: Lamps = status === undefined ? SHOWCASE : lampsFrom(status ?? undefined)
  const state = Object.values(lamps).map(Number).join('')
  // `state` stands for the lamps
  const art = useMemo(() => drawParts(model, lamps), [model, state])
  const signals = useMemo(() => lampSignals(model), [model])
  const box = useRef<HTMLDivElement>(null)
  const [parts, setParts] = useState<Part[]>([])
  const [active, setActive] = useState<number>()
  const tip = useRef<HTMLSpanElement>(null)

  // A new drawing has new parts
  useLayoutEffect(() => {
    const svg = box.current?.querySelector('svg')
    if (!svg) return
    const all = svg.getBoundingClientRect()
    if (!all.width) return
    let lamp = 0
    setParts(
      [...svg.querySelectorAll<SVGGElement>('[data-part]')].map((g) => {
        const r = g.getBoundingClientRect()
        const kind = g.dataset.part as PartKind
        return {
          kind,
          name: g.dataset.name ?? '',
          lit: g.dataset.lit === '1',
          signals: kind === 'lamp' ? (signals[lamp++] ?? []) : [],
          x: (r.left - all.left) / all.width,
          y: (r.top - all.top) / all.height,
          w: r.width / all.width,
          h: r.height / all.height,
        }
      }),
    )
  }, [art, signals])

  // The words of a part at the edge are not cut off. Reckoned and not measured: with reduced
  // motion every change is a very short transition, so the box still stands at its last place here.
  useLayoutEffect(() => {
    const el = tip.current
    const p = active === undefined ? undefined : parts[active]
    if (!el || !box.current || !p) return
    const all = box.current.getBoundingClientRect()
    const edge = (el.closest('.overflow-hidden') ?? document.documentElement).getBoundingClientRect()
    const middle = all.left + (p.x + p.w / 2) * all.width
    const half = el.offsetWidth / 2 + 8
    el.style.marginLeft = `${Math.max(edge.left + half, Math.min(edge.right - half, middle)) - middle}px`
  }, [active, parts])

  const screen = parts.find((p) => p.kind === 'screen')
  const readable = parts.flatMap((p, i) => (p.signals.length ? [i] : []))

  const point = (e: PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect()
    const [px, py] = [e.clientX - r.left, e.clientY - r.top]
    let best: number | undefined
    let near = REACH
    for (const [i, p] of parts.entries()) {
      const [x, y, pw, ph] = [p.x * r.width, p.y * r.height, p.w * r.width, p.h * r.height]
      if (p.kind === 'lamp') {
        const d = Math.hypot(px - x - pw / 2, py - y - ph / 2)
        // A lamp that can be read wins over its silent neighbours.
        if (d - (p.signals.length ? 3 : 0) < near) {
          near = d - (p.signals.length ? 3 : 0)
          best = i
        }
      } else if (best === undefined && !(p.kind === 'screen' && picture)) {
        if (px >= x && px <= x + pw && py >= y && py <= y + ph) best = i
      }
    }
    setActive(best)
  }

  const about = (p: Part): [string, string] => {
    if (p.kind !== 'lamp') return [p.name || t(`part_${p.kind}`), p.name ? t(`part_${p.kind}`) : '']
    const s = p.signals.find((x) => lamps[x] && p.lit) ?? p.signals.at(-1)
    if (!s) return [p.name || t('part_lamp'), t('lamp_unread')]
    const title = p.name || t(`lamp_${s}`)
    if (status === undefined) return [title, p.name ? t(`lamp_${s}`) : '']
    if (!status || status.condition === 'offline' || status.condition === 'unknown') return [title, t('lamp_no_answer')]
    const silent =
      ((s === 'run' || s === 'stop') && status.mode === 'unknown') ||
      ((s === 'error' || s === 'warning') && status.condition === 'reachable')
    if (silent) return [title, t('lamp_not_told')]
    return [title, t(`lamp_${s}_${p.lit ? 'on' : 'off'}` as Key)]
  }

  const shown = active === undefined ? undefined : parts[active]
  const words = shown && about(shown)
  const below = shown && shown.y < 0.3
  return (
    <div className={cx('flex max-w-full flex-col items-center', className)}>
      <div
        ref={box}
        className="relative max-w-full"
        style={{ width: w * k, aspectRatio: `${w} / ${h}` }}
        onPointerMove={point}
        onPointerDown={point}
        onPointerLeave={() => setActive(undefined)}
      >
        <div
          role="img"
          aria-label={model.name}
          className="[&>svg]:block [&>svg]:h-auto [&>svg]:w-full"
          // Drawn by our own code, library texts are escaped there
          dangerouslySetInnerHTML={{ __html: art }}
        />
        {picture && screen && (
          <div
            className="absolute overflow-hidden bg-black"
            style={{
              left: `${screen.x * 100}%`,
              top: `${screen.y * 100}%`,
              width: `${screen.w * 100}%`,
              height: `${screen.h * 100}%`,
            }}
          >
            {picture}
          </div>
        )}
        {shown && words && (
          <>
            <span
              aria-hidden="true"
              className={cx(
                'part-ring pointer-events-none absolute',
                shown.kind === 'lamp' ? 'rounded-full' : 'rounded-md',
              )}
              style={{
                left: `${(shown.x + shown.w / 2) * 100}%`,
                top: `${(shown.y + shown.h / 2) * 100}%`,
                width: `max(${shown.w * 100}% + 8px, 16px)`,
                height: `max(${shown.h * 100}% + 8px, 16px)`,
              }}
            />
            <span
              ref={tip}
              role="tooltip"
              className="pointer-events-none absolute z-20 w-max max-w-60 rounded-xl bg-ink px-3 py-2 text-[13px] leading-snug text-panel shadow-pop"
              style={{
                left: `${(shown.x + shown.w / 2) * 100}%`,
                ...(below
                  ? { top: `calc(${(shown.y + shown.h) * 100}% + 12px)` }
                  : { bottom: `calc(${(1 - shown.y) * 100}% + 12px)` }),
                translate: '-50% 0',
              }}
            >
              <span className="block font-semibold">{words[0]}</span>
              {words[1] && <span className="block">{words[1]}</span>}
            </span>
          </>
        )}
      </div>
      {lampList && readable.length > 0 && (
        <ul className="mt-5 flex max-w-md flex-wrap justify-center gap-1.5">
          {readable.slice(0, 10).map((i) => {
            const p = parts[i]!
            const [title, meaning] = about(p)
            return (
              <li key={i}>
                <button
                  type="button"
                  aria-label={[title, meaning].filter(Boolean).join(': ')}
                  onPointerEnter={() => setActive(i)}
                  onPointerLeave={() => setActive(undefined)}
                  onFocus={() => setActive(i)}
                  onBlur={() => setActive(undefined)}
                  className={cx(
                    'flex h-7 items-center gap-1.5 rounded-full px-2.5 text-xs font-medium transition-colors',
                    active === i ? 'bg-ink/20 text-ink' : 'bg-ink/7 text-ink-2',
                  )}
                >
                  <span
                    className={cx('size-1.5 rounded-full', p.lit ? 'lamp-lit' : 'ring-1 ring-ink-3 ring-inset')}
                    data-signal={p.signals.find((x) => lamps[x])}
                  />
                  {title}
                </button>
              </li>
            )
          })}
        </ul>
      )}
    </div>
  )
}
