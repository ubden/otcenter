import { useMemo, useRef, useState } from 'react'
import { drawFront, MARGIN, SHOWCASE } from '../../drawings'
import { readIo, useMachine, useMachineClock } from '../machine'
import { cx, EDGE, LEAD, SMALL_PRIMARY, TITLE } from '../ui'
import { useWords } from '../words'
import { piece, useRoom, useSeen } from './parts'

const { model } = piece('mitsubishi.iq-f.fx5u-32m')
const INPUTS = ['bottle', 'cover', 'tankLow'] as const
const OUTPUTS = ['belt', 'valve', 'pump', 'green', 'red'] as const
type Side = 'in' | 'out'

/** The front of a PLC whose lamps follow the filling machine, and the same as a list. */
export function IoScene() {
  const w = useWords().io
  const box = useRef<HTMLDivElement>(null)
  const art = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  useMachineClock(useSeen(box))
  const m = useMachine()
  const io = readIo(m)
  const on = {
    in: INPUTS.flatMap((k, i) => (io.in[k] ? [i] : [])),
    out: OUTPUTS.flatMap((k, i) => (io.out[k] ? [i] : [])),
  }
  const state = `${on.in}|${on.out}`
  // `state` stands for the lamps
  const html = useMemo(() => drawFront(model, SHOWCASE, { in: new Set(on.in), out: new Set(on.out) }), [state])

  const [ring, setRing] = useState<{ x: number; y: number }>()
  const show = (side: Side, i: number) => () => {
    const lamp = art.current?.querySelector(`[data-io="${side}-${i}"]`)?.getBoundingClientRect()
    const all = art.current?.getBoundingClientRect()
    if (lamp && all)
      setRing({
        x: (lamp.left + lamp.width / 2 - all.left) / all.width,
        y: (lamp.top + lamp.height / 2 - all.top) / all.height,
      })
  }

  const list = (side: Side, names: readonly (keyof typeof w.names)[]) => (
    <div>
      <h3 className="flex items-baseline justify-between pb-2.5 text-[17px] font-semibold">
        {side === 'in' ? w.inputs : w.outputs}
      </h3>
      <ul className="border-t border-line-strong">
        {names.map((name, i) => {
          const lit = on[side].includes(i)
          return (
            <li
              key={name}
              onPointerEnter={show(side, i)}
              onPointerLeave={() => setRing(undefined)}
              className="grid grid-cols-[40px_minmax(0,1fr)_auto_44px] items-center gap-x-2 border-b border-line py-2.5 transition-colors hover:bg-ink/4"
            >
              <span className="pl-1 font-mono text-[13px] text-ink-3">{`${side === 'in' ? 'X' : 'Y'}${i}`}</span>
              <span className="font-medium">{w.names[name]}</span>
              <span className={cx('size-2.5 rounded-full', lit ? 'bg-ink' : 'ring-[1.5px] ring-ink-3 ring-inset')} />
              <span className={cx('text-right text-sm', lit ? 'font-medium' : 'text-ink-3')}>{lit ? w.on : w.off}</span>
            </li>
          )
        })}
      </ul>
    </div>
  )

  return (
    <section aria-labelledby="gc" className="py-20 sm:py-28 xl:py-32">
      <div
        className={cx(
          EDGE,
          'grid items-center gap-x-16 gap-y-12 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)] xl:gap-x-20',
        )}
      >
        <div ref={box} className="min-w-0 max-lg:order-2">
          <div
            className="site-front relative mx-auto w-full max-w-[860px]"
            style={{ aspectRatio: `${model.size.width + 2 * MARGIN} / ${model.size.height + 2 * MARGIN}` }}
          >
            {room > 0 && (
              <div
                ref={art}
                role="img"
                aria-label={model.name}
                className="site-lift size-full [&>svg]:block [&>svg]:size-full"
                dangerouslySetInnerHTML={{ __html: html }}
              />
            )}
            {ring && (
              <span
                aria-hidden="true"
                className="part-ring pointer-events-none absolute size-5 rounded-full"
                style={{ left: `${ring.x * 100}%`, top: `${ring.y * 100}%` }}
              />
            )}
          </div>
        </div>
        <div className="contents lg:block">
          <div className="max-lg:order-1">
            <h2 id="gc" className={TITLE}>
              {w.title}
            </h2>
            <p className={cx(LEAD, 'mt-6')}>{w.lead}</p>
          </div>
          <div className="mt-9 max-lg:order-3 max-lg:mt-0">
            <div className="flex flex-col gap-7">
              {list('in', INPUTS)}
              {list('out', OUTPUTS)}
            </div>
            <div className="mt-7 flex flex-wrap items-center gap-x-5 gap-y-3">
              <button type="button" className={SMALL_PRIMARY} onClick={() => m.setCover(!m.cover)}>
                {m.cover ? w.openCover : w.closeCover}
              </button>
              <p className="min-w-0 flex-1 basis-52 text-[13px] text-ink-3">{w.same}</p>
            </div>
          </div>
        </div>
      </div>
    </section>
  )
}
