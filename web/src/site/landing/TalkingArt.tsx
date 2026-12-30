import { type PointerEvent, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from 'react'
import type { PartKind, Signal } from '../../drawings'
import { cx } from '../ui'
import { useWords } from '../words'

interface Part {
  kind: PartKind
  name: string
  lit: boolean
  /** What OTCenter reads for this lamp; nothing when it cannot read it. */
  signals: Signal[]
  x: number
  y: number
  w: number
  h: number
}

/** A lamp is a few pixels wide; this much around it still counts as pointing at it. */
const REACH = 13
/** How long an explanation stays after a finger is gone. */
const STAYS = 3200

/**
 * A drawing that says what its lamps and sockets are. `art` comes from `drawParts`. A smaller
 * `LiveDrawing`, without the dictionary of the program.
 */
export function TalkingArt({
  art,
  signals,
  silent,
  name,
  picture,
  shade,
}: {
  art: string
  signals: Signal[][]
  /** The device does not answer, so nobody knows what its lamps do. */
  silent?: boolean
  name: string
  /** Is shown on the display of the drawing. */
  picture?: ReactNode
  /** Shadow and light of the drawing. On the whole they would hide the words behind the cables. */
  shade?: string
}) {
  const w = useWords().lamp
  const box = useRef<HTMLDivElement>(null)
  const tip = useRef<HTMLSpanElement>(null)
  const [parts, setParts] = useState<Part[]>([])
  const [active, setActive] = useState<number>()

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

  // The words of a part at the edge of the page are not cut off.
  useLayoutEffect(() => {
    const el = tip.current
    const p = active === undefined ? undefined : parts[active]
    if (!el || !box.current || !p) return
    const all = box.current.getBoundingClientRect()
    const middle = all.left + (p.x + p.w / 2) * all.width
    const half = el.offsetWidth / 2 + 10
    const room = document.documentElement.clientWidth
    el.style.marginLeft = `${Math.max(half, Math.min(room - half, middle)) - middle}px`
  }, [active, parts])

  const touched = useRef(false)
  useEffect(() => {
    if (active === undefined || !touched.current) return
    const close = () => setActive(undefined)
    const elsewhere = (e: Event) => e.target instanceof Node && !box.current?.contains(e.target) && close()
    const end = setTimeout(close, STAYS)
    document.addEventListener('pointerdown', elsewhere)
    return () => {
      clearTimeout(end)
      document.removeEventListener('pointerdown', elsewhere)
    }
  }, [active])

  const point = (e: PointerEvent<HTMLDivElement>) => {
    touched.current = e.pointerType === 'touch'
    const r = e.currentTarget.getBoundingClientRect()
    const [px, py] = [e.clientX - r.left, e.clientY - r.top]
    let best: number | undefined
    let near = touched.current ? REACH * 1.6 : REACH
    for (const [i, p] of parts.entries()) {
      const [x, y, pw, ph] = [p.x * r.width, p.y * r.height, p.w * r.width, p.h * r.height]
      if (p.kind === 'lamp') {
        // A lamp that can be read wins over its silent neighbours.
        const d = Math.hypot(px - x - pw / 2, py - y - ph / 2) - (p.signals.length ? 3 : 0)
        if (d < near) {
          near = d
          best = i
        }
      } else if (best === undefined && !(p.kind === 'screen' && picture)) {
        if (px >= x && px <= x + pw && py >= y && py <= y + ph) best = i
      }
    }
    setActive(best)
  }

  const about = (p: Part): [string, string] => {
    if (p.kind !== 'lamp') return [p.name || w.parts[p.kind], p.name ? w.parts[p.kind] : '']
    const s = p.lit ? p.signals.find((x) => x !== 'error' && x !== 'stop') : p.signals.at(-1)
    if (!s) return [p.name || w.parts.lamp, w.unread]
    return [p.name || w.names[s], silent ? w.silent : p.lit ? w.on[s] : w.off[s]]
  }

  const shown = active === undefined ? undefined : parts[active]
  const words = shown && about(shown)
  const screen = picture ? parts.find((p) => p.kind === 'screen') : undefined
  const below = shown && shown.y < 0.34
  return (
    <div
      ref={box}
      className="relative size-full"
      onPointerMove={(e) => e.pointerType !== 'touch' && point(e)}
      onPointerDown={point}
      onPointerLeave={(e) => e.pointerType !== 'touch' && setActive(undefined)}
    >
      <div className={cx('relative size-full', shade)}>
        <div
          role="img"
          aria-label={name}
          className="size-full [&>svg]:block [&>svg]:size-full"
          // Drawn by our own code, library texts are escaped there
          dangerouslySetInnerHTML={{ __html: art }}
        />
        {screen && (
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
      </div>
      {shown && words && (
        <>
          <span
            aria-hidden="true"
            className={cx(
              'part-ring pointer-events-none absolute z-20',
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
            className="pointer-events-none absolute z-30 w-max max-w-60 rounded-xl bg-ink px-3.5 py-2.5 text-[13.5px] leading-snug text-panel shadow-pop"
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
  )
}
