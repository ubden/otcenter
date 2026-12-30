import { type ReactNode, useEffect, useState } from 'react'
import { SPEEDS, useMachine } from '../machine'
import { useWords } from '../words'

const INK = '#33414b'
const BAR = '#2f5169'
const LIQUID = '#7fa3ba'
const GAP = 92
const STATION = 292

/** The belt stands while a bottle is being filled. */
const beltWay = (way: number) => (way < 0.25 ? way * 2 : way < 0.8 ? 0.5 : 0.5 + (way - 0.8) * 2.5)

export type Touch = 'start' | 'stop' | 'clear' | 'slower' | 'faster'

/**
 * What the panel of the filling machine shows. Drawn by us, like every picture on this page.
 * Without `onTouch` it is only looked at.
 */
export function PanelPicture({ onTouch, live = true }: { onTouch?: (what: Touch) => void; live?: boolean }) {
  const w = useWords().panel
  const m = useMachine()
  const on = m.running && m.cover
  const at = beltWay(m.way)
  const flow = live ? { transition: 'all 260ms linear' } : undefined
  const press = (what: Touch) =>
    onTouch && {
      onClick: () => onTouch(what),
      className: 'panel-key',
    }
  return (
    <svg viewBox="0 0 800 480" className="block size-full select-none" fontFamily="Arial, Helvetica, sans-serif">
      <title>{w.picture}</title>
      <rect width="800" height="480" fill="#dfe4e7" />
      <rect width="800" height="50" fill={BAR} />
      <Label x={20} y={33} size={22} fill="#fff" weight={700}>
        {w.title}
      </Label>
      <Clock />

      {/* The tank and what leads out of it */}
      <Label x={96} y={84} size={15} middle>
        {w.tank}
      </Label>
      <Vessel x={36} y={94} w={120} h={150} level={m.tank} flow={flow} />
      <path d="M156 226H206V124H292V150" fill="none" stroke={INK} strokeWidth="7" />
      <path
        d="M156 226H206V124H292V150"
        fill="none"
        stroke={on ? LIQUID : '#b9c2c8'}
        strokeWidth="3.4"
        strokeDasharray={on ? '10 7' : undefined}
        className={on ? 'panel-flow' : undefined}
      />
      <circle cx="206" cy="180" r="19" fill={on ? '#4aa36a' : '#f6f8f9'} stroke={INK} strokeWidth="3" />
      <path d="M197 188L206 169L215 188Z" fill={on ? '#fff' : INK} />
      <Label x={292} y={84} size={15} middle>
        {w.filler}
      </Label>
      <Vessel x={240} y={94} w={104} h={92} level={m.filler} flow={flow} />
      <path d="M282 186h20v18l-5 8h-10l-5-8z" fill={INK} />
      {at === 0.5 && on && <rect x="289.5" y="212" width="5" height="56" fill={LIQUID} />}

      {/* The belt with the bottles */}
      <g clipPath="url(#belt)">
        {Array.from({ length: 7 }, (_, i) => m.count - 3 + i).map((n) => {
          const gone = m.count + at - 0.5 - n
          const full = gone > 0.02 ? 1 : gone < -0.02 ? 0 : Math.max(0, Math.min(1, (m.way - 0.25) / 0.5))
          return (
            <g key={n} style={{ transform: `translateX(${STATION + gone * GAP}px)`, ...flow }}>
              <path
                d="M-7 250h14v14c0 7 11 9 11 22v48a5 5 0 0 1-5 5h-26a5 5 0 0 1-5-5v-48c0-13 11-15 11-22z"
                fill="#f6f8f9"
                stroke={INK}
                strokeWidth="2.6"
              />
              <rect
                x="-15"
                y="284"
                width="30"
                height="52"
                fill={LIQUID}
                style={{ transformOrigin: '0 336px', transform: `scaleY(${full})`, ...flow }}
              />
            </g>
          )
        })}
      </g>
      <clipPath id="belt">
        <rect x="24" y="240" width="456" height="120" />
      </clipPath>
      <rect x="24" y="342" width="456" height="16" rx="8" fill="#8e9aa2" stroke={INK} strokeWidth="2.6" />
      {[40, 122, 204, 286, 368, 464].map((x) => (
        <circle key={x} cx={x} cy="350" r="5" fill={INK} />
      ))}

      {/* What the machine is doing */}
      <rect
        x="510"
        y="70"
        width="268"
        height="58"
        rx="4"
        fill={on ? '#cfe7d6' : '#f0d9d4'}
        stroke={INK}
        strokeWidth="2"
      />
      <circle cx="538" cy="99" r="9" fill={on ? '#2f9a55' : '#c0392b'} />
      <Label x={560} y={106} size={21} weight={700}>
        {on ? w.runs : m.cover ? w.stands : w.open}
      </Label>
      <Label x={510} y={158} size={15}>
        {w.speed}
      </Label>
      <Key x={510} y={166} w={58} h={58} off={m.speed <= SPEEDS.least} {...press('slower')}>
        −
      </Key>
      <rect x="576" y="166" width="136" height="58" fill="#fff" stroke={INK} strokeWidth="2" />
      <Label x={644} y={206} size={32} weight={700} middle>
        {m.speed}
      </Label>
      <Key x={720} y={166} w={58} h={58} off={m.speed >= SPEEDS.most} {...press('faster')}>
        +
      </Key>
      <Label x={510} y={256} size={15}>
        {w.count}
      </Label>
      <rect x="510" y="264" width="268" height="58" fill="#1e2a31" />
      <Label x={764} y={305} size={34} weight={700} fill="#9fe3b4" end>
        {String(m.count).padStart(6, '0')}
      </Label>

      <Key x={24} y={390} w={244} h={70} tone="#2f8a50" {...press('start')}>
        {w.start}
      </Key>
      <Key x={278} y={390} w={244} h={70} tone="#b23a2c" {...press('stop')}>
        {w.stop}
      </Key>
      <Key x={532} y={390} w={246} h={70} {...press('clear')}>
        {w.clear}
      </Key>
    </svg>
  )
}

