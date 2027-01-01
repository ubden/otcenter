import { ArrowRight, Maximize2, Search, X } from 'lucide-react'
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from 'react'
import floor from '../../../../crates/otc-server/assets/demo-plan.svg'
import { named } from '../../api/names'
import type { VendorFile } from '../../api/types'
import { MARGIN } from '../../drawings'
import type { asked as Asked } from '../../pages/library/search'
import type { Lang } from '../../prefs'
import { libraryLink } from '../address'
import { cx, LIBRARY, SMALL } from '../ui'
import { useLang, useWords } from '../words'
import { Art, type Piece, piece, Section, useRoom } from './parts'

const SHELF = [
  'siemens.s7-1200.cpu-1214c',
  'rockwell.compactlogix-5380.l320er',
  'mitsubishi.iq-f.fx5u-32m',
  'schneider.m241.tm241ce24t',
  'weintek.ie.mt8071ie',
  'espressif.esp32.devkitc-v4',
  'raspberry-pi.pi-5.pi-5',
  'shelly.pro.4pm',
].map(piece)
/** Free places on the plan for devices that are pressed and not dragged. */
const SPOTS = [
  [0.62, 0.24],
  [0.2, 0.76],
  [0.6, 0.76],
  [0.33, 0.24],
  [0.88, 0.76],
  [0.44, 0.75],
  [0.7, 0.5],
  [0.08, 0.5],
  [0.9, 0.24],
  [0.3, 0.52],
] as const
const FOUND = 8

interface Placed {
  key: number
  what: Piece
  /** Its middle, as shares of the plan. */
  x: number
  y: number
}

/** What stands on the plan keeps both names, for the visitor may change the language. */
const spoken = (x: Piece, lang: Lang): Piece => ({
  ...x,
  maker: (lang === 'en' && x.maker_en) || x.maker,
  model: named(x.model, lang),
})

const inside = (v: number) => Math.max(0.02, Math.min(0.98, v))

