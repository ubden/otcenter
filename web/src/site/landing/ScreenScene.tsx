import { Eye, Hand } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { drawParts, MARGIN, SHOWCASE } from '../../drawings'
import { SPEEDS, useMachine, useMachineClock } from '../machine'
import { cx, EDGE, LEAD, Mark, SMALL, TITLE, Wall } from '../ui'
import { useWords } from '../words'
import { PanelPicture, type Touch } from './PanelPicture'
import { piece, useRoom, useSeen } from './parts'
import { TalkingArt } from './TalkingArt'

const { model } = piece('siemens.comfort.tp900')
const ART = drawParts(model, SHOWCASE)
const [W, H] = [model.size.width + 2 * MARGIN, model.size.height + 2 * MARGIN]

/** A panel over VNC: first one only looks, control is a step of its own. */
export function ScreenScene() {
  const w = useWords().screen
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  const seen = useSeen(box)
  useMachineClock(seen)
  const m = useMachine()
  const [control, setControl] = useState(false)
  // Touches that went nowhere: each shows its place for a moment
  const [held, setHeld] = useState<{ n: number; x: number; y: number }>()
  useEffect(() => {
    if (!held) return
    const end = setTimeout(() => setHeld(undefined), 2600)
    return () => clearTimeout(end)
  }, [held])

  const touch = (what: Touch) => {
    if (what === 'start') m.run(true)
    else if (what === 'stop') m.run(false)
    else if (what === 'clear') m.clear()
    else m.faster(what === 'faster' ? SPEEDS.step : -SPEEDS.step)
  }
  const keys: [Touch, string][] = [
    ['start', w.start],
    ['stop', w.stop],
    ['slower', w.slower],
    ['faster', w.faster],
    ['clear', w.clear],
  ]
  return (
    <Wall aria-labelledby="ekran" className="py-20 sm:py-28 xl:py-32">
      <div
        className={cx(
          EDGE,
          'relative z-2 grid gap-x-16 gap-y-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.55fr)] lg:gap-y-5',
        )}
      >
        <div className="lg:self-end">
          <h2 id="ekran" className={TITLE}>
            {w.title}
          </h2>
          <p className={cx(LEAD, 'mt-6')}>{w.lead}</p>
          <fieldset className="mt-9 inline-flex rounded-full bg-ink/9 p-1.5">
            <legend className="sr-only">{w.mode}</legend>
            {[false, true].map((on) => (
              <button
                key={String(on)}
                type="button"
                aria-pressed={control === on}
                onClick={() => {
                  setControl(on)
                  setHeld(undefined)
                }}
                className={cx(
                  'inline-flex h-11 items-center gap-2 rounded-full px-5 text-[15px] font-medium transition-colors',
                  control !== on ? 'text-ink-2 hover:text-ink' : on ? 'bg-warn text-panel' : 'bg-ink text-panel',
                )}
              >
                {on ? <Hand size={17} /> : <Eye size={17} />}
                {on ? w.control : w.watch}
              </button>
            ))}
          </fieldset>
        </div>
        <div ref={box} className="min-w-0 max-lg:my-3 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:self-center">
          {room > 0 && (
            <div
              className="site-control relative mx-auto"
              data-control={control}
              style={{ width: Math.min(room, 860), aspectRatio: `${W} / ${H}` }}
            >
              <TalkingArt
                art={ART}
                signals={[]}
                name={model.name}
                shade="look-device"
                picture={
                  // biome-ignore lint/a11y/noStaticElementInteractions: the buttons beside it do the same for keyboards
                  // biome-ignore lint/a11y/useKeyWithClickEvents: as above
                  <div
                    className={cx('relative size-full', !control && 'cursor-not-allowed')}
                    onClick={(e) => {
                      if (control) return
                      const r = e.currentTarget.getBoundingClientRect()
                      setHeld({
                        n: (held?.n ?? 0) + 1,
                        x: (e.clientX - r.left) / r.width,
                        y: (e.clientY - r.top) / r.height,
                      })
                    }}
                  >
                    <PanelPicture onTouch={control ? touch : undefined} />
                    {held && (
                      <span
                        key={held.n}
                        aria-hidden="true"
                        className="site-held"
                        style={{ left: `${held.x * 100}%`, top: `${held.y * 100}%` }}
                      />
                    )}
                  </div>
                }
              />
            </div>
          )}
        </div>
        <div>
          <p role="status" className="flex min-h-12 max-w-[46ch] gap-2.5 leading-snug">
            {(control || held) && <Mark state="warning" size={16} className="mt-0.5" />}
            <span className={control || held ? 'text-ink' : 'text-ink-2'}>
              {control ? w.controlling : held ? w.held : w.watching}
            </span>
          </p>
          <fieldset className="mt-3 flex flex-wrap gap-2" disabled={!control}>
            <legend className="sr-only">{w.keys}</legend>
            {keys.map(([what, name]) => (
              <button key={what} type="button" className={SMALL} onClick={() => touch(what)}>
                {name}
              </button>
            ))}
          </fieldset>
          <p className="mt-9 max-w-[52ch] text-[13px] text-ink-2">{w.note}</p>
        </div>
      </div>
    </Wall>
  )
}
