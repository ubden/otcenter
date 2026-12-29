import type RFB from '@novnc/novnc'
import { type RefObject, useEffect, useRef, useState } from 'react'
import type { ScreenCheck, ScreenMessage, ScreenSeat } from '../../../api/types'
import { copyOf, type PictureSize, watchSize } from './picture'

export type Phase =
  | { at: 'connecting' }
  | { at: 'waiting'; seats: ScreenSeat[] }
  | { at: 'open'; recorded: boolean; since: number }
  | { at: 'failed'; check: ScreenCheck }
  | { at: 'denied'; code: string }
  | { at: 'closed'; code: number }

/** What was on the screen when the connection ended. */
export interface Still {
  picture: HTMLCanvasElement
  at: number
}

export const socketUrl = (path: string) => `${location.origin.replace(/^http/, 'ws')}/api/v1${path}`

/**
 * Keeps a panel on the element `box`. The server first answers in words and then sends the
 * picture over the same connection. Another `round` asks for a new connection.
 */
export function usePicture(
  box: RefObject<HTMLDivElement | null>,
  device: string,
  ask: { control: boolean; reason: string },
  round: number,
) {
  const rfb = useRef<RFB>(undefined)
  /** Bytes received, for whoever wants to know how much the picture takes. */
  const traffic = useRef(0)
  /** When this computer last sent something to the panel; the server counts from there, too. */
  const touched = useRef(0)
  const [phase, setPhase] = useState<Phase>({ at: 'connecting' })
  const [size, setSize] = useState<PictureSize>()
  const [still, setStill] = useState<Still>()
  const { control, reason } = ask
  // `round` only asks for a new connection.
  useEffect(() => {
    let over = false
    let socket: WebSocket | undefined
    const ending = new AbortController()
    const keep = () => {
      const picture = copyOf(box.current?.querySelector('canvas'))
      if (picture) setStill({ picture, at: Date.now() })
    }
    setPhase({ at: 'connecting' })
    import('@novnc/novnc').then(({ default: Screen }) => {
      const target = box.current
      if (over || !target) return
      const ws = new WebSocket(socketUrl(`/devices/${device}/screen/live`))
      socket = ws
      // The picture may be on its way before noVNC gets to say this itself.
      ws.binaryType = 'arraybuffer'
      ws.addEventListener('message', (e) => {
        if (e.data instanceof ArrayBuffer) traffic.current += e.data.byteLength
      })
      // Registered before noVNC listens, so the canvas is still there.
      ws.addEventListener('close', (e) => {
        if (over) return
        keep()
        rfb.current = undefined
        setPhase((p) => (p.at === 'failed' || p.at === 'denied' ? p : { at: 'closed', code: e.code }))
      })
      const show = (recorded: boolean) => {
        const screen = new Screen(target, ws, { shared: true })
        screen.viewOnly = !control
        screen.scaleViewport = true
        screen.showDotCursor = true
        screen.background = 'transparent'
        rfb.current = screen
        screen.addEventListener('connect', () => {
          const canvas = target.querySelector('canvas')
          if (canvas) ending.signal.addEventListener('abort', watchSize(canvas, setSize))
          touched.current = Date.now()
          for (const type of ['pointermove', 'pointerdown', 'wheel', 'keydown'])
            canvas?.addEventListener(type, () => (touched.current = Date.now()), { passive: true })
          setPhase({ at: 'open', recorded, since: Date.now() })
          setStill(undefined)
          if (control) screen.focus()
        })
      }
      ws.onopen = () => ws.send(JSON.stringify({ control, reason }))
      ws.onmessage = (e) => {
        const m = JSON.parse(e.data) as ScreenMessage
        if (m.type === 'open') show(m.recorded)
        else if (m.type === 'waiting') setPhase({ at: 'waiting', seats: m.seats })
        else if (m.type === 'connecting') setPhase({ at: 'connecting' })
        else if (m.type === 'failed') setPhase({ at: 'failed', check: m.check })
        else setPhase({ at: 'denied', code: m.code })
      }
    })
    return () => {
      over = true
      ending.abort()
      // Between watching and control the last picture stays, so that nothing flashes.
      if (rfb.current) {
        keep()
        rfb.current.disconnect()
      } else socket?.close()
      rfb.current = undefined
    }
  }, [box, device, control, reason, round])
  return { rfb, phase, size, still, traffic, touched }
}
