import { ChevronDown, LayoutGrid, Library, X } from 'lucide-react'
import { type PointerEvent, type ReactNode, useMemo, useRef, useState } from 'react'
import { type Entry, useLibrary, useStatuses } from '../../api/queries'
import type { Device, DeviceStatus } from '../../api/types'
import { useI18n } from '../../i18n'
import { matches } from '../../text'
import { Button, Chip, cx, IconButton, SearchInput } from '../../ui/base'
import { alarming, DeviceArt, Mark, shown, worst } from '../../ui/device'
import { useWidth } from '../../ui/scroll'
import type { Load } from './Carry'
import { ISLAND } from './island'
import { sizeOf } from './PlanNodes'

export type Shelf = 'waiting' | 'library'

/** Pixels: height of the drawings on the rail and the least width of a place on it. */
const TALL = 92
const PLACE = 112
/** Drawings this far outside the view are there already. */
const AHEAD = 260

interface Item {
  id: string
  entry: Entry | undefined
  device?: Device
  status?: DeviceStatus | null
  name: ReactNode
  note: string
  scale: number
  w: number
}

/** What can be put on the plan: devices without a place, and every model of the library. */
export function Dock({
  waiting,
  load,
  shelf,
  onShelf,
  onLoad,
  onArrange,
}: {
  waiting: Device[]
  load: Load | undefined
  shelf: Shelf | undefined
  onShelf: (s: Shelf | undefined) => void
  onLoad: (l: Load | undefined) => void
  onArrange: () => void
}) {
  const { t } = useI18n()
  const statuses = useStatuses()
  const state = worst(waiting.map((d) => shown(d, statuses.get(d.id))))
  const open = shelf === 'waiting' && !waiting.length ? undefined : shelf

  if (load && load.how !== 'drag') {
    return (
      <div data-island className={cx(ISLAND, 'flex max-w-full items-center gap-3 py-1.5 pr-1.5 pl-4')}>
        <p role="status" className="min-w-0">
          {t(load.how === 'keys' ? 'carry_keys' : 'carry_point', {
            name: load.device?.name ?? load.entry?.model.name ?? '',
          })}
        </p>
        <Button small variant="quiet" onClick={() => onLoad(undefined)}>
          <X size={14} />
          {t('cancel')}
        </Button>
      </div>
    )
  }
  const tab = (s: Shelf, label: ReactNode) => (
    <button
      type="button"
      aria-expanded={open === s}
      onClick={() => onShelf(open === s ? undefined : s)}
      className={cx(
        'inline-flex h-9 items-center gap-2 rounded-[11px] px-3 font-medium whitespace-nowrap transition-colors',
        open === s ? 'bg-ink/8 text-ink' : 'text-ink-2 hover:bg-ink/5 hover:text-ink',
      )}
    >
      {label}
    </button>
  )
  return (
    <section
      data-island
      aria-label={t('dock')}
      className={cx(
        ISLAND,
        'flex max-w-full flex-col transition-opacity',
        open && 'w-[min(100%,820px,max(560px,100%-608px))]',
        load && 'opacity-35',
      )}
    >
      {open && (
        <div className="dock-in min-w-0 border-b border-line">
          {open === 'waiting' ? <Waiting list={waiting} onLoad={onLoad} /> : <Models onLoad={onLoad} />}
        </div>
      )}
      <div className="flex items-center gap-1 p-1">
        {waiting.length > 0 &&
          tab(
            'waiting',
            <>
              {alarming(state) && <Mark c={state} />}
              {t('dock_waiting', { n: waiting.length })}
            </>,
          )}
        {tab(
          'library',
          <>
            <Library size={16} strokeWidth={1.8} />
            {t('nav_library')}
          </>,
        )}
        {open === 'waiting' && waiting.length > 1 && (
          <Button variant="quiet" title={t('place_all')} className="ml-auto max-md:px-2.5" onClick={onArrange}>
            <LayoutGrid size={15} />
            <span className="max-md:sr-only">{t('place_all')}</span>
          </Button>
        )}
        {open && (
          <IconButton
            label={t('close')}
            className={cx('size-9', !(open === 'waiting' && waiting.length > 1) && 'ml-auto')}
            onClick={() => onShelf(undefined)}
          >
            <ChevronDown size={17} />
          </IconButton>
        )}
      </div>
    </section>
  )
}

/** Side by side in true proportion, with the lamps they report. */
function Waiting({ list, onLoad }: { list: Device[]; onLoad: (l: Load) => void }) {
  const lib = useLibrary()
  const statuses = useStatuses()
  const items = useMemo(() => {
    const entries = list.map((d) => lib.byId.get(d.model_id))
    const scale = Math.min(0.7, TALL / Math.max(...entries.map((e) => sizeOf(e?.model).h)))
    return list.map((device, i): Item => {
      const entry = entries[i]
      const status = statuses.get(device.id)
      return {
        id: device.id,
        entry,
        device,
        status: status ?? null,
        name: (
          <>
            <Mark c={shown(device, status)} size={11} className="inline-block align-[-1px]" /> {device.name}
          </>
        ),
        note: entry?.model.name ?? device.model_id,
        scale,
        w: Math.max(PLACE, sizeOf(entry?.model).w * scale + 16),
      }
    })
  }, [list, lib, statuses])
  return <Rail items={items} onLoad={onLoad} rail />
}

