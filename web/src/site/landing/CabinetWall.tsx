import { type ReactNode, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useMachineClock } from '../machine'
import { cx, Mark, Sign, still } from '../ui'
import { useWords } from '../words'
import { arrange, DEVICES, height, PANEL, width } from './cabinet'
import { PanelPicture } from './PanelPicture'
import { TalkingArt } from './TalkingArt'

/** From the lowest device of a row to its wire duct, and the duct itself. */
const DROP = 50
const DUCT = 42
const ROW_GAP = 30
/** How long OTCenter waits for an answer before it says that a device is gone. */
const PATIENCE = 1300

interface Socket {
  x: number
  y: number
  w: number
}
interface Cable {
  at: number
  /** The socket, the slot of the duct, and the way inside the ducts to OTCenter. */
  from: Socket
  slot: { x: number; y: number }
  /** Until here the cable has to be beside the devices it passes. */
  past?: number
  rest: string
}
interface Line {
  id: number
  at: number
  when: number
  /** Seconds without an answer, once it is back. */
  back?: number
}

/**
 * The first screen: devices at one true scale on a DIN rail, each with its own cable to
 * OTCenter. Whoever pulls a cable sees what the program would say.
 */
export function CabinetWall({ children, onTrouble }: { children: ReactNode; onTrouble: (on: boolean) => void }) {
  const w = useWords().wall
  const box = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState(0)
  const [seen, setSeen] = useState(true)
  useMachineClock(seen)

  useLayoutEffect(() => {
    const el = box.current!
    const measure = () => setRoom(el.clientWidth)
    measure()
    const size = new ResizeObserver(measure)
    size.observe(el)
    const sight = new IntersectionObserver(([e]) => setSeen(!!e?.isIntersecting))
    sight.observe(el)
    return () => {
      size.disconnect()
      sight.disconnect()
    }
  }, [])

  const cabinet = useMemo(() => (room ? arrange(room, innerHeight) : undefined), [room])
  const shown = useMemo(() => [...(cabinet?.rows.flat().map((p) => p.at) ?? []), PANEL], [cabinet])

  // What was pulled, what OTCenter knows about it, and what it wrote down
  const [out, setOut] = useState<number[]>([])
  const [lost, setLost] = useState<number[]>([])
  const [lines, setLines] = useState<Line[]>([])
  const timers = useRef(new Map<number, number>())
  const since = useRef(new Map<number, number>())
  const next = useRef(0)
  const write = useCallback((line: Omit<Line, 'id' | 'when'>) => {
    setLines((old) => [{ ...line, id: next.current++, when: Date.now() }, ...old].slice(0, 3))
  }, [])
  const toggle = (at: number) => {
    clearTimeout(timers.current.get(at))
    const pull = !out.includes(at)
    setOut((old) => (pull ? [...old, at] : old.filter((x) => x !== at)))
    timers.current.set(
      at,
      window.setTimeout(
        () => {
          if (pull) {
            since.current.set(at, Date.now())
            setLost((old) => [...old, at])
            write({ at })
          } else if (since.current.has(at)) {
            const back = Math.max(1, Math.round((Date.now() - since.current.get(at)!) / 1000))
            since.current.delete(at)
            setLost((old) => old.filter((x) => x !== at))
            write({ at, back })
          }
        },
        pull ? PATIENCE : 700,
      ),
    )
  }
  useEffect(() => {
    const all = timers.current
    return () => {
      for (const t of all.values()) clearTimeout(t)
    }
  }, [])
  useEffect(() => onTrouble(lost.length > 0), [lost, onTrouble])

  const cables = useCables(box, cabinet)
  const scale = cabinet?.scale ?? 1
  const art = (at: number) => {
    const d = DEVICES[at]!
    const dark = lost.includes(at)
    return (
      <span data-device={at} className="relative block" style={{ width: width(d) * scale, height: height(d) * scale }}>
        <TalkingArt
          art={dark ? d.dark : d.lit}
          signals={d.signals}
          silent={dark}
          shade={cx('stage-device', !dark && 'stage-calm')}
          name={`${w.names[at]}: ${d.maker} ${d.name}`}
          picture={at === PANEL && !dark ? <PanelPicture /> : undefined}
        />
      </span>
    )
  }
  const plate = (at: number, className?: string) => {
    const pulled = out.includes(at)
    const state = lost.includes(at) ? 'offline' : pulled ? 'waiting' : 'ok'
    return (
      <button
        type="button"
        onClick={() => toggle(at)}
        aria-label={(pulled ? w.plug : w.pull)(w.names[at]!)}
        className={cx(
          'site-tag inline-flex h-8 items-center gap-1.5 rounded-[5px] leading-none font-medium whitespace-nowrap',
          room < 330 ? 'px-1 text-[11px]' : room < 800 ? 'px-1.5 text-[11.5px]' : 'px-2 text-[12.5px]',
          state === 'offline' ? 'text-offline' : 'text-ink',
          className,
        )}
      >
        <Mark state={state} size={state === 'ok' ? 11 : 13} />
        {w.names[at]}
      </button>
    )
  }

  return (
    <div ref={box} className="relative">
      <div className="grid items-center gap-x-12 gap-y-9 lg:grid-cols-[minmax(0,1fr)_auto]">
        <div>{children}</div>
        {cabinet && (
          <div className="stage-in relative justify-self-center" style={{ '--i': 2 } as React.CSSProperties}>
            {lost.includes(PANEL) && <span aria-hidden="true" className="site-halo text-offline" />}
            {art(PANEL)}
            {/* The cable comes out in the middle; on a small panel the name ends before it. */}
            <span className="absolute top-full left-0 mt-2.5 max-lg:right-[57%] max-lg:left-auto">
              {plate(PANEL, 'site-tag-loose')}
            </span>
          </div>
        )}
      </div>

      {cabinet?.rows.map((row, r) => (
        <div
          key={row[0]!.at}
          className="relative"
          style={{
            height: cabinet.tall[r]! + DROP + DUCT,
            marginTop: r ? ROW_GAP : 'clamp(40px, 5vh, 64px)',
          }}
        >
          <span
            aria-hidden="true"
            className="din-rail rail-in site-bleed absolute h-4"
            style={{ top: cabinet.tall[r]! / 2 - 8 }}
          />
          {row.map((p, i) => {
            const d = DEVICES[p.at]!
            return (
              <span key={p.at}>
                <span
                  className="stage-in absolute grid place-items-center"
                  style={
                    {
                      left: p.x,
                      width: p.room,
                      top: 0,
                      height: cabinet.tall[r],
                      '--i': 3 + i + r * 3,
                    } as React.CSSProperties
                  }
                >
                  <span className="relative">
                    {lost.includes(p.at) && <span aria-hidden="true" className="site-halo text-offline" />}
                    {art(p.at)}
                  </span>
                </span>
                <span
                  className="absolute z-3 grid place-items-center"
                  style={{ left: p.x - 6, width: p.room + 12, bottom: 0, height: DUCT - 10 }}
                >
                  {plate(p.at)}
                </span>
                <span className="sr-only">{`${d.maker} ${d.name}`}</span>
              </span>
            )
          })}
          <span aria-hidden="true" className="site-duct site-bleed absolute bottom-0 z-2" style={{ height: DUCT }} />
        </div>
      ))}

      <Cables cables={cables} out={out} onToggle={toggle} />
      <Pulses cables={cables} out={out} run={seen} />

      <div className="relative mt-7 grid gap-x-12 gap-y-5 sm:mt-8 lg:grid-cols-[minmax(0,1fr)_minmax(300px,auto)] lg:items-start">
        <div className="flex gap-4">
          <span data-sign="" className="relative z-3 mt-0.5 shrink-0">
            <Sign size={36} />
          </span>
          <div className="min-w-0">
            <p
              role="status"
              className={cx(
                'flex items-center gap-2.5 text-[clamp(20px,1.75vw,26px)] leading-tight font-[620] tracking-[-0.018em] [font-stretch:110%]',
                lost.length > 0 && 'text-offline',
              )}
            >
              {lost.length > 0 && <Mark state="offline" size={20} />}
              {lost.length === 0
                ? w.fine(shown.length)
                : lost.length === 1
                  ? w.lost(w.names[lost[0]!]!)
                  : w.lostMany(lost.length)}
            </p>
            <p className="mt-1.5 max-w-[92ch] text-[15px] leading-snug text-ink-2">
              {lost.length ? w.hintBack : w.hint}
            </p>
          </div>
        </div>
        {lines.length > 0 && <Lines lines={lines} />}
      </div>
    </div>
  )
}