/** A small plan to play with: whatever is taken from the shelf stands on it as its own drawing. */
export function PlanScene() {
  const w = useWords().plan
  const lang = useLang()
  const floorBox = useRef<HTMLDivElement>(null)
  const room = useRoom(floorBox)
  const scale = room / (room < 600 ? 1150 : 1750)
  const [placed, setPlaced] = useState<Placed[]>(() => [
    { key: 0, what: piece('siemens.s7-1500.cpu-1516-3'), x: 0.42, y: 0.4 },
    { key: 1, what: piece('siemens.comfort.tp900'), x: 0.185, y: 0.36 },
  ])
  const [chosen, setChosen] = useState<number>()
  const [ghost, setGhost] = useState<{ what: Piece; x: number; y: number }>()
  const next = useRef(2)

  const put = (what: Piece, x?: number, y?: number) => {
    const taken = (sx: number, sy: number) => placed.some((p) => Math.hypot(p.x - sx, (p.y - sy) * 0.6) < 0.09)
    const [sx, sy] = SPOTS.find(([a, b]) => !taken(a, b)) ?? [Math.random() * 0.8 + 0.1, Math.random() * 0.8 + 0.1]
    const key = next.current++
    setPlaced((old) => [...old, { key, what, x: x ?? sx, y: y ?? sy }])
    setChosen(key)
    // On a phone the shelf is below the plan: whoever presses there wants to see what happens.
    if (x === undefined) floorBox.current?.scrollIntoView({ block: 'nearest' })
  }
  const move = (key: number, change: (p: Placed) => [number, number]) =>
    setPlaced((old) =>
      old.map((p) => {
        if (p.key !== key) return p
        const [x, y] = change(p)
        return { ...p, x: inside(x), y: inside(y) }
      }),
    )
  const remove = (key: number, byKeyboard: boolean) => {
    setPlaced((old) => old.filter((p) => p.key !== key))
    setChosen(undefined)
    // What had the focus is gone with the device.
    if (byKeyboard)
      requestAnimationFrame(() => (floorBox.current?.querySelector('button') ?? floorBox.current)?.focus())
  }

  /** From the shelf: a press puts it on a free place, a pull carries it to where it is let go. */
  const take = (what: Piece) => (e: PointerEvent<HTMLButtonElement>) => {
    if (e.pointerType === 'touch' || e.button) return
    const start = { x: e.clientX, y: e.clientY }
    let pulled = false
    const follow = (m: globalThis.PointerEvent) => {
      if (!pulled && Math.hypot(m.clientX - start.x, m.clientY - start.y) < 6) return
      pulled = true
      setGhost({ what, x: m.clientX, y: m.clientY })
    }
    const drop = (m: globalThis.PointerEvent) => {
      removeEventListener('pointermove', follow)
      removeEventListener('pointerup', drop)
      removeEventListener('pointercancel', drop)
      setGhost(undefined)
      const box = floorBox.current!.getBoundingClientRect()
      const [x, y] = [(m.clientX - box.left) / box.width, (m.clientY - box.top) / box.height]
      if (!pulled || m.type === 'pointercancel') return
      dragged.current = true
      setTimeout(() => {
        dragged.current = false
      })
      if (x > 0 && x < 1 && y > 0 && y < 1) put(what, x, y)
    }
    addEventListener('pointermove', follow)
    addEventListener('pointerup', drop)
    addEventListener('pointercancel', drop)
  }
  const dragged = useRef(false)

  const carry = (p: Placed) => (e: PointerEvent<HTMLButtonElement>) => {
    if (e.button) return
    setChosen(p.key)
    const box = floorBox.current!.getBoundingClientRect()
    const off = { x: e.clientX - box.left - p.x * box.width, y: e.clientY - box.top - p.y * box.height }
    const el = e.currentTarget
    el.setPointerCapture(e.pointerId)
    const follow = (m: globalThis.PointerEvent) =>
      move(p.key, () => [(m.clientX - box.left - off.x) / box.width, (m.clientY - box.top - off.y) / box.height])
    el.addEventListener('pointermove', follow)
    el.addEventListener('lostpointercapture', () => el.removeEventListener('pointermove', follow), { once: true })
  }
  const keys = (p: Placed) => (e: KeyboardEvent) => {
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]
    if (by) move(p.key, (q) => [q.x + by[0]! * 0.012, q.y + by[1]! * 0.02])
    else if (e.key === 'Delete' || e.key === 'Backspace') remove(p.key, true)
    else return
    e.preventDefault()
  }

  const shown = placed.map((p) => ({ ...p, what: spoken(p.what, lang) }))
  const last = shown.find((p) => p.key === chosen)
  return (
    <Section title={w.title} lead={w.lead}>
      <div className="mt-12 grid gap-x-10 gap-y-8 sm:mt-16 lg:grid-cols-[minmax(0,1fr)_340px] xl:grid-cols-[minmax(0,1fr)_400px]">
        <div className="min-w-0">
          {/* biome-ignore lint/a11y/useSemanticElements: a plan is no part of a form */}
          <div
            ref={floorBox}
            role="group"
            aria-label={w.floor}
            tabIndex={-1}
            className="relative aspect-[16/9] rounded-2xl bg-panel max-sm:aspect-[4/3]"
          >
            <img
              src={floor}
              alt=""
              draggable={false}
              className="plan-image pointer-events-none absolute inset-0 size-full object-cover object-left p-[1.4%]"
            />
            {room > 0 &&
              shown.map((p) => (
                <button
                  key={p.key}
                  type="button"
                  aria-label={`${p.what.model.name}. ${w.move}`}
                  onPointerDown={carry(p)}
                  onKeyDown={keys(p)}
                  onFocus={() => setChosen(p.key)}
                  className={cx(
                    'site-placed absolute touch-none rounded-[3px]',
                    chosen === p.key && 'outline-2 outline-offset-3 outline-accent',
                  )}
                  style={{ left: `${p.x * 100}%`, top: `${p.y * 100}%`, zIndex: chosen === p.key ? 3 : 1 }}
                >
                  <Art model={p.what.model} scale={scale} />
                  <span className="site-placed-name">{p.what.model.name}</span>
                </button>
              ))}
          </div>
          <div className="mt-4 flex min-h-10 flex-wrap items-center gap-x-4 gap-y-2" aria-live="polite">
            {last ? (
              <>
                <p className="min-w-0 flex-1 basis-60">
                  <span className="font-semibold">{last.what.model.name}</span>{' '}
                  <span className="text-ink-2">
                    {last.what.maker}, {w.size(last.what.model.size.width, last.what.model.size.height)}
                    {last.what.model.order_code && (
                      <span className="ml-2.5 font-mono text-[13px] text-ink-3">{last.what.model.order_code}</span>
                    )}
                  </span>
                  <span className="block text-[13px] text-ink-3 max-sm:hidden">{w.move}</span>
                </p>
                <button type="button" className={SMALL} onClick={(e) => remove(last.key, !e.detail)}>
                  {w.remove}
                </button>
              </>
            ) : (
              <p className="flex-1 text-ink-2">
                <span className="pointer-coarse:hidden">{w.first}</span>
                <span className="hidden pointer-coarse:inline">{w.firstTouch}</span>
              </p>
            )}
          </div>
        </div>
        <Shelf onTake={take} onPut={(what) => !dragged.current && put(what)} />
      </div>
      {ghost && (
        <span className="plan-ghost -translate-1/2" style={{ left: ghost.x, top: ghost.y }}>
          <Art model={spoken(ghost.what, lang).model} scale={scale} />
        </span>
      )}
    </Section>
  )
}

/** Fetched when somebody begins to type, not before. */
interface Known {
  vendors: VendorFile[]
  asked: typeof Asked
}
async function openLibrary(): Promise<Known> {
  const [{ loadLibrary }, { asked }] = await Promise.all([import('../library'), import('../../pages/library/search')])
  return { vendors: await loadLibrary(), asked }
}

