import { useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { DeviceStatus, IoPoint, Model, Pin } from '../../../api/types'
import { drawParts, lampsFrom, MARGIN } from '../../../drawings'
import { pinTitle } from '../../../drawings/pcb'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { useWidth } from '../../../ui/scroll'
import { StageSurface } from '../../../ui/stage'
import { type Place, places, tightest } from './places'

interface Contact {
  pin: Pin
  /** Centre and size as shares of the drawing. */
  x: number
  y: number
  d: number
}

/** Room for the names per lane: beside the board, and above or below it where they stand upright. */
const LANE = 78
/** Room for what the pin is called and measures, where the page is wide enough. */
const MORE = 120
const TALL = 60
const HIGH = 560
/** Names closer than this in pixels cannot be read. */
const LINE = 13.5

const upright = (p: Place) => p.side === 'left' || p.side === 'right'

/** The board of the device with its pins lit as they are right now. */
export function LiveBoard({
  model,
  status,
  points,
  stale,
  paused,
  at,
  onAt,
}: {
  model: Model
  status?: DeviceStatus
  points: IoPoint[]
  /** The device no longer answers: nothing here is true any more. */
  stale: boolean
  /** Shows the last reading and asks for no new one. */
  paused: boolean
  /** Address that is being looked at, here or in the list. */
  at?: string
  onAt: (address: string | undefined) => void
}) {
  const { t, locale } = useI18n()
  const room = useRef<HTMLDivElement>(null)
  const drawing = useRef<HTMLDivElement>(null)
  const width = useWidth(room)
  const lamps = lampsFrom(status)
  const state = Object.values(lamps).map(Number).join('')
  // `state` stands for the lamps
  const art = useMemo(() => drawParts(model, lamps), [model, state])
  const [contacts, setContacts] = useState<Contact[]>([])
  const [own, setOwn] = useState<number>()

  // Asks the drawing itself, because devices with a housing place their terminals on their own.
  useLayoutEffect(() => {
    const svg = drawing.current?.querySelector('svg')
    const all = svg?.getBoundingClientRect()
    if (!svg || !all?.width) return
    const known = new Map(model.pins.flatMap((r) => r.pins.map((p) => [pinTitle(p), p] as const)))
    setContacts(
      [...svg.querySelectorAll<SVGGElement>('[data-part="pin"]')].flatMap((g) => {
        const pin = known.get(g.dataset.name ?? '')
        if (!pin) return []
        const r = g.getBoundingClientRect()
        return {
          pin,
          x: (r.left + r.width / 2 - all.left) / all.width,
          y: (r.top + r.height / 2 - all.top) / all.height,
          d: Math.min(r.width, r.height) / all.width,
        }
      }),
    )
  }, [art, model])

  const w = model.size.width + 2 * MARGIN
  const h = model.size.height + 2 * MARGIN
  const [where, gap] = useMemo(() => {
    const spots = contacts.map((c) => ({ x: c.x * w, y: c.y * h }))
    const found = places(spots, { width: w, height: h })
    return [found, tightest(spots, found)]
  }, [contacts, w, h])
  const lanes = (side: Place['side']) => Math.max(0, ...where.map((p) => (p?.side === side ? p.lane + 1 : 0)))
  const need = {
    left: lanes('left') * LANE,
    right: lanes('right') * LANE,
    top: lanes('top') * TALL,
    bottom: lanes('bottom') * TALL,
  }
  // The board stays in the middle, also when only one of its sides has names.
  const aside = Math.max(need.left, need.right)
  const wordy = aside === LANE && width > 2 * (LANE + MORE) + 220
  const scale = (x: number, y: number) => Math.min((width - x) / w, (HIGH - y) / h, 14)
  const named = scale(2 * (aside + (wordy ? MORE : 0)), need.top + need.bottom)
  const names = named * gap >= LINE && contacts.length > 0
  const k = Math.max(0, names ? named : scale(0, 0))
  const [left, top] = names ? [aside + (wordy ? MORE : 0), need.top] : [0, 0]
  const place = (c: Contact) => ({ x: left + c.x * w * k, y: top + c.y * h * k })

  const values = new Map(points.map((p) => [p.address, p]))
  const reported = (c: Contact) => (c.pin.address ? values.get(c.pin.address) : undefined)
  const isOn = (p?: IoPoint) => !!p && !p.analog && p.value === 1 && !stale
  const looked = own ?? (at ? contacts.findIndex((c) => c.pin.address === at) : -1)
  const shown = contacts[looked]
  const look = (i: number | undefined) => {
    setOwn(i)
    onAt(i === undefined ? undefined : (contacts[i]?.pin.address ?? undefined))
  }

  const told = (p?: IoPoint) =>
    !p
      ? undefined
      : p.value == null
        ? t('pin_no_value')
        : p.analog
          ? [p.value.toLocaleString(locale), p.unit].filter(Boolean).join(' ')
          : t(p.value ? 'pin_on' : 'pin_off')

  if (!art.includes('data-part="pin"')) return null
  return (
    <StageSurface morph={false} className="rounded-2xl px-3 py-6 sm:px-6">
      <div ref={room} className="relative z-2">
        <div
          className="relative mx-auto"
          style={{ width: 2 * left + w * k, height: names ? need.top + need.bottom + h * k : h * k }}
          // A finger has no hover: a touch beside the pins closes what is open.
          onPointerDown={(e) => e.target === e.currentTarget && look(undefined)}
          // A finger that is lifted leaves as well, but its pin stays open to be read.
          onPointerLeave={(e) => e.pointerType !== 'touch' && look(undefined)}
        >
          <div
            ref={drawing}
            role="img"
            aria-label={t('pins_board', { model: model.name })}
            className={cx(
              'absolute transition-opacity duration-500 [&>svg]:block [&>svg]:h-full [&>svg]:w-full',
              stale && 'opacity-60',
            )}
            style={{ left, top, width: w * (k || 1), height: h * (k || 1) }}
            // Drawn by our own code, library texts are escaped there
            dangerouslySetInnerHTML={{ __html: art }}
          />
          {/* The list below says the same in words. */}
          <div aria-hidden="true">
            {contacts.map((c, i) => {
              const { x, y } = place(c)
              const p = reported(c)
              const d = Math.max(c.d * w * k, 7)
              const spot = where[i]
              const lit = isOn(p)
              const active = i === looked || (!!at && c.pin.address === at)
              return (
                <span key={i} onPointerEnter={() => look(i)} onPointerDown={() => look(i)}>
                  <span
                    className="absolute -translate-1/2 rounded-full"
                    style={{ left: x, top: y, width: Math.max(d + 4, 14), height: Math.max(d + 4, 14) }}
                  />
                  {lit && (
                    <span
                      className="lamp-lit pointer-events-none absolute -translate-1/2 rounded-full"
                      style={{ left: x, top: y, width: d * 0.86, height: d * 0.86 }}
                    />
                  )}
                  {names && spot && (
                    <span
                      className={cx(
                        'absolute flex items-center gap-1.5 rounded px-1 font-mono text-[11.5px] leading-none whitespace-nowrap transition-colors',
                        upright(spot)
                          ? spot.side === 'left'
                            ? 'flex-row-reverse'
                            : ''
                          : cx('[writing-mode:vertical-rl]', spot.side === 'top' && 'rotate-180'),
                        active ? 'bg-ink text-panel' : lit ? 'text-ink' : p && !stale ? 'text-ink-2' : 'text-ink-3',
                      )}
                      style={label(spot, x, y, { left, top, right: left + w * k, bottom: top + h * k })}
                    >
                      <span
                        className={cx(
                          'size-1.75 shrink-0 rounded-full',
                          lit
                            ? 'lamp-lit'
                            : p && !p.analog && p.value != null
                              ? 'ring-1 ring-current ring-inset'
                              : 'invisible',
                        )}
                      />
                      {c.pin.address ?? c.pin.name}
                      {wordy && p && upright(spot) && (
                        <span className="max-w-28 truncate font-sans text-xs">
                          {p.analog ? told(p) : p.label || p.function}
                        </span>
                      )}
                    </span>
                  )}
                </span>
              )
            })}
            {shown && k > 0 && card(shown, names ? where[looked]?.side : undefined)}
          </div>
        </div>
      </div>
    </StageSurface>
  )

  function card(c: Contact, side?: Place['side']) {
    const { x, y } = place(c)
    const size = c.d * w * k
    const p = reported(c)
    const { pin } = c
    const uses = [p?.function, p?.label].filter(Boolean).join(', ')
    const total = 2 * left + w * k
    const away = size / 2 + 14
    // Over the board and not over the neighbours, whose names are being read as well.
    const inward = total - 2 * left > 260
    const under = side === 'top' || (side !== 'bottom' && y < 150)
    const spot: React.CSSProperties =
      inward && side === 'left'
        ? { left: x + away, top: y, translate: '0 -50%' }
        : inward && side === 'right'
          ? { right: total - x + away, top: y, translate: '0 -50%' }
          : {
              left: Math.min(Math.max(x, 90), Math.max(total - 90, 90)),
              top: under ? y + away : y - away,
              translate: under ? '-50% 0' : '-50% -100%',
            }
    return (
      <>
        <span
          className="part-ring pointer-events-none absolute rounded-full"
          style={{ left: x, top: y, width: size + 7, height: size + 7 }}
        />
        <span
          className="pointer-events-none absolute z-20 flex w-max max-w-64 flex-col gap-0.5 rounded-xl bg-ink px-3 py-2 text-[13px] leading-snug text-panel shadow-pop"
          style={spot}
        >
          <span className="font-semibold">{pinTitle(pin)}</span>
          {pin.kind !== 'signal' && <span>{t(`pin_kind_${pin.kind}`)}</span>}
          {p && <span>{t(paused ? 'pins_then' : 'pins_now', { value: told(p) ?? '' })}</span>}
          {pin.address && !p && <span>{t('pin_not_told')}</span>}
          {uses && <span>{t('pin_used_as', { use: uses })}</span>}
          {p?.holder && <span>{t('pin_held_by', { holder: p.holder })}</span>}
          {pin.caution && <span className="font-medium">{t(`pin_caution_${pin.caution}`)}</span>}
          {pin.functions.length > 0 && <span className="opacity-75">{pin.functions.slice(0, 6).join(', ')}</span>}
        </span>
      </>
    )
  }
}

/** Puts a name outside the board, in line with its contact. */
function label(
  { side, lane }: Place,
  x: number,
  y: number,
  board: { left: number; top: number; right: number; bottom: number },
): React.CSSProperties {
  if (side === 'left') return { right: `calc(100% - ${board.left - lane * LANE - 2}px)`, top: y, translate: '0 -50%' }
  if (side === 'right') return { left: board.right + lane * LANE + 2, top: y, translate: '0 -50%' }
  if (side === 'top') return { left: x, top: board.top - lane * TALL - 2, translate: '-50% -100%' }
  return { left: x, top: board.bottom + lane * TALL + 2, translate: '-50% 0' }
}