/** What the program would write under "Events". */
function Lines({ lines }: { lines: Line[] }) {
  const w = useWords().wall
  const [now, setNow] = useState(Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [])
  return (
    <ul className="flex flex-col gap-2 max-lg:pl-13">
      {lines.map((l) => {
        const seconds = Math.max(0, Math.round((now - l.when) / 1000))
        return (
          <li key={l.id} className="site-line flex items-baseline gap-2.5 text-sm">
            <Mark state={l.back ? 'ok' : 'offline'} size={13} className="translate-y-[2px]" />
            <span className="min-w-0 flex-1">
              <span className="font-medium">{w.names[l.at]}</span>{' '}
              <span className="text-ink-2">{l.back ? w.back(l.back) : w.gone}</span>
            </span>
            <span className="shrink-0 text-[13px] text-ink-3 tabular-nums">{seconds < 2 ? w.now : w.ago(seconds)}</span>
          </li>
        )
      })}
    </ul>
  )
}

/** Where every cable begins and ends, measured on the drawings themselves. */
function useCables(box: React.RefObject<HTMLDivElement | null>, cabinet: ReturnType<typeof arrange> | undefined) {
  const [cables, setCables] = useState<Cable[]>([])
  const measure = useCallback(() => {
    const el = box.current
    if (!el || !cabinet) return
    /** Offsets are not moved by the animation with which the devices come in. */
    const place = (of: HTMLElement) => {
      let [x, y] = [0, 0]
      for (let at: HTMLElement | null = of; at && at !== el; at = at.offsetParent as HTMLElement | null) {
        x += at.offsetLeft
        y += at.offsetTop
      }
      return { x, y }
    }
    const ducts = [...el.querySelectorAll<HTMLElement>('.site-duct')].map((d) => place(d).y)
    const sign = el.querySelector<HTMLElement>('[data-sign]')
    if (!ducts.length || !sign) return
    const goal = place(sign)
    const inside = (r: number) => ducts[r]! + 24
    // Down from duct to duct along the edge, then into the sign of the program.
    const rest = (r: number, x: number) => {
      const edge = goal.x + 18
      let way = `M${x} ${ducts[r]!}V${inside(r)}`
      for (let i = r; i < ducts.length - 1; i++) way += `H-9V${inside(i + 1)}`
      return `${way}H${edge}V${goal.y}`
    }
    const out: Cable[] = []
    for (const device of el.querySelectorAll<HTMLElement>('[data-device]')) {
      const at = Number(device.dataset.device)
      const row = cabinet.rows.findIndex((x) => x.some((p) => p.at === at))
      const corner = place(device)
      const svg = device.querySelector('svg')
      const port = svg?.querySelector('[data-part="ethernet"]')
      const [w, h] = [device.offsetWidth, device.offsetHeight]
      // Without a socket on the front the cable comes out below.
      let from: Socket = { x: corner.x + w * (at === PANEL ? 0.5 : 0.2), y: corner.y + h - 6, w: 15 }
      if (svg && port) {
        const [all, one] = [svg.getBoundingClientRect(), port.getBoundingClientRect()]
        const share = (v: number, side: number) => v / side
        from = {
          x: corner.x + share(one.left + one.width / 2 - all.left, all.width) * w,
          y: corner.y + share(one.top + one.height * 0.5 - all.top, all.height) * h,
          w: share(one.width, all.width) * w,
        }
      }
      const r = Math.max(row, 0)
      // A little slack, so that no two cables hang alike.
      let x = from.x + [9, -7, 6, 11, 14, -9, 7, -8, 10][at % 9]!
      let past: number | undefined
      if (row < 0) {
        // The panel's cable goes down between two devices.
        const gaps = cabinet.rows[0]!.map((p) => {
          const d = DEVICES[p.at]!
          return p.x + p.room / 2 + (width(d) * cabinet.scale) / 2 + 9
        })
        x = gaps.reduce((a, b) => (Math.abs(b - from.x) < Math.abs(a - from.x) ? b : a))
        past = place(el.querySelector<HTMLElement>('.din-rail')!.parentElement!).y + 4
      }
      out.push({ at, from, slot: { x, y: ducts[r]! + 7 }, past, rest: rest(r, x) })
    }
    setCables(out)
  }, [box, cabinet])
  useLayoutEffect(measure, [measure])
  // The words above change their height with the font and the language.
  useEffect(() => {
    const el = box.current
    if (!el) return
    const seen = new ResizeObserver(measure)
    seen.observe(el)
    return () => seen.disconnect()
  }, [box, measure])
  return cables
}

