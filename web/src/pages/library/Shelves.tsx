import { Check } from 'lucide-react'
import { type KeyboardEvent, memo, startTransition, useEffect, useMemo, useRef, useState } from 'react'
import type { Entry } from '../../api/queries'
import { MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { scrollerOf, useWidth } from '../../ui/scroll'

/** Room on the front edge of the shelf for a name, and for a name with its order code. */
const LABEL = 108
const LABEL_CODE = 156
const EDGE = 48
const GAP = 30
const HEADROOM = 16
/** Shelves this far outside the view are filled already. */
const AHEAD = 700

interface Props {
  families: Entry[][]
  /** Pixels per millimetre, the same on every shelf: a small device looks small beside a large one. */
  scale: number
  marked: string[]
  /** Several models may be marked, so each of them shows a tick. */
  many?: boolean
  /** The model that is on its way to the stage. */
  moving?: string
  /** Puts the order code on the label, for whoever searched for one. */
  codes?: boolean
  onPick: (e: Entry) => void
}

const itemWidth = (e: Entry, scale: number, codes?: boolean) =>
  Math.max(codes && e.model.order_code ? LABEL_CODE : LABEL, Math.ceil((e.model.size.width + 2 * MARGIN) * scale) + 20)

/** All models at one scale on shelves, a family to each. Only the shelves near the view are filled. */
export function Shelves({ families, scale: wanted, marked, many, moving, codes, onPick }: Props) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const width = useWidth(box)
  const [near, setNear] = useState<ReadonlySet<string>>(new Set())
  // On a phone the widest panel still has to fit.
  const widest = useMemo(() => Math.max(1, ...families.flat().map((e) => e.model.size.width + 2 * MARGIN)), [families])
  const scale = Math.min(wanted, (width - 24) / widest)

  useEffect(() => {
    const el = box.current
    if (!el || !width) return
    const seen = new IntersectionObserver(
      (list) =>
        // Filling a shelf may wait for the scrolling.
        startTransition(() =>
          setNear((old) => {
            const now = new Set(old)
            for (const { target, isIntersecting } of list) {
              const id = (target as HTMLElement).dataset.family ?? ''
              if (isIntersecting) now.add(id)
              // A shelf someone stands at with the keyboard stays.
              else if (!target.contains(document.activeElement)) now.delete(id)
            }
            return now
          }),
        ),
      { root: scrollerOf(el), rootMargin: `${AHEAD}px 0px` },
    )
    for (const shelf of el.querySelectorAll('[data-family]')) seen.observe(shelf)
    return () => seen.disconnect()
  }, [families, width])

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the arrow keys only move between the buttons inside
    <div ref={box} onKeyDown={walk}>
      {width > 0 &&
        families.map((list, i) => {
          const { vendor, family } = list[0]!
          const first = families[i - 1]?.[0]?.vendor.id !== vendor.id
          return (
            <section key={family.id} data-family={family.id} className="scroll-mt-20">
              {first && (
                <h2 className={cx('px-5 text-[26px] leading-tight font-[620] sm:px-8', i ? 'pt-16 pb-7' : 'pb-7')}>
                  {vendor.name}
                </h2>
              )}
              <Shelf
                list={list}
                scale={scale}
                width={width}
                filled={near.has(family.id)}
                // Only what concerns this shelf, so that the others stay as they are.
                marked={list
                  .filter((e) => marked.includes(e.model.id))
                  .map((e) => e.model.id)
                  .join()}
                many={many}
                moving={list.some((e) => e.model.id === moving) ? moving : undefined}
                codes={codes}
                onPick={onPick}
              />
            </section>
          )
        })}
      <p className="sr-only">{t('shelf_keys')}</p>
    </div>
  )
}

