import { ArrowRight } from 'lucide-react'
import { type PointerEvent, useEffect, useMemo, useRef, useState } from 'react'
import { inLanguage } from '../../api/names'
import type { Model, VendorFile } from '../../api/types'
import { MARGIN } from '../../drawings'
import { usePrefs } from '../../prefs'
import { libraryLink } from '../address'
import makers from '../data/makers.json'
import { loadMaker } from '../library'
import { MAKER_LOGOS } from '../logos'
import { useLang, useWords } from '../words'
import { paint } from './paint'
import { Art, Section, useRoom, useSeen } from './parts'
import { type Outline, ownColour, scaleFor, skyline } from './skyline'

interface Maker {
  id: string
  name: string
  families: number[][]
}
const count = (m: Maker) => m.families.reduce((sum, f) => sum + f.length / 2, 0)
const ALL = (makers as Maker[]).reduce((sum, m) => sum + count(m), 0)
/** Whoever has fewer models shares a row with others. */
const OWN_ROW = 30
const LARGE = (makers as Maker[]).filter((m) => count(m) >= OWN_ROW)
const SMALL = (makers as Maker[]).filter((m) => count(m) < OWN_ROW)

/** Every model of the library as an outline at one scale: whoever points at one sees the device. */
export function MakersScene() {
  const w = useWords().makers
  return (
    <Section title={w.title(ALL)} lead={w.lead} id="ureticiler">
      <ul className="mt-14 border-t border-line-strong sm:mt-20">
        {LARGE.map((m) => (
          <li key={m.id} className="border-b border-line">
            <Large maker={m} />
          </li>
        ))}
      </ul>
      <ul className="flex flex-wrap gap-x-8 gap-y-7 pt-9 sm:gap-x-10 sm:gap-y-9">
        {SMALL.map((m) => (
          <li key={m.id}>
            <Small maker={m} />
          </li>
        ))}
      </ul>
      <a
        href={libraryLink()}
        className="mt-12 inline-flex items-center gap-2 text-[17px] font-medium text-accent hover:underline"
      >
        {w.all}
        <ArrowRight size={18} />
      </a>
    </Section>
  )
}

function useOwnColour(maker: string) {
  // Subscribes to the choice; what the system wants is read from the page.
  usePrefs((s) => s.theme)
  return ownColour(maker, document.documentElement.dataset.theme === 'dark')
}

function Large({ maker }: { maker: Maker }) {
  const w = useWords().makers
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  return (
    <div
      className="site-maker grid gap-x-8 gap-y-4 py-6 sm:py-7 md:grid-cols-[230px_minmax(0,1fr)]"
      style={{ '--own': useOwnColour(maker.id) } as React.CSSProperties}
    >
      <a
        href={libraryLink({ marka: maker.id })}
        aria-label={w.open(maker.name)}
        className="flex flex-col items-start gap-2 self-start rounded-lg"
      >
        <Sign maker={maker} size={30} />
        <span className="text-sm text-ink-2">{w.count(count(maker), maker.families.length)}</span>
      </a>
      <div ref={box} className="min-w-0">
        {room > 0 && <Skyline maker={maker} room={room} />}
      </div>
    </div>
  )
}

function Small({ maker }: { maker: Maker }) {
  const w = useWords().makers
  const other = maker.id === 'generic'
  return (
    <div
      className="site-maker flex h-full flex-col items-start justify-end gap-2.5"
      style={{ '--own': useOwnColour(maker.id) } as React.CSSProperties}
    >
      <Skyline maker={maker} room={300} />
      <a
        href={libraryLink({ marka: maker.id })}
        aria-label={other ? w.openOther : w.open(maker.name)}
        className="flex flex-col items-start gap-0.5 rounded-lg"
      >
        {other ? <span className="font-semibold">{w.other}</span> : <Sign maker={maker} size={19} small />}
        <span className="text-[13px] text-ink-3">{w.count(count(maker), maker.families.length)}</span>
      </a>
    </div>
  )
}

/** Marks that are the written name: where they are in their square, and how high a line of type makes them. */
const WORDS: Record<string, { box: string; high: number }> = {
  siemens: { box: '0 10 24 4', high: 0.58 },
  abb: { box: '0 7.4 24 9.2', high: 0.68 },
  ikea: { box: '0 7.2 24 9.6', high: 0.82 },
}

