import { type ReactNode, type Ref, useCallback, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import type { Model } from '../../../api/types'
import { drawParts, SHOWCASE } from '../../../drawings'
import { cx } from '../../../ui/base'
import { LiveDrawing } from '../../../ui/LiveDrawing'
import type { PictureSize } from './picture'

interface Box {
  x: number
  y: number
  w: number
  h: number
}

/** Pixels a picture without a panel around it keeps from the edges. */
const EDGE = 12

/** Keeps the old measure when nothing changed, so that measuring comes to an end. */
const settled = <T extends object>(old: T | undefined, now: T): T =>
  old && Object.entries(now).every(([k, v]) => Math.abs(v - (old as Record<string, number>)[k]!) < 0.1) ? old : now

/** The largest box of these proportions in the middle of the room. */
function centred(room: PictureSize, { w, h }: PictureSize): Box {
  const k = Math.min((room.w - 2 * EDGE) / w, (room.h - 2 * EDGE) / h)
  return { x: (room.w - w * k) / 2, y: (room.h - h * k) / 2, w: w * k, h: h * k }
}

export const hasDisplay = (model: Model | undefined) =>
  !!model && drawParts(model, SHOWCASE).includes('data-part="screen"')

/**
 * A panel that fills the room it gets, with a live picture on its display. The picture
 * lies above the drawing instead of inside it: so it can grow out of the frame without
 * noVNC losing its place in the page, which would end the connection.
 */
export function PanelStage({
  model,
  name,
  bare,
  picture,
  size,
  marked,
  own,
  children,
}: {
  model: Model | undefined
  /** Lets the drawing fly here from the page of the device. */
  name: string
  /** Only the picture, without the panel. */
  bare: boolean
  picture: Ref<HTMLDivElement>
  size: PictureSize | undefined
  /** Somebody at this computer controls the panel. */
  marked?: boolean
  /** The panel draws its own pointer; otherwise the pointer of this computer stays visible. */
  own?: boolean
  /** Covers the picture. */
  children?: ReactNode
}) {
  const root = useRef<HTMLDivElement>(null)
  const [slot, setSlot] = useState<HTMLElement | null>(null)
  const [room, setRoom] = useState<PictureSize>()
  const [display, setDisplay] = useState<Box>()
  const framed = useMemo(() => hasDisplay(model), [model]) && !bare

  const measure = useCallback(() => {
    const el = root.current
    if (!el) return
    setRoom((old) => settled(old, { w: el.clientWidth, h: el.clientHeight }))
    if (!slot) return
    const [a, b] = [el.getBoundingClientRect(), slot.getBoundingClientRect()]
    setDisplay((old) => settled(old, { x: b.left - a.left, y: b.top - a.top, w: b.width, h: b.height }))
  }, [slot])
  // After every render: a new room gives the drawing a new size, and the picture follows it at once.
  useLayoutEffect(measure)
  useLayoutEffect(() => {
    if (!root.current) return
    const watcher = new ResizeObserver(() => flushSync(measure))
    watcher.observe(root.current)
    if (slot) watcher.observe(slot)
    return () => watcher.disconnect()
  }, [measure, slot])

  const pixels = size ?? { w: model?.screen?.px_width || 16, h: model?.screen?.px_height || 10 }
  const box = framed ? display : room && centred(room, pixels)
  const moves = useMoving(framed)
  return (
    <div ref={root} className="relative min-h-0 min-w-0 flex-1">
      {model && room && (
        <div
          className={cx(
            'absolute inset-0 grid place-items-center transition-opacity duration-300',
            !framed && 'pointer-events-none opacity-0',
          )}
          aria-hidden={!framed}
        >
          <div className="look-device" style={{ viewTransitionName: name }}>
            <LiveDrawing
              model={model}
              fit={{ w: room.w, h: room.h }}
              picture={<span ref={setSlot} className="block size-full" />}
            />
          </div>
        </div>
      )}
      <div
        data-marked={marked}
        data-moves={moves}
        data-pointer={own ? 'panel' : 'here'}
        className={cx('panel-picture absolute z-10 bg-black', !framed && 'rounded-[3px] ring-1 ring-ink/25')}
        style={box ? { left: box.x, top: box.y, width: box.w, height: box.h } : { visibility: 'hidden' }}
      >
        <div ref={picture} className="absolute inset-0 overflow-hidden" />
        {children}
      </div>
    </div>
  )
}

/** True while the picture is on its way between the panel and the whole stage, but not when a window is resized. */
function useMoving(framed: boolean) {
  const [arrived, setArrived] = useState(framed)
  useLayoutEffect(() => {
    if (arrived === framed) return
    const timer = setTimeout(() => setArrived(framed), 480)
    return () => clearTimeout(timer)
  }, [framed, arrived])
  return arrived !== framed
}