function Label({
  x,
  y,
  size,
  weight = 400,
  fill = INK,
  middle,
  end,
  children,
}: {
  x: number
  y: number
  size: number
  weight?: number
  fill?: string
  middle?: boolean
  end?: boolean
  children: ReactNode
}) {
  return (
    <text
      x={x}
      y={y}
      fontSize={size}
      fontWeight={weight}
      fill={fill}
      textAnchor={middle ? 'middle' : end ? 'end' : undefined}
    >
      {children}
    </text>
  )
}

function Vessel({
  x,
  y,
  w,
  h,
  level,
  flow,
}: {
  x: number
  y: number
  w: number
  h: number
  level: number
  flow?: React.CSSProperties
}) {
  return (
    <>
      <rect x={x} y={y} width={w} height={h} rx="8" fill="#f6f8f9" stroke={INK} strokeWidth="3" />
      <rect
        x={x + 4}
        y={y + 4}
        width={w - 8}
        height={h - 8}
        rx="5"
        fill={LIQUID}
        style={{ transformOrigin: `0 ${y + h - 4}px`, transform: `scaleY(${level})`, ...flow }}
      />
      <Label x={x + w / 2} y={y + h / 2 + 8} size={22} weight={700} middle>
        {useWords().panel.percent(Math.round(level * 100))}
      </Label>
    </>
  )
}

function Key({
  x,
  y,
  w,
  h,
  tone,
  off,
  children,
  ...touch
}: {
  x: number
  y: number
  w: number
  h: number
  tone?: string
  off?: boolean
  children: ReactNode
  onClick?: () => void
  className?: string
}) {
  return (
    // A picture of a touch screen; the same keys stand beside it as buttons.
    <g {...touch} opacity={off ? 0.45 : 1}>
      <rect x={x} y={y} width={w} height={h} rx="4" fill={tone ?? '#c3cad0'} stroke={INK} strokeWidth="2" />
      <path d={`M${x + 3} ${y + 3}h${w - 6}`} stroke="#fff" strokeOpacity="0.45" strokeWidth="2.4" />
      <Label x={x + w / 2} y={y + h / 2 + 8} size={w > 80 ? 22 : 30} weight={700} fill={tone ? '#fff' : INK} middle>
        {children}
      </Label>
    </g>
  )
}

function Clock() {
  const [now, setNow] = useState(() => new Date())
  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 10_000)
    return () => clearInterval(timer)
  }, [])
  return (
    <Label x={780} y={33} size={20} fill="#fff" end>
      {now.toLocaleTimeString('tr-TR', { hour: '2-digit', minute: '2-digit' })}
    </Label>
  )
}