/** The mark of the maker, or its name in our own type when there is none. */
function Sign({ maker, size, small }: { maker: Maker; size: number; small?: boolean }) {
  const logo = MAKER_LOGOS[maker.id]
  const name = maker.name.replace(/ \(.*\)/, '')
  const word = WORDS[maker.id]
  if (logo && word)
    return (
      <span className="flex items-center" style={{ height: small ? size + 4 : size }}>
        <svg viewBox={word.box} height={size * word.high} aria-hidden="true" className="site-mark site-word shrink-0">
          <path d={logo.path} fill="currentColor" />
        </svg>
      </span>
    )
  return (
    <span className="flex items-center gap-2.5">
      {logo && (
        <svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true" className="site-mark shrink-0">
          <path d={logo.path} fill="currentColor" />
        </svg>
      )}
      <span className={small ? 'font-semibold' : 'text-[19px] leading-tight font-semibold tracking-[-0.015em]'}>
        {name}
      </span>
    </span>
  )
}

function Skyline({ maker, room }: { maker: Maker; room: number }) {
  const city = useMemo(() => skyline(maker.families, room, scaleFor(innerWidth)), [maker, room])
  const box = useRef<HTMLSpanElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const near = useSeen(box, '300px 0px')
  // Once near, always near: nobody wants to see the devices leave again.
  const [met, setMet] = useState(false)
  if (near && !met) setMet(true)
  const [whole, setWhole] = useState<VendorFile>()
  const lang = useLang()
  const file = useMemo(() => whole && inLanguage(whole, lang), [whole, lang])
  useEffect(() => {
    if (met) loadMaker(maker.id).then(setWhole, () => undefined)
  }, [met, maker.id])
  usePrefs((s) => s.theme)
  const dark = document.documentElement.dataset.theme === 'dark'
  useEffect(() => {
    const el = canvas.current
    if (el) return paint(el, city, file)
    // The outlines have the colour of the theme.
  }, [city, file, dark])

  const [at, setAt] = useState<Outline>()
  const find = (e: PointerEvent) => {
    if (e.pointerType === 'touch') return
    const r = e.currentTarget.getBoundingClientRect()
    const [x, y] = [e.clientX - r.left, e.clientY - r.top]
    // The nearest one: small outlines are hard to hit
    let best: Outline | undefined
    let near = 14
    for (const o of city.outlines) {
      const d = Math.hypot(Math.max(o.x - x, 0, x - o.x - o.w), Math.max(o.y - y, 0, y - o.y - o.h))
      if (d < near) {
        near = d
        best = o
      }
    }
    setAt(best)
  }
  const model = at && file?.families[at.family]?.models[at.model]
  return (
    // The name of the maker is the link; this is a second way for a mouse.
    <span
      ref={box}
      aria-hidden="true"
      className="site-city relative block"
      style={{ width: city.width, height: city.height + 2 }}
      onPointerMove={find}
      onPointerLeave={() => setAt(undefined)}
      onClick={() => model && location.assign(libraryLink({ marka: maker.id, model: model.id }))}
    >
      <svg aria-hidden="true" width={city.width} height={city.height + 2} className="absolute inset-0 block">
        <path d={city.lines.map((y) => `M0 ${y + 0.75}H${city.width}`).join('')} className="site-ground" />
      </svg>
      <canvas ref={canvas} className="relative block" style={{ width: city.width, height: city.height + 2 }} />
      {at && (
        <span
          className="site-pick absolute"
          style={{ left: at.x - 3, top: at.y - 3, width: at.w + 6, height: at.h + 6 }}
        />
      )}
      {at && model && <Shown model={model} at={at} />}
    </span>
  )
}

const CARD = { w: 236, art: 150 }
function Shown({ model, at }: { model: Model; at: Outline }) {
  const w = useWords().plan
  const card = useRef<HTMLSpanElement>(null)
  const [shift, setShift] = useState({ x: 0, below: false })
  // Stays inside the page
  useEffect(() => {
    const home = card.current?.parentElement?.getBoundingClientRect()
    if (!home) return
    const middle = home.left + at.x + at.w / 2
    const half = CARD.w / 2 + 12
    setShift({
      x: Math.max(half, Math.min(document.documentElement.clientWidth - half, middle)) - middle,
      below: home.top + at.y < CARD.art + 110,
    })
  }, [at])
  const scale = Math.min(
    1.1,
    (CARD.w - 36) / (model.size.width + 2 * MARGIN),
    CARD.art / (model.size.height + 2 * MARGIN),
  )
  return (
    <span
      ref={card}
      aria-hidden="true"
      className="pointer-events-none absolute z-20 flex flex-col items-center rounded-2xl border border-line bg-panel px-4.5 pt-5 pb-4 text-center shadow-pop"
      style={{
        width: CARD.w,
        left: at.x + at.w / 2 + shift.x,
        ...(shift.below ? { top: at.y + at.h + 12 } : { top: at.y - 12, translate: '0 -100%' }),
        marginLeft: -CARD.w / 2,
      }}
    >
      <Art model={model} scale={scale} className="site-lift" />
      <span className="mt-3 leading-tight font-semibold">{model.name}</span>
      <span className="mt-1 text-[13px] text-ink-2">{w.size(model.size.width, model.size.height)}</span>
    </span>
  )
}