/** In its socket the cable falls into the duct. Pulled, it hangs over the edge of the duct. */
function shape({ from, slot, past }: Cable, pulled: boolean) {
  const end = pulled ? { x: slot.x + 19, y: slot.y - 20 } : { x: from.x, y: from.y + 9 }
  const drop = Math.max(26, (slot.y - end.y) * 0.45)
  const low = `${slot.x} ${slot.y}`
  // Both shapes have the same two curves, so that one can turn into the other.
  const d = pulled
    ? `M${end.x} ${end.y}C${end.x} ${end.y - 32} ${slot.x} ${slot.y - 56} ${slot.x} ${slot.y - 12}C${low} ${low} ${low}`
    : past
      ? `M${end.x} ${end.y}C${end.x} ${end.y + (past - end.y) * 0.7} ${slot.x} ${past - (past - end.y) * 0.75} ${slot.x} ${past}C${low} ${low} ${low}`
      : `M${end.x} ${end.y}C${end.x} ${end.y + drop} ${slot.x} ${slot.y - drop - 12} ${slot.x} ${slot.y - 12}C${low} ${low} ${low}`
  return { end, d }
}

function Cables({ cables, out, onToggle }: { cables: Cable[]; out: number[]; onToggle: (at: number) => void }) {
  const last = cables[0]
  return (
    <svg aria-hidden="true" className="pointer-events-none absolute inset-0 z-1 size-full overflow-visible">
      {last && <Trunk cables={cables} />}
      {cables.map((c) => {
        const pulled = out.includes(c.at)
        const { end, d } = shape(c, pulled)
        const size = Math.max(9, Math.min(15, c.from.w * 0.66))
        const path = { d, style: { d: `path("${d}")` } as React.CSSProperties }
        return (
          // biome-ignore lint/a11y/noStaticElementInteractions: the name plate of the device is the button for keyboards
          <g key={c.at} className="site-cable" data-pulled={pulled} onClick={() => onToggle(c.at)}>
            <path {...path} className="site-cable-grip" />
            <path {...path} className="site-cable-edge" />
            <path {...path} className="site-cable-coat" />
            <path {...path} className="site-cable-shine" />
            <g
              className="site-plug"
              style={{ transform: `translate(${end.x}px, ${end.y}px) rotate(${pulled ? 180 : 0}deg)` }}
            >
              <rect x={-size / 2 - 7} y={-18} width={size + 14} height={32} fill="transparent" />
              <rect
                x={-size / 2}
                y={-13}
                width={size}
                height={11}
                rx="1.4"
                fill="#c9d1d6"
                stroke="#0b0f12"
                strokeWidth="0.8"
              />
              <path
                d={`M${-size / 2 + 2} -12.2v4.4M0 -12.2v4.4M${size / 2 - 2} -12.2v4.4`}
                stroke="#b88a2c"
                strokeWidth="1.2"
              />
              <path
                d={`M${-size / 2 + 1} -2.4H${size / 2 - 1}L3 7H-3Z`}
                fill="#5c6a73"
                stroke="#0b0f12"
                strokeWidth="0.8"
              />
            </g>
          </g>
        )
      })}
    </svg>
  )
}

