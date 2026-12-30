import { useEffect, useRef, useState } from 'react'
import { MARGIN } from '../../drawings'
import { placeImage } from '../../drawings/places'
import { cx, Mark, SMALL, SMALL_PRIMARY, still } from '../ui'
import { useWords } from '../words'
import { Art, piece, Section, useRoom } from './parts'

const SHELVES = [
  [
    'siemens.s7-1200.cpu-1214c',
    'schneider.m241.tm241ce24t',
    'rockwell.compactlogix-5380.l320er',
    'siemens.s7-1500.cpu-1516-3',
  ],
  ['mitsubishi.iq-f.fx5u-32m', 'siemens.comfort.tp900', 'raspberry-pi.pi-5.pi-5', 'shelly.pro.4pm'],
].map((row) => row.map(piece))
const ALL = SHELVES.flat().length

/** Where the display is on the drawing of the computer, in its millimetres. */
const DISPLAY = { x: 6, y: 6, w: 220, h: 128 }
const EDGE = 2
/** From the foot of the screen to its edge: the cable begins at the foot. */
const FOOT = 68
const EVERY = 260

type State = 'whole' | 'broken' | 'returning' | 'back'

/** The computer may be broken here; what it held comes back from the second copy. */
export function BackupScene() {
  const w = useWords().backup
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  const [state, setState] = useState<State>('whole')
  /** How many devices are back. */
  const [there, setThere] = useState(ALL)

  useEffect(() => {
    if (state !== 'returning') return
    if (there >= ALL) {
      setState('back')
      return
    }
    const next = setTimeout(() => setThere(there + 1), still() ? 0 : there ? EVERY : 900)
    return () => clearTimeout(next)
  }, [state, there])

  const press = () => {
    if (state === 'returning') return
    if (state === 'broken') setThere(0)
    setState(({ whole: 'broken', broken: 'returning', back: 'whole' } as const)[state])
  }

  const on = state !== 'broken'
  const here = placeImage('here', { on: false, busy: false })
  const nas = placeImage('nas', { on: true, busy: state === 'whole' || state === 'returning' })
  const wide = room >= 700
  const scale = Math.min(2.15, room / (here.w + nas.w + (wide ? 190 : 36)))
  const display = DISPLAY.w * scale
  const small = display / 880

  return (
    <Section title={w.title} lead={w.lead}>
      <div ref={box} className="mt-14 sm:mt-20">
        {room > 0 && (
          <>
            <div className="site-desk flex items-end justify-between" style={{ paddingInline: wide ? 18 * scale : 0 }}>
              <div className={cx('relative', state === 'broken' && 'site-broken')} style={{ width: here.w * scale }}>
                <img
                  src={here.src}
                  alt={state === 'whole' || state === 'broken' ? w.here : w.fresh}
                  className="block w-full"
                />
                <div
                  className="absolute overflow-hidden bg-sheet transition-opacity duration-300"
                  style={{
                    left: (DISPLAY.x + EDGE) * scale,
                    top: (DISPLAY.y + EDGE) * scale,
                    width: display,
                    height: DISPLAY.h * scale,
                    opacity: on ? 1 : 0,
                  }}
                >
                  <p
                    className="flex items-center bg-[#33556E] font-semibold text-white"
                    style={{ height: 13 * scale, fontSize: 7 * scale, paddingInline: 6 * scale }}
                  >
                    OTCenter
                  </p>
                  {SHELVES.map((row, r) => (
                    <div
                      key={row[0]!.model.id}
                      className="flex items-end justify-around border-b border-line-strong"
                      style={{ height: 52 * scale, marginInline: 8 * scale }}
                    >
                      {row.map((x, i) => (
                        <span
                          key={x.model.id}
                          className={cx('site-returns', r * SHELVES[0]!.length + i < there && 'is-there')}
                          style={{ marginBottom: -MARGIN * small }}
                        >
                          <Art model={x.model} scale={small} />
                        </span>
                      ))}
                    </div>
                  ))}
                </div>
              </div>
              <span
                aria-hidden="true"
                className="site-copyway"
                data-way={state === 'whole' ? 'out' : state === 'returning' ? 'in' : undefined}
                style={{ marginBottom: 3 * scale, marginLeft: -FOOT * scale }}
              />
              <img src={nas.src} alt={w.nas} width={nas.w * scale} height={nas.h * scale} className="block shrink-0" />
            </div>
            <div className="mt-6 grid gap-x-8 gap-y-7 md:grid-cols-[1fr_minmax(0,1.3fr)_1fr]">
              <Under
                name={state === 'whole' || state === 'broken' ? w.here : w.fresh}
                files={w.files(on ? there : 0)}
              />
              <div className="flex flex-col items-center gap-4 text-center max-md:order-last">
                <p role="status" className="min-h-6 text-[17px] font-medium text-balance">
                  <Mark
                    state={state === 'broken' ? 'offline' : state === 'returning' ? 'waiting' : 'ok'}
                    size={16}
                    className="mr-2 inline-block align-[-2px]"
                  />
                  {w[state]}
                </p>
                {/* One button for every step, so that the keyboard stays where it is. */}
                <button
                  type="button"
                  className={state === 'broken' || state === 'returning' ? SMALL_PRIMARY : SMALL}
                  aria-disabled={state === 'returning'}
                  onClick={press}
                >
                  {state === 'whole' ? w.kill : state === 'back' ? w.again : w.restore}
                </button>
                <p className="max-w-[52ch] text-[13px] text-ink-3">{w.note}</p>
              </div>
              <Under name={w.nas} files={w.files(ALL)} right />
            </div>
          </>
        )}
      </div>
    </Section>
  )
}

function Under({ name, files, right }: { name: string; files: string; right?: boolean }) {
  return (
    <p className={cx('max-md:hidden', right && 'text-right')}>
      <span className="block text-[17px] font-semibold">{name}</span>
      <span className="text-ink-2">{files}</span>
    </p>
  )
}
