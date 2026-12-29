import RFB from '@novnc/novnc'
import { type PictureSize, watchSize } from './picture'
import { type Piece, straighten } from './recording'
import { socketUrl } from './usePicture'

/** The server sends a recording at most this much faster than it was made. */
const FASTEST = 16
/** What one frame of the page may spend on feeding noVNC, in milliseconds. */
const BUDGET = 12
/** The same while a jump back is prepared and nothing else moves. */
const JUMP_BUDGET = 40
/** The browser's half of the greeting; the server reads it in one go. */
const GREETING = new TextEncoder().encode('RFB 003.008\n\x01\x01')
/** Close code of a recording that was sent to its end. */
const COMPLETE = 4001
/** Pauses in a recording are cut to two seconds; a smaller difference is only haste. */
const CUT = 3000

/** Stands between the stored pieces and noVNC, which believes that it talks to a panel. */
class Feed {
  binaryType = 'arraybuffer'
  protocol = ''
  readyState = 'open'
  onopen: ((e: never) => void) | null = null
  onmessage: ((e: never) => void) | null = null
  onerror: ((e: never) => void) | null = null
  onclose: ((e: never) => void) | null = null
  send() {}
  close() {
    this.readyState = 'closed'
    queueMicrotask(() => this.onclose?.({ code: 1000 } as never))
  }
  give(data: ArrayBuffer) {
    this.onmessage?.({ data } as never)
  }
}

export interface PlayerState {
  phase: 'loading' | 'ready' | 'failed'
  /** Everything has arrived, so `end` is final. */
  complete: boolean
  /** Longer pauses were left out by the server. */
  shortened: boolean
  at: number
  end: number
  playing: boolean
  speed: number
  size: PictureSize | undefined
}

/** One noVNC with the place it has reached in the recording. */
interface Reel {
  rfb: RFB
  feed: Feed
  layer: HTMLDivElement
  next: number
  stop: () => void
}

/**
 * Plays a recorded session. The server only sends it from start to end, so it is fetched
 * once, as fast as the server allows, and played from memory: that is what makes pausing
 * and jumping possible.
 */
export class Player {
  pieces: Piece[] = []
  state: PlayerState = {
    phase: 'loading',
    complete: false,
    shortened: false,
    at: 0,
    end: 0,
    playing: true,
    speed: 1,
    size: undefined,
  }
  private listeners = new Set<() => void>()
  private socket: WebSocket
  private reel: Reel
  /** Takes over when it has reached the place that was asked for. */
  private spare: Reel | undefined
  private before = performance.now()
  private frame: number

  constructor(
    private host: HTMLElement,
    recording: string,
    /** How long the session was. */
    private session: number | undefined,
  ) {
    this.reel = this.load()
    this.socket = new WebSocket(socketUrl(`/screens/${recording}/replay?speed=${FASTEST}`))
    this.socket.binaryType = 'arraybuffer'
    this.socket.onopen = () => this.socket.send(GREETING)
    let first: number | undefined
    this.socket.onmessage = (e) => {
      first ??= performance.now()
      this.pieces.push({ at: (performance.now() - first) * FASTEST, data: e.data })
      this.set({ phase: 'ready', end: this.pieces.at(-1)!.at })
    }
    this.socket.onclose = (e) => this.finish(e.code === COMPLETE)
    this.frame = requestAnimationFrame(this.tick)
  }

  subscribe = (tell: () => void) => {
    this.listeners.add(tell)
    return () => void this.listeners.delete(tell)
  }
  snapshot = () => this.state

  private set(change: Partial<PlayerState>) {
    this.state = { ...this.state, ...change }
    for (const tell of this.listeners) tell()
  }

  private finish(whole: boolean) {
    if (!whole) return this.set({ phase: 'failed', playing: false })
    const raw = this.state.end
    this.pieces = straighten(this.pieces, this.session)
    const end = this.pieces.at(-1)?.at ?? 0
    this.set({
      phase: 'ready',
      complete: true,
      end,
      at: raw ? (this.state.at * end) / raw : 0,
      shortened: !!this.session && this.session - end > CUT,
    })
  }

  private load(): Reel {
    const layer = document.createElement('div')
    layer.style.cssText = 'position:absolute;inset:0'
    // Below the one that is shown, until that one goes.
    this.host.prepend(layer)
    const feed = new Feed()
    const rfb = new RFB(layer, feed)
    rfb.viewOnly = true
    rfb.scaleViewport = true
    rfb.background = 'transparent'
    const canvas = layer.querySelector('canvas')
    const stop = canvas ? watchSize(canvas, (size) => this.set({ size })) : () => {}
    return { rfb, feed, layer, next: 0, stop }
  }

  private drop(reel: Reel) {
    reel.stop()
    reel.rfb.disconnect()
    reel.layer.remove()
  }

  /** Gives a reel what belongs before `at`, as far as the time allows. True when it is there. */
  private wind(reel: Reel, at: number, until: number): boolean {
    for (let p = this.pieces[reel.next]; p && p.at <= at; p = this.pieces[reel.next]) {
      if (performance.now() > until) return false
      reel.feed.give(p.data)
      reel.next++
    }
    return true
  }

  private tick = (now: number) => {
    const { phase, playing, speed, end, complete } = this.state
    const passed = now - this.before
    this.before = now
    this.frame = requestAnimationFrame(this.tick)
    if (phase !== 'ready') return
    let { at } = this.state
    if (playing && !this.spare) {
      at = Math.min(end, at + passed * speed)
      const over = complete && at >= end
      this.set(over ? { at, playing: false } : { at })
    }
    const start = performance.now()
    if (!this.spare) return void this.wind(this.reel, at, start + BUDGET)
    if (!this.wind(this.spare, at, start + JUMP_BUDGET)) return
    this.drop(this.reel)
    this.reel = this.spare
    this.spare = undefined
  }

  /** The way back leads through the beginning: a picture is built from all that came before it. */
  seek(to: number) {
    const at = Math.max(0, Math.min(to, this.state.end))
    const back = (this.pieces[(this.spare ?? this.reel).next - 1]?.at ?? 0) > at
    if (back) {
      if (this.spare) this.drop(this.spare)
      this.spare = this.load()
    }
    this.set({ at })
  }

  toggle() {
    const { playing, at, end, complete } = this.state
    if (!playing && complete && at >= end) this.seek(0)
    this.set({ playing: !playing })
  }

  setSpeed(speed: number) {
    this.set({ speed })
  }

  close() {
    cancelAnimationFrame(this.frame)
    this.socket.onclose = null
    this.socket.close()
    this.listeners.clear()
    for (const reel of [this.reel, this.spare]) if (reel) this.drop(reel)
  }
}
