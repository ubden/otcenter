import type { DeviceScreen, ScreenCheck, ScreenMessage, ScreenSession } from '../api/types'
import type { Lang } from '../prefs'
import { rest, units } from './recorded'
import { demoOnly, missing } from './refusal'
import type { Panel } from './screen/panel'
import type { Rfb } from './screen/rfb'
import type { Host, Line } from './socket'
import { newId, type World } from './world'

/** Close codes of the server. */
const [LEFT, PANEL, STOPPED, COMPLETE, INTERRUPTED] = [1000, 4001, 4003, 4001, 4006]
const TICK = 100
/** What a session may keep of its picture. A longer one goes on without being recorded. */
const MOST = 24 * 1024 * 1024

interface Take {
  at: number
  data: Uint8Array
}

/** Who sits at the panel now. */
interface Seat {
  session: ScreenSession
  end: (code: number) => void
}

/** The screen of the filling panel: one machine, and everybody who looks at it. */
export class Screens {
  private readonly own = new Map<string, ScreenSession[]>()
  private readonly takes = new Map<string, Take[]>()
  private readonly seats = new Map<string, Seat>()
  private readonly checks = new Map<string, ScreenCheck>()
  private panel: Promise<{ panel: Panel; Rfb: typeof Rfb }> | undefined
  isOn = true

  constructor(
    private readonly world: World,
    private readonly lang: () => Lang,
  ) {}

  private async recorded(device: string) {
    this.world.device(device)
    return (await rest()).of[device]?.screen
  }

  /** Only one panel of the plant has a screen behind its address. */
  private async isDrawn(device: string) {
    const screen = await this.recorded(device)
    return !!screen?.own && screen.settings.method === 'vnc'
  }

  async look(device: string): Promise<DeviceScreen> {
    const recorded = await this.recorded(device)
    const nothing: DeviceScreen = {
      settings: {
        method: 'none',
        host: '',
        port: null,
        url: '',
        seats: 1,
        has_view_password: false,
        has_control_password: false,
      },
      own: false,
      check: null,
      seats: [],
      sessions: [],
    }
    const screen = recorded ?? nothing
    const seats = [...this.seats.values()].filter((s) => s.session.device_id === device)
    return {
      ...screen,
      check: this.checks.get(device) ?? screen.check,
      seats: seats.map(({ session: s }) => ({
        id: s.id,
        user: s.user,
        control: s.control,
        active: true,
        since: s.started_at,
      })),
      sessions: [...(this.own.get(device) ?? []), ...screen.sessions],
    }
  }

  async check(device: string): Promise<ScreenCheck> {
    if (!(await this.isDrawn(device))) throw demoOnly()
    const { on, off } = (await units()).screen
    const check = { ...(this.isOn ? on : off), at: Date.now() }
    this.checks.set(device, check)
    this.world.publish({ type: 'screen', data: device })
    return check
  }

  stop(seat: string) {
    const s = this.seats.get(seat)
    if (!s) throw missing('seat')
    s.end(STOPPED)
  }

  /** The VNC server of the panel is switched off: whoever looks at it is thrown out. */
  switch(isOn: boolean) {
    this.isOn = isOn
    if (!isOn) for (const s of [...this.seats.values()]) s.end(PANEL)
  }

  private open() {
    if (this.panel) return this.panel
    this.panel = Promise.all([import('./screen/panel'), import('./screen/rfb')]).then(([{ Panel }, { Rfb }]) => {
      const panel = new Panel()
      let before = Date.now()
      // The machine goes on while nobody looks.
      setInterval(() => {
        const now = Date.now()
        panel.advance((now - before) / 1000)
        before = now
      }, TICK)
      return { panel, Rfb }
    })
    // The next one who asks tries again.
    this.panel.catch(() => {
      this.panel = undefined
    })
    return this.panel
  }

