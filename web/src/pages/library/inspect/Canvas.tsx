import { Maximize, Minus, PanelTopClose, PanelTopOpen, Plus } from 'lucide-react'
import {
  type KeyboardEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import type { Model } from '../../../api/types'
import { drawFace, faceSize, MARGIN } from '../../../drawings'
import { useI18n } from '../../../i18n'
import { type Connection, isPart, isRow, roleOf } from '../../../technical/resolve'
import type { Face } from '../../../technical/types'
import { cx, IconButton } from '../../../ui/base'
import { useConnectionName } from './names'
import { hit, lampSpots, type Spot, spotsOf } from './spots'

export interface Chosen {
  id: string
  contact?: number
}

interface View {
  /** Pixels per millimetre, and where the upper left corner of the drawing stands. */
  k: number
  x: number
  y: number
}

interface Point {
  x: number
  y: number
}

/** Begins the id of a lamp, which stands among the sockets of the drawing. */
export const LAMP = 'lamp '

/** The most pixels per millimetre: a contact of an RJ45 socket is then as wide as a finger. */
const MOST = 28

/** One side of the device as large as the page: it can be moved, enlarged and asked. */
export function Canvas({
  model,
  face,
  list,
  lamps,
  chosen,
  onChoose,
}: {
  model: Model
  face: Face
  list: Connection[]
  /** Names of the lamps about which something is known. */
  lamps: string[]
  chosen?: Chosen
  onChoose: (c: Chosen | undefined) => void
}) {
  const { t } = useI18n()
  const nameOf = useConnectionName()
  const frame = useRef<HTMLDivElement>(null)
  const drawing = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState({ w: 0, h: 0 })
  const [view, setView] = useState<View>()
  /** Set while the drawing goes by itself, for example to what was chosen in the list. */
  const [gliding, setGliding] = useState(false)
  const [spots, setSpots] = useState<Spot[]>([])
  const [under, setUnder] = useState<Chosen>()
  /** All that lies under covers or comes with optional parts, at once. */
  const [lids, setLids] = useState(false)

  const here = useMemo(() => list.filter((c) => c.face === face), [list, face])
  const art = useMemo(() => drawFace(model, face, here), [model, face, here])
  const size = faceSize(model, face)
  const [w, h] = [size.w + 2 * MARGIN, size.h + 2 * MARGIN]

  useLayoutEffect(() => {
    const el = frame.current
    if (!el) return
    const measure = () => setRoom({ w: el.clientWidth, h: el.clientHeight })
    measure()
    const watcher = new ResizeObserver(measure)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])

  const whole = useMemo<View | undefined>(() => {
    if (!room.w || !room.h) return
    const edge = room.w < 640 ? 20 : 56
    const k = Math.max(0.1, Math.min((room.w - 2 * edge) / w, (room.h - 2 * edge) / h, 9))
    return { k, x: (room.w - w * k) / 2, y: (room.h - h * k) / 2 }
  }, [room, w, h])
  // Another side or another room begins with the whole of it.
  useLayoutEffect(() => {
    setGliding(false)
    setView(whole)
  }, [whole])

  const shown = !!view
  useLayoutEffect(() => {
    const svg = drawing.current?.querySelector('svg')
    if (svg) setSpots([...spotsOf(svg, here), ...lampSpots(svg, lamps, LAMP)])
    setUnder(undefined)
  }, [art, here, lamps, shown])

  // The front stays as it is delivered. What is chosen or lies under the pointer appears, and hides its neighbours only then.
  const covered = face === 'front' ? here.filter((c) => (c.covered || c.optional) && !isPart(c.at) && !isRow(c)) : []
  const isShut = (id: string) => !lids && covered.some((c) => c.id === id) && id !== chosen?.id && id !== under?.id
  useLayoutEffect(() => {
    for (const el of drawing.current?.querySelectorAll<SVGGElement>('[data-lid]') ?? [])
      el.classList.toggle('is-open', lids || el.dataset.lid === chosen?.id || el.dataset.lid === under?.id)
  }, [art, shown, lids, chosen?.id, under?.id])

  const most = Math.max(MOST, whole?.k ?? 0)
  const least = (whole?.k ?? 0.1) * 0.8
  /** A part of the device always stays in sight. */
  const held = useCallback(
    ({ k, x, y }: View): View => {
      const hold = (at: number, long: number, all: number) => Math.min(Math.max(at, 80 - long), all - 80)
      return { k, x: hold(x, w * k, room.w), y: hold(y, h * k, room.h) }
    },
    [w, h, room],
  )
  const zoom = useCallback(
    (by: number, px = room.w / 2, py = room.h / 2) =>
      setView((v) => {
        if (!v) return v
        const k = Math.min(Math.max(v.k * by, least), most)
        return held({ k, x: px - ((px - v.x) * k) / v.k, y: py - ((py - v.y) * k) / v.k })
      }),
    [held, least, most, room],
  )

  // React listens to the wheel passively, so the page would scroll as well.
  useEffect(() => {
    const el = frame.current
    if (!el) return
    const wheel = (e: WheelEvent) => {
      e.preventDefault()
      setGliding(false)
      const r = el.getBoundingClientRect()
      const far = e.deltaMode ? e.deltaY * 30 : e.deltaY
      zoom(Math.exp(-far * (e.ctrlKey ? 0.01 : 0.0016)), e.clientX - r.left, e.clientY - r.top)
    }
    el.addEventListener('wheel', wheel, { passive: false })
    return () => el.removeEventListener('wheel', wheel)
  }, [zoom])

  // What was chosen in the list comes to the middle, large enough to tell its contacts apart.
  const wanted = chosen && `${face} ${chosen.id} ${chosen.contact ?? ''}`
  const seen = useRef<string>(undefined)
  const fromHere = useRef(false)
  useEffect(() => {
    if (!wanted || !room.w) seen.current = wanted
    const spot = spots.find((s) => s.id === chosen?.id)
    if (!wanted || !chosen || !spot || !room.w || seen.current === wanted) return
    seen.current = wanted
    if (fromHere.current) {
      fromHere.current = false
      return
    }
    const a = spot.area
    const contact = chosen.contact === undefined ? undefined : spot.contacts.get(chosen.contact)
    setGliding(true)
    setView((v) => {
      if (!v) return v
      const fits = Math.min((room.w * 0.62) / (a.w * w), (room.h * 0.5) / (a.h * h), 16)
      const k = Math.min(Math.max(v.k, fits), most)
      // A strip that is longer than the page goes to the contact that is meant.
      const to = contact && a.w * w * k > room.w * 0.9 ? contact : a
      return held({
        k,
        x: room.w / 2 - (to.x + to.w / 2) * w * k,
        y: room.h / 2 - (a.y + a.h / 2) * h * k,
      })
    })
  }, [chosen, wanted, spots, held, most, room, w, h])

  const fingers = useRef(new Map<number, Point>())
  const moved = useRef(false)
  const point = (e: PointerEvent): Point => {
    const r = frame.current!.getBoundingClientRect()
    return { x: e.clientX - r.left, y: e.clientY - r.top }
  }
  const at = (p: Point) => view && hit(spots, p.x - view.x, p.y - view.y, w * view.k, h * view.k)

  const down = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button || (e.target as Element).closest('button')) return
    fingers.current.set(e.pointerId, point(e))
    if (fingers.current.size === 1) moved.current = false
    setGliding(false)
  }
  const move = (e: PointerEvent<HTMLDivElement>) => {
    const p = point(e)
    // A button let go outside the frame was not reported here.
    if (!e.buttons) fingers.current.delete(e.pointerId)
    const before = fingers.current.get(e.pointerId)
    if (!before) {
      const next = e.pointerType === 'touch' ? undefined : at(p)
      if (next?.id !== under?.id || next?.contact !== under?.contact) setUnder(next)
      return
    }
    const other = [...fingers.current].find(([id]) => id !== e.pointerId)?.[1]
    if (other) {
      const far = (q: Point) => Math.hypot(q.x - other.x, q.y - other.y)
      moved.current = true
      if (far(before) > 0) zoom(far(p) / far(before), (p.x + other.x) / 2, (p.y + other.y) / 2)
    } else {
      if (!moved.current && Math.hypot(p.x - before.x, p.y - before.y) < 5) return
      if (!moved.current) e.currentTarget.setPointerCapture(e.pointerId)
      moved.current = true
      setUnder(undefined)
      setView((v) => v && held({ ...v, x: v.x + p.x - before.x, y: v.y + p.y - before.y }))
    }
    fingers.current.set(e.pointerId, p)
  }
  const up = (e: PointerEvent<HTMLDivElement>) => {
    if (!fingers.current.delete(e.pointerId) || moved.current || e.type === 'pointercancel') return
    const next = at(point(e))
    // The device stays where it is when the click was on it.
    fromHere.current = !!next && `${face} ${next.id} ${next.contact ?? ''}` !== wanted
    onChoose(next)
  }

  /** Whoever goes on with the Tab key sees where that leads. */
  const bring = (a: Spot['area']) =>
    go(() =>
      setView((v) => {
        if (!v) return v
        const off = (at: number, long: number, all: number) => Math.max(32 - at, Math.min(0, all - 32 - at - long))
        return held({
          ...v,
          x: v.x + off(v.x + a.x * w * v.k, a.w * w * v.k, room.w),
          y: v.y + off(v.y + a.y * h * v.k, a.h * h * v.k, room.h),
        })
      }),
    )
  const go = (to: () => void) => {
    setGliding(true)
    to()
  }
  const keys = (e: KeyboardEvent) => {
    if (e.ctrlKey || e.altKey || e.metaKey) return
    const step = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[e.key]
    if (step) go(() => setView((v) => v && held({ ...v, x: v.x + step[0]!, y: v.y + step[1]! })))
    else if (e.key === '+' || e.key === '=') go(() => zoom(1.3))
    else if (e.key === '-') go(() => zoom(1 / 1.3))
    else if (e.key === '0') go(() => setView(whole))
    else return
    e.preventDefault()
  }

  const near = under && spots.find((s) => s.id === under.id)
  const nearby = near && here.find((c) => c.id === near.id)
  const label = near && ((under.contact === undefined ? undefined : near.contacts.get(under.contact)) ?? near.area)
  const titleOf = (id: string) => {
    const c = here.find((x) => x.id === id)
    return c ? nameOf(c) : t('insp_lamp', { lamp: id.slice(LAMP.length) })
  }
  const nearContact = under?.contact === undefined ? undefined : nearby?.rows.flat()[under.contact]
  const open = chosen && spots.find((s) => s.id === chosen.id)
  const named = open && here.find((c) => c.id === open.id)?.rows.flat()
  const share = (v: number) => `${v * 100}%`
  return (
    // biome-ignore lint/a11y/useSemanticElements: a drawing that is moved is no part of a form
    <div
      ref={frame}
      role="group"
      aria-label={t('look_canvas', { model: model.name })}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the arrows move the drawing
      tabIndex={0}
      onKeyDown={keys}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
      onPointerLeave={() => setUnder(undefined)}
      onDoubleClick={(e) => {
        if ((e.target as Element).closest('button')) return
        const r = e.currentTarget.getBoundingClientRect()
        go(() => zoom(1.8, e.clientX - r.left, e.clientY - r.top))
      }}
      className={cx(
        'look-frame relative size-full touch-none overflow-clip select-none focus-visible:-outline-offset-4',
        under ? 'cursor-pointer' : 'cursor-grab active:cursor-grabbing',
      )}
    >
      {view && (
        <div
          className={cx('look-canvas absolute top-0 left-0', gliding && 'look-gliding')}
          style={{ width: w * view.k, height: h * view.k, transform: `translate(${view.x}px, ${view.y}px)` }}
        >
          <div
            ref={drawing}
            role="img"
            aria-label={`${model.name}, ${t(`face_${face}`)}`}
            className="size-full [&>svg]:block [&>svg]:size-full"
            // Drawn by our own code, library texts are escaped there
            dangerouslySetInnerHTML={{ __html: art }}
          />
          {spots.map((s, i) => {
            const on = chosen?.id === s.id
            return (
              <button
                key={`${s.id} ${i}`}
                type="button"
                aria-label={titleOf(s.id)}
                aria-pressed={on}
                // The pointer is asked by the frame, which also knows the contacts.
                className={cx(
                  'look-spot pointer-events-none absolute rounded-md',
                  on ? 'look-spot-on' : under?.id === s.id && 'look-spot-near',
                  isShut(s.id) && 'look-spot-lid',
                )}
                onClick={() => onChoose({ id: s.id })}
                onFocus={(e) => e.currentTarget.matches(':focus-visible') && bring(s.area)}
                style={{
                  left: share(s.area.x),
                  top: share(s.area.y),
                  width: share(s.area.w),
                  height: share(s.area.h),
                }}
              />
            )
          })}
          {open &&
            [...open.contacts].map(([i, a]) => {
              const contact = named?.[i]
              const wide = Math.min(a.w * w, a.h * h) * view.k
              if (!contact || wide < 3) return null
              return (
                <span
                  key={i}
                  aria-hidden="true"
                  data-role={roleOf(contact)}
                  className={cx(
                    'look-contact pointer-events-none absolute',
                    chosen?.contact === i && 'look-contact-on',
                  )}
                  style={{
                    left: share(a.x + a.w / 2),
                    top: share(a.y + a.h / 2),
                    width: Math.min(Math.max(5, wide * 0.55), 22),
                  }}
                />
              )
            })}
          {near && label && (
            <span
              className="pointer-events-none absolute z-20 w-max max-w-64 -translate-x-1/2 rounded-xl bg-ink px-3 py-1.5 text-center text-[13px] leading-snug font-medium text-panel shadow-pop"
              style={{
                left: Math.min(Math.max((label.x + label.w / 2) * w * view.k, 130 - view.x), room.w - 130 - view.x),
                ...(label.y * h * view.k + view.y > 64
                  ? { bottom: `calc(${share(1 - label.y)} + 10px)` }
                  : { top: `calc(${share(label.y + label.h)} + 10px)` }),
              }}
            >
              {titleOf(near.id)}
              {nearContact && (
                <span className="font-mono">
                  {' · '}
                  {nearContact.name}
                  {nearContact.known?.signal && ` ${nearContact.known.signal}`}
                </span>
              )}
            </span>
          )}
        </div>
      )}
      <div className="absolute right-4 bottom-4 z-10 flex items-center gap-0.5 rounded-full bg-panel/85 p-1 shadow-pop backdrop-blur-md">
        {covered.length > 0 && (
          <IconButton
            label={t(lids ? 'look_lids_shut' : 'look_lids_open')}
            className="rounded-full"
            onClick={() => setLids((v) => !v)}
          >
            {lids ? <PanelTopClose size={16} /> : <PanelTopOpen size={16} />}
          </IconButton>
        )}
        <IconButton label={t('zoom_out')} className="rounded-full" onClick={() => go(() => zoom(1 / 1.4))}>
          <Minus size={16} />
        </IconButton>
        <IconButton label={t('look_whole')} className="rounded-full" onClick={() => go(() => setView(whole))}>
          <Maximize size={15} />
        </IconButton>
        <IconButton label={t('zoom_in')} className="rounded-full" onClick={() => go(() => zoom(1.4))}>
          <Plus size={16} />
        </IconButton>
      </div>
    </div>
  )
}