function Shelf({
  onTake,
  onPut,
}: {
  onTake: (what: Piece) => (e: PointerEvent<HTMLButtonElement>) => void
  onPut: (what: Piece) => void
}) {
  const w = useWords().plan
  const lang = useLang()
  const box = useRef<HTMLDivElement>(null)
  const field = useRef<HTMLInputElement>(null)
  const room = useRoom(box)
  const [q, setQ] = useState('')
  const [known, setKnown] = useState<Known | 'loading' | 'failed'>()
  useEffect(() => {
    if (!q || (known && known !== 'failed')) return
    setKnown('loading')
    openLibrary().then(setKnown, () => setKnown('failed'))
  }, [q])

  const ready = typeof known === 'object' ? known : undefined
  const hits =
    q.trim() && ready
      ? ready.vendors.flatMap((v) =>
          v.families.flatMap((f) =>
            f.models
              .filter((model) =>
                ready.asked(q)({ vendor: named(v.vendor, lang), family: named(f, lang), model: named(model, lang) }),
              )
              .map((model): Piece => ({ maker: v.vendor.name, maker_en: v.vendor.name_en, family: f.name, model })),
          ),
        )
      : undefined
  const list = hits ? hits.slice(0, FOUND) : SHELF

  // Boards of the shelf, filled from left to right at one scale
  const scale = Math.min(0.62, (room - 12) / Math.max(1, ...list.map((x) => x.model.size.width + 2 * MARGIN)))
  const rows: Piece[][] = [[]]
  const wide = (x: Piece) => Math.max(104, (x.model.size.width + 2 * MARGIN) * scale + 12)
  let used = 0
  for (const x of list) {
    if (used && used + wide(x) > room) {
      rows.push([])
      used = 0
    }
    rows.at(-1)!.push(x)
    used += wide(x)
  }

  return (
    <div className="min-w-0">
      <label className="relative block">
        <span className="sr-only">{w.search}</span>
        <Search size={17} className="absolute top-1/2 left-4 -translate-y-1/2 text-ink-3" />
        <input
          ref={field}
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={w.search}
          autoComplete="off"
          spellCheck={false}
          className="h-12 w-full rounded-full border border-line-strong bg-panel pr-11 pl-11 text-[15px] placeholder:text-ink-3 [&::-webkit-search-cancel-button]:hidden"
        />
        {q && (
          <button
            type="button"
            aria-label={w.clearSearch}
            onClick={() => {
              setQ('')
              field.current?.focus()
            }}
            className="absolute top-1/2 right-2 grid size-8 -translate-y-1/2 place-items-center rounded-full text-ink-3 hover:bg-ink/8 hover:text-ink"
          >
            <X size={16} />
          </button>
        )}
      </label>
      <p role="status" className="mt-2 min-h-5 px-4 text-[13px] text-ink-3">
        {q && known === 'loading'
          ? w.loading
          : q && known === 'failed'
            ? w.failed
            : hits
              ? hits.length
                ? w.found(hits.length)
                : w.none
              : w.searchHint}
      </p>
      {/* biome-ignore lint/a11y/useSemanticElements: a shelf is no part of a form */}
      <div ref={box} role="group" aria-label={w.shelf} className="mt-3">
        {room > 0 &&
          rows.map((row) => {
            const art = Math.ceil(Math.max(0, ...row.map((x) => x.model.size.height + MARGIN)) * scale) + 10
            return (
              <ul
                key={row[0]?.model.id ?? 'none'}
                className="shelf flex justify-around"
                style={{ '--art': `${art}px`, height: art + 66 } as React.CSSProperties}
              >
                {row.map((x) => (
                  <li key={x.model.id}>
                    <button
                      type="button"
                      aria-label={w.put(named(x.model, lang).name)}
                      onPointerDown={onTake(x)}
                      onClick={() => onPut(x)}
                      className="shelf-item flex cursor-grab flex-col items-center rounded-lg"
                      style={{ width: wide(x), height: art + 46 }}
                    >
                      <span className="flex flex-1 items-end">
                        <span className="shelf-device" style={{ marginBottom: -(MARGIN - 1) * scale }}>
                          <Art model={named(x.model, lang)} scale={scale} />
                        </span>
                      </span>
                      <span className="grid h-11.5 place-items-center px-1.5 text-center text-[12.5px] leading-tight font-medium text-ink-2">
                        <span className="line-clamp-2">{named(x.model, lang).name}</span>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )
          })}
      </div>
      <p className="mt-2 flex flex-wrap gap-x-6 gap-y-2">
        <a href={LIBRARY} className="inline-flex items-center gap-1.5 font-medium text-accent hover:underline">
          {w.toLibrary}
          <ArrowRight size={16} />
        </a>
        <a
          href={libraryLink({ model: 'siemens.s7-300.cpu-315-2-pn-dp', incele: 'front' })}
          className="inline-flex items-center gap-1.5 font-medium text-accent hover:underline"
        >
          {w.closer}
          <Maximize2 size={15} />
        </a>
      </p>
    </div>
  )
}