function Models({ onLoad }: { onLoad: (l: Load) => void }) {
  const { t } = useI18n()
  const lib = useLibrary()
  const [q, setQ] = useState('')
  const [vendor, setVendor] = useState<string>()
  const items = useMemo(
    () =>
      lib.entries
        .filter((e) => !vendor || e.vendor.id === vendor)
        .filter((e) => !q || matches(q, e.vendor.name, e.family.name, e.model.name, e.model.order_code))
        .map((entry): Item => {
          const { model } = entry
          const { w, h } = sizeOf(model)
          return {
            id: model.id,
            entry,
            name: model.name,
            note: `${model.size.width} × ${model.size.height} mm`,
            scale: Math.min(0.8, (PLACE - 16) / w, TALL / h),
            w: PLACE,
          }
        }),
    [lib, q, vendor],
  )
  return (
    <>
      <div className="flex items-center gap-2 px-3 pt-3 max-sm:flex-wrap">
        <SearchInput value={q} onChange={setQ} placeholder={t('lib_search')} className="w-68 shrink-0 max-sm:w-full" />
        <div className="fade-x flex min-w-0 flex-1 gap-1 overflow-x-auto px-3 [scrollbar-width:none]">
          {lib.vendors.map((v) => (
            <Chip
              key={v.vendor.id}
              on={vendor === v.vendor.id}
              onClick={() => setVendor(vendor === v.vendor.id ? undefined : v.vendor.id)}
            >
              {v.vendor.name}
            </Chip>
          ))}
        </div>
      </div>
      {items.length ? (
        // Another choice starts again at its first model.
        <Rail key={`${vendor}${q}`} items={items} onLoad={onLoad} />
      ) : (
        <p className="px-4 py-10 text-center text-ink-2">{t('lib_empty')}</p>
      )}
      <p className="px-4 pb-2.5 text-[13px] text-ink-3">{t('dock_hint')}</p>
    </>
  )
}

/** One row that scrolls sideways and draws only what is in view. Pull a drawing upwards to take it. */
function Rail({ items, onLoad, rail }: { items: Item[]; onLoad: (l: Load) => void; rail?: boolean }) {
  const [left, setLeft] = useState(0)
  const view = useRef<HTMLDivElement>(null)
  const room = useWidth(view)
  const grip = useRef<{ id: string; x: number; y: number; taken: boolean }>(undefined)
  const { places, total } = useMemo(() => {
    let x = 12
    const places = items.map((item) => {
      const at = x
      x += item.w
      return { item, x: at }
    })
    return { places, total: x + 12 }
  }, [items])

  const pull = (e: PointerEvent, item: Item) => {
    const g = grip.current
    if (!g || g.id !== item.id || g.taken || !e.buttons) return
    if (Math.hypot(e.clientX - g.x, e.clientY - g.y) < 6) return
    g.taken = true
    onLoad({ entry: item.entry, device: item.device, how: 'drag', from: { x: e.clientX, y: e.clientY } })
  }
  return (
    <div
      ref={view}
      onScroll={(e) => setLeft(e.currentTarget.scrollLeft)}
      onWheel={(e) => {
        if (!e.shiftKey) e.currentTarget.scrollLeft += e.deltaY
      }}
      className="fade-x overflow-x-auto overflow-y-hidden"
    >
      <ul className="relative min-w-full" style={{ width: total, height: TALL + 74 }}>
        {rail && (
          <li aria-hidden="true" className="din-rail absolute inset-x-2 h-3.5" style={{ top: 14 + TALL / 2 - 7 }} />
        )}
        {places
          .filter(({ x, item }) => x + item.w > left - AHEAD && x < left + room + AHEAD)
          .map(({ item, x }) => (
            <li key={item.id} className="absolute inset-y-0" style={{ left: x, width: item.w }}>
              <button
                type="button"
                title={`${typeof item.name === 'string' ? item.name : (item.device?.name ?? '')}, ${item.note}`}
                onPointerDown={(e) => {
                  if (e.button !== 0) return
                  grip.current = { id: item.id, x: e.clientX, y: e.clientY, taken: false }
                  // A quick pull leaves the drawing before the first move is seen.
                  if (e.pointerType !== 'touch') e.currentTarget.setPointerCapture(e.pointerId)
                }}
                onPointerMove={(e) => pull(e, item)}
                onClick={(e) => {
                  if (grip.current?.taken) {
                    grip.current = undefined
                    return
                  }
                  grip.current = undefined
                  onLoad({
                    entry: item.entry,
                    device: item.device,
                    // A click without a pointer comes from the keyboard.
                    how: e.detail ? 'point' : 'keys',
                    from: { x: e.clientX, y: e.clientY },
                  })
                }}
                className="group flex size-full cursor-grab touch-pan-x flex-col items-center rounded-xl px-1 pt-3.5 focus-visible:-outline-offset-2 active:cursor-grabbing"
              >
                <span
                  className="grid shrink-0 place-items-center transition-transform duration-200 group-hover:-translate-y-1"
                  style={{ height: TALL }}
                >
                  <DeviceArt model={item.entry?.model} status={item.status} scale={item.scale} />
                </span>
                <span className="mt-2 w-full truncate text-center text-xs font-medium">{item.name}</span>
                <span className="w-full truncate text-center text-[11.5px] text-ink-3 tabular-nums">{item.note}</span>
              </button>
            </li>
          ))}
      </ul>
    </div>
  )
}