/** From the last duct down into the program, and between the ducts on a phone. */
function Trunk({ cables }: { cables: Cable[] }) {
  const ways = [...new Set(cables.map((c) => c.rest.replace(/^M[-\d.]+ [-\d.]+V[-\d.]+/, '')))]
  const longest = ways.sort((a, b) => b.length - a.length)[0]!
  const first = cables.find((c) => c.rest.endsWith(longest))!
  const d = `M${first.slot.x} ${/V([-\d.]+)/.exec(first.rest)![1]}${longest}`
  return (
    <>
      <path d={d} className="site-cable-edge" style={{ strokeWidth: 11 }} />
      <path d={d} className="site-cable-coat" style={{ strokeWidth: 9 }} />
      <path d={d} className="site-cable-shine" />
    </>
  )
}

/** One answer after the other travels to OTCenter. A device without a cable sends none. */
function Pulses({ cables, out, run }: { cables: Cable[]; out: number[]; run: boolean }) {
  const [turn, setTurn] = useState(0)
  useEffect(() => {
    if (!run || still()) return
    const timer = setInterval(() => !document.hidden && setTurn((t) => t + 1), 640)
    return () => clearInterval(timer)
  }, [run])
  const linked = cables.filter((c) => !out.includes(c.at))
  if (!turn || !linked.length) return null
  return (
    <>
      {[0, 1, 2].map((back) => {
        const n = turn - back
        const c = linked[(n * 4) % linked.length]
        if (n < 1 || !c) return null
        const way = `${shape(c, false).d}${c.rest.replace('M', 'L')}`
        return (
          <span
            key={n}
            aria-hidden="true"
            className="site-pulse"
            style={{ offsetPath: `path("${way}")` } as React.CSSProperties}
          />
        )
      })}
    </>
  )
}