const Shelf = memo(function Shelf({
  list,
  scale,
  width,
  filled,
  marked,
  many,
  moving,
  codes,
  onPick,
}: Omit<Props, 'families' | 'marked'> & { list: Entry[]; width: number; filled: boolean; marked: string }) {
  const { t, text } = useI18n()
  const [at, setAt] = useState(0)
  const { family } = list[0]!
  // Phones have less room at both ends of the shelf, see the padding of the list.
  const room = width - 24
  const rows = useMemo(() => {
    const out: Entry[][] = [[]]
    let x = 0
    for (const e of list) {
      const w = Math.min(itemWidth(e, scale, codes), room)
      if (x && x + w > room) {
        out.push([])
        x = 0
      }
      out.at(-1)?.push(e)
      x += w
    }
    return out.map((row) => ({
      row,
      art: Math.ceil(Math.max(...row.map((e) => e.model.size.height + MARGIN)) * scale) + HEADROOM,
    }))
  }, [list, scale, room, codes])
  const chosen = marked.split(',')

  return (
    <>
      <header className="flex flex-wrap items-baseline gap-x-3 px-5 sm:px-8">
        <h3 className="text-[15px] font-semibold">{family.name}</h3>
        <span className="text-[13px] text-ink-3">
          {t('lib_count', { n: list.length })}
          {family.lifecycle !== 'active' && ` · ${t(`l_${family.lifecycle}`)}`}
        </span>
        <p className="w-full max-w-[84ch] text-[13px] text-ink-2">{text(family.summary)}</p>
      </header>
      {rows.map(({ row, art }) => (
        <ul
          key={row[0]?.model.id}
          className="shelf flex px-3"
          style={{ height: art + EDGE + GAP, '--art': `${art}px` } as React.CSSProperties}
        >
          {filled &&
            row.map((e) => (
              <Item
                key={e.model.id}
                e={e}
                width={Math.min(itemWidth(e, scale, codes), room)}
                art={art}
                scale={scale}
                on={chosen.includes(e.model.id)}
                many={many}
                moving={moving === e.model.id}
                codes={codes}
                reachable={e === (list[at] ?? list[0])}
                onFocus={() => setAt(list.indexOf(e))}
                onPick={onPick}
              />
            ))}
        </ul>
      ))}
    </>
  )
})

interface ItemProps {
  e: Entry
  width: number
  art: number
  scale: number
  on: boolean
  many?: boolean
  moving: boolean
  codes?: boolean
  /** The one model of the shelf that the tab key stops at. */
  reachable: boolean
  onFocus: () => void
  onPick: (e: Entry) => void
}

function Item({ e, width, art, scale, on, many, moving, codes, reachable, onFocus, onPick }: ItemProps) {
  const { id, name, order_code } = e.model
  return (
    <li style={{ width }}>
      <button
        type="button"
        data-model={id}
        tabIndex={reachable ? 0 : -1}
        aria-pressed={on}
        title={name}
        onFocus={onFocus}
        onClick={() => onPick(e)}
        className="shelf-item flex w-full flex-col items-center rounded-xl focus-visible:-outline-offset-2"
        style={{ height: art + EDGE }}
      >
        <span className="flex w-full flex-1 items-end justify-center">
          <span
            className="shelf-device"
            style={{
              marginBottom: -(MARGIN - 1) * scale,
              ...(moving ? { viewTransitionName: 'library-model' } : {}),
            }}
          >
            <DeviceArt model={e.model} scale={scale} />
          </span>
        </span>
        <span className="grid h-12 w-full place-items-center px-1.5">
          <span
            className={cx(
              'max-w-full rounded-lg px-1.5 py-0.5 text-center text-[12.5px] leading-[1.25] font-medium transition-colors',
              on ? 'bg-ink text-panel' : 'text-ink-2',
            )}
          >
            <span className={cx('break-words', codes && order_code ? 'line-clamp-1' : 'line-clamp-2')}>
              {on && many && <Check size={13} strokeWidth={2.6} className="mr-1 inline align-[-2px]" />}
              {name}
            </span>
            {codes && order_code && (
              <span className="line-clamp-1 font-mono text-[11px] font-normal opacity-80">{order_code}</span>
            )}
          </span>
        </span>
      </button>
    </li>
  )
}

/** Arrow keys walk along the shelf and from shelf to shelf. */
function walk(e: KeyboardEvent<HTMLElement>) {
  const here = (e.target as HTMLElement).closest<HTMLElement>('[data-model]')
  if (!here || !e.key.startsWith('Arrow')) return
  const all = [...e.currentTarget.querySelectorAll<HTMLElement>('[data-model]')]
  let next: HTMLElement | undefined
  if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
    next = all[all.indexOf(here) + (e.key === 'ArrowRight' ? 1 : -1)]
  } else {
    const from = here.getBoundingClientRect()
    const middle = from.left + from.width / 2
    const down = e.key === 'ArrowDown'
    const others = all
      .map((el) => ({ el, r: el.getBoundingClientRect() }))
      .filter(({ r }) => (down ? r.bottom > from.bottom + 2 : r.bottom < from.bottom - 2))
    const row = (down ? Math.min : Math.max)(...others.map(({ r }) => r.bottom))
    const off = (r: DOMRect) => Math.abs(r.left + r.width / 2 - middle)
    next = others.filter(({ r }) => Math.abs(r.bottom - row) < 2).sort((a, b) => off(a.r) - off(b.r))[0]?.el
  }
  if (!next) return
  e.preventDefault()
  next.focus({ preventScroll: true })
  next.scrollIntoView({ block: 'nearest' })
}
