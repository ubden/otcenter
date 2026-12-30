import {
  memo,
  type PointerEvent,
  type ReactNode,
  type RefObject,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import { flushSync } from 'react-dom'
import { Link, useViewTransitionState } from 'react-router'
import type { Entry } from '../../api/queries'
import type { Area, Device, DeviceStatus } from '../../api/types'
import { MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { alarming, DeviceArt, Mark, type Shown, STATE_COLOR, URGENCY } from '../../ui/device'
import { StageSurface } from '../../ui/stage'
import { useFigure } from '../device/values/figure'
import { useFlow } from '../library/flow'
import { CloserLook } from './CloserLook'

export interface Row {
  d: Device
  s: DeviceStatus | undefined
  c: Shown
  entry: Entry | undefined
}

const CAPTION = 118
const GAP = 26
const SECTION = 60
const TALLEST = 232
/** Devices this far outside the view are drawn already. */
const AHEAD = 400

const size = (r: Row) => ({
  w: (r.entry?.model.size.width ?? 60) + 2 * MARGIN,
  h: (r.entry?.model.size.height ?? 60) + 2 * MARGIN,
})

interface Placed {
  row: Row
  x: number
  w: number
}

/** All devices side by side at one scale, each area on a rail of its own. */
function build(groups: { area: Area; list: Row[] }[], scale: number) {
  let x = 0
  const sections = groups.map(({ area, list }) => {
    const start = x
    const items = list.map((row) => {
      const w = Math.max(CAPTION, size(row).w * scale)
      const item: Placed = { row, x, w }
      x += w + GAP
      return item
    })
    const w = x - GAP - start
    x += SECTION - GAP
    return { area, x: start, w, items }
  })
  return { sections, total: Math.max(0, x - SECTION) }
}

/**
 * The plant itself: every device in its true proportion on the rail of its area, with
 * the lamps it reports. A device that needs somebody stands in the light. Choosing one
 * brings it closer, together with its live values.
 */
export function Stage({ rows, areas, children }: { rows: Row[]; areas: Area[]; children: ReactNode }) {
  const [near, setNear] = useState<string>()
  /** The device that is on its way between the rail and the front. */
  const [moving, flow] = useFlow<string>()
  const box = useRef<HTMLElement>(null)
  const [tall, setTall] = useState(0)
  const back = useRef<Back>(undefined)
  const wall = useMemo(
    () =>
      areas.map((area) => ({ area, list: rows.filter((r) => r.d.area_id === area.id) })).filter((x) => x.list.length),
    [rows, areas],
  )
  const order = useMemo(() => wall.flatMap((x) => x.list), [wall])
  const index = order.findIndex((r) => r.d.id === near)
  const chosen = order[index]

  const glide = (id: string | undefined, next: string | undefined) => flow(id, () => flushSync(() => setNear(next)))

  return (
    <StageSurface ref={box} alert={rows.some((r) => alarming(r.c))}>
      {chosen ? (
        <CloserLook
          row={chosen}
          tall={tall}
          place={`${index + 1} / ${order.length}`}
          onStep={(by) => glide(undefined, order[(index + by + order.length) % order.length]?.d.id)}
          onClose={() => {
            back.current = { left: back.current?.left ?? 0, id: chosen.d.id }
            glide(chosen.d.id, undefined)
          }}
        />
      ) : (
        <div className="relative pt-7 pb-6 sm:pt-9">
          <div className="relative z-2 px-5 sm:px-8">{children}</div>
          <Wall
            groups={wall}
            moving={moving}
            back={back}
            onPick={(id, left) => {
              // What stands below the stage keeps its place.
              setTall(box.current?.offsetHeight ?? 0)
              back.current = { left, id }
              glide(id, id)
            }}
          />
        </div>
      )}
    </StageSurface>
  )
}

/** The device that steps back into its place, and where the wall was scrolled to. */
interface Back {
  id: string
  left: number
}

function Wall({
  groups,
  moving,
  back,
  onPick,
}: {
  groups: { area: Area; list: Row[] }[]
  moving?: string
  back: RefObject<Back | undefined>
  onPick: (id: string, left: number) => void
}) {
  const view = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState(0)
  const [left, setLeft] = useState(0)
  const drag = useRef<{ x: number; from: number; moved: boolean }>(undefined)

  useLayoutEffect(() => {
    const el = view.current
    if (!el) return
    const measure = () => setRoom(el.clientWidth)
    measure()
    const watcher = new ResizeObserver(measure)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])

  const { sections, total, scale, tall } = useMemo(() => {
    const highest = Math.max(...groups.flatMap((g) => g.list.map((r) => size(r).h)), 1)
    let scale = Math.min(1.3, TALLEST / highest)
    // A small plant may fill the room it has.
    while (scale < 1.9 && highest * (scale + 0.05) < TALLEST * 1.15 && build(groups, scale + 0.05).total <= room - 64)
      scale += 0.05
    return { ...build(groups, scale), scale, tall: highest * scale }
  }, [groups, room])

  // Whoever opens the page sees the device in trouble without searching, whoever comes back the one just left.
  const looked = useRef(false)
  useLayoutEffect(() => {
    const el = view.current
    if (looked.current || !room || !el) return
    looked.current = true
    const id = back.current?.id
    const items = sections.flatMap((s) => s.items)
    const first = id
      ? items.find((i) => i.row.d.id === id)
      : items.filter((i) => alarming(i.row.c)).sort((a, b) => URGENCY.indexOf(a.row.c) - URGENCY.indexOf(b.row.c))[0]
    if (!first) return
    el.scrollLeft = back.current?.left ?? 0
    if (first.x < el.scrollLeft || first.x + first.w > el.scrollLeft + room - 64)
      el.scrollLeft = first.x - room / 2 + first.w / 2
    setLeft(el.scrollLeft)
  }, [sections, room, back])

  const visible = (x: number, w: number) => x + w > left - AHEAD && x < left + room + AHEAD
  const wide = total > room - 64

  const down = (e: PointerEvent) => {
    // Fingers scroll by themselves.
    if (e.pointerType === 'mouse' && e.button === 0)
      drag.current = { x: e.clientX, from: view.current?.scrollLeft ?? 0, moved: false }
  }
  const move = (e: PointerEvent) => {
    const d = drag.current
    if (!d || !view.current) return
    if (!e.buttons) {
      drag.current = undefined
      return
    }
    if (Math.abs(e.clientX - d.x) > 5) d.moved = true
    if (d.moved) view.current.scrollLeft = d.from - (e.clientX - d.x)
  }

  return (
    <>
      <div
        ref={view}
        onScroll={(e) => setLeft(e.currentTarget.scrollLeft)}
        onPointerDown={down}
        onPointerMove={move}
        onClickCapture={(e) => {
          if (drag.current?.moved) {
            e.preventDefault()
            e.stopPropagation()
          }
          drag.current = undefined
        }}
        className={cx('stage-wall relative mt-6 overflow-x-auto overflow-y-hidden', wide && 'cursor-grab')}
      >
        <div className="relative" style={{ width: total + 64, height: tall + 132 }}>
          {sections.map(
            ({ area, x, w, items }) =>
              visible(x, w) && (
                <div key={area.id} className="absolute top-0" style={{ left: x + 32, width: w }}>
                  <Link
                    to={`/fabrika?bolum=${area.id}`}
                    draggable={false}
                    className="absolute top-2 left-0 max-w-full truncate text-[13px] font-medium text-ink-3 transition-colors hover:text-ink"
                  >
                    {area.name}
                  </Link>
                  <span
                    aria-hidden="true"
                    className="din-rail absolute -inset-x-4 h-4"
                    style={{ top: 48 + tall / 2 - 8 }}
                  />
                  {items.map(
                    (item, i) =>
                      visible(item.x, item.w) && (
                        <OnRail
                          key={item.row.d.id}
                          {...item}
                          x={item.x - x}
                          scale={scale}
                          tall={tall}
                          order={i}
                          moving={moving === item.row.d.id}
                          back={back}
                          onPick={(id) => onPick(id, left)}
                        />
                      ),
                  )}
                </div>
              ),
          )}
        </div>
      </div>
      {wide && (
        <Minimap
          items={sections.flatMap((s) => s.items)}
          total={total}
          left={left}
          room={room}
          onMove={(to) => view.current?.scrollTo({ left: to })}
        />
      )}
    </>
  )
}

function OnRail({
  row,
  x,
  w,
  scale,
  tall,
  order,
  moving,
  back,
  onPick,
}: Placed & {
  scale: number
  tall: number
  order: number
  moving: boolean
  back: RefObject<Back | undefined>
  onPick: (id: string) => void
}) {
  const { t } = useI18n()
  const { d, s, c, entry } = row
  const link = useRef<HTMLAnchorElement>(null)
  useEffect(() => {
    if (back.current?.id !== d.id) return
    back.current = undefined
    link.current?.focus({ preventScroll: true })
  }, [back, d.id])
  const alarm = alarming(c)
  // Coming back from the page of the device, its drawing returns to the rail.
  const leaving = useViewTransitionState(`/cihaz/${d.id}`)
  const figure = useFigure()(d, s, entry)
  const answered = !alarm && c !== 'none' && c !== 'unknown'
  return (
    <Link
      ref={link}
      to={`/cihaz/${d.id}`}
      draggable={false}
      onClick={(e) => {
        // The address stays usable: a new tab still opens the page of the device.
        if (e.ctrlKey || e.metaKey || e.shiftKey) return
        e.preventDefault()
        onPick(d.id)
      }}
      className="stage-in absolute top-12 flex flex-col items-center rounded-xl outline-offset-4"
      style={{ left: x, width: w, '--i': order } as React.CSSProperties}
    >
      <span className="stage-spot relative grid place-items-center" style={{ height: tall }}>
        {alarm && <span aria-hidden="true" className={cx('stage-halo', STATE_COLOR[c])} />}
        <span
          className={cx('stage-device relative', !alarm && 'stage-calm')}
          style={moving || leaving ? { viewTransitionName: `device-${d.id}` } : undefined}
        >
          <DeviceArt model={entry?.model} status={s ?? null} scale={scale} />
        </span>
      </span>
      <span className="mt-4 block w-full text-center">
        <span className={cx('block truncate text-[13px] font-medium', alarm ? 'text-ink' : 'text-ink-2')}>
          {d.name}
        </span>
        <span
          className={cx(
            'mt-0.5 flex items-center justify-center gap-1.5 text-xs whitespace-nowrap tabular-nums',
            alarm ? STATE_COLOR[c] : 'text-ink-3',
          )}
        >
          <Mark c={c} size={11} />
          {/* A new key per check lets every fresh answer light up for a moment. */}
          <span key={s?.checked_at} className="fresh">
            {(answered && figure) || t(`c_${c}`)}
          </span>
        </span>
      </span>
    </Link>
  )
}

const Tick = memo(({ left, width, color }: { left: string; width: string; color: string }) => (
  <span
    className={cx('absolute top-2 h-2 min-w-px rounded-[2px] bg-current', color)}
    style={{ left, width: `calc(${width} - 1px)` }}
  />
))

/** The whole wall as a strip: one tick per device, colour only where something is wrong. */
function Minimap({
  items,
  total,
  left,
  room,
  onMove,
}: {
  items: Placed[]
  total: number
  left: number
  room: number
  onMove: (left: number) => void
}) {
  const go = (e: PointerEvent<HTMLDivElement>) => {
    const box = e.currentTarget.getBoundingClientRect()
    onMove(((e.clientX - box.left) / box.width) * (total + 64) - room / 2)
  }
  const share = (v: number) => `${(v / (total + 64)) * 100}%`
  return (
    <div className="mt-1 flex justify-center px-8" aria-hidden="true">
      <div
        className="relative h-6 w-full max-w-md cursor-pointer touch-none"
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId)
          go(e)
        }}
        onPointerMove={(e) => e.buttons && go(e)}
      >
        {items.map(({ row, x, w }) => (
          <Tick
            key={row.d.id}
            left={share(x + 32)}
            width={share(w)}
            color={alarming(row.c) ? STATE_COLOR[row.c] : 'text-ink/25'}
          />
        ))}
        <span
          className="absolute inset-y-0.5 rounded-md bg-ink/6 ring-1 ring-ink/45"
          style={{ left: share(left), width: share(Math.min(room, total + 64)) }}
        />
      </div>
    </div>
  )
}