  /** Somebody opens the screen: first the words of the server, then the panel itself. */
  live =
    (device: string): Host =>
    (line) => {
      let rfb: Rfb | undefined
      let leave = (_code: number) => {}
      let isGone = false
      const say = (m: ScreenMessage) => line.tell(JSON.stringify(m))
      const begin = async (words: string) => {
        const { control, reason } = JSON.parse(words) as { control: boolean; reason: string }
        if (!(await this.isDrawn(device))) {
          say({ type: 'denied', code: 'demo_only' })
          return line.end(LEFT)
        }
        if (control && !reason.trim()) {
          say({ type: 'denied', code: 'reason_needed' })
          return line.end(LEFT)
        }
        say({ type: 'connecting' })
        const check = await this.check(device)
        if (!this.isOn) {
          say({ type: 'failed', check })
          return line.end(LEFT)
        }
        const { panel, Rfb } = await this.open()
        if (isGone) return
        let timer: ReturnType<typeof setInterval> | undefined
        const seat = this.sit(device, control, reason.trim(), line, () => {
          clearInterval(timer)
          panel.touch(-1, -1, false)
        })
        say({ type: 'open', session: seat.session, recorded: seat.isRecorded })
        const source = {
          picture: () => panel.picture(this.lang()),
          touch: (x: number, y: number, pressed: boolean) => panel.touch(x, y, pressed),
        }
        rfb = new Rfb(source, seat.send, control)
        timer = setInterval(() => rfb?.tick(), TICK)
        leave = seat.leave
        rfb.begin()
      }
      return {
        hear: (data) => {
          if (typeof data === 'string') begin(data).catch(() => line.end(INTERRUPTED))
          else rfb?.take(data)
        },
        left: () => {
          isGone = true
          leave(LEFT)
        },
      }
    }

  /** Takes a seat, writes the session down and records it as the policy says. */
  private sit(device: string, control: boolean, reason: string, line: Line, ended: () => void) {
    const session: ScreenSession = {
      id: newId(),
      device_id: device,
      user: this.world.user?.username ?? '',
      control,
      reason,
      started_at: Date.now(),
      ended_at: null,
      ending: null,
      recording: null,
    }
    const isRecorded = control && this.world.base['screens/policy'].record
    const takes: Take[] = []
    let size = 0
    const list = this.own.get(device) ?? []
    this.own.set(device, [session, ...list])
    const name = this.world.device(device).name
    this.world.note(control ? 'screen.control' : 'screen.view', name, { id: device, session: session.id, reason })
    const send = (data: Uint8Array) => {
      line.tell(data)
      if (!isRecorded || size > MOST) return
      takes.push({ at: Date.now() - session.started_at, data })
      size += data.length
    }
    const leave = (code: number) => {
      if (!this.seats.delete(session.id)) return
      ended()
      const ending = code === PANEL ? 'panel' : code === STOPPED ? 'stopped' : 'left'
      Object.assign(session, { ended_at: Date.now(), ending, recording: isRecorded ? size : null })
      if (isRecorded) this.takes.set(session.id, takes)
      if (control) this.world.note('screen.end', name, { session: session.id, ending })
      this.world.publish({ type: 'screen', data: device })
    }
    const end = (code: number) => {
      leave(code)
      line.end(code)
    }
    this.seats.set(session.id, { session, end })
    this.world.publish({ type: 'screen', data: device })
    return { session, isRecorded, send, leave }
  }

  /** Plays a session as fast as it is asked for. The end is told by its own close code. */
  replay =
    (id: string, speed: number): Host =>
    (line) => {
      let timer: ReturnType<typeof setTimeout> | undefined
      const play = async () => {
        const next = await this.pieces(id)
        const begin = Date.now()
        let piece = next()
        const go = () => {
          const at = (Date.now() - begin) * speed
          for (; piece && piece.at <= at; piece = next()) line.tell(piece.data)
          if (piece) timer = setTimeout(go, 5)
          else line.end(COMPLETE)
        }
        go()
      }
      return {
        hear: () => void play().catch(() => line.end(INTERRUPTED)),
        left: () => clearTimeout(timer),
      }
    }

  private async pieces(id: string): Promise<() => Take | undefined> {
    const takes = this.takes.get(id)
    if (takes) {
      let i = 0
      return () => takes[i++]
    }
    const { of } = await rest()
    const session = Object.values(of)
      .flatMap((d) => d.screen.sessions)
      .find((s) => s.id === id)
    if (!session?.recording) throw missing('recording')
    const { film } = await import('./screen/film')
    const frames = film((session.ended_at ?? session.started_at) - session.started_at, this.lang())
    return () => frames.next().value ?? undefined
  }
}
