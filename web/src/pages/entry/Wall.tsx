import { type CSSProperties, useLayoutEffect, useRef, useState } from 'react'
import { named } from '../../api/names'
import type { Model } from '../../api/types'
import { deviceImage, type Lamps, MARGIN, SHOWCASE } from '../../drawings'
import { usePrefs } from '../../prefs'
import { cx } from '../../ui/base'
import { arrange, GAP, type Rail } from './arrange'

const DARK: Lamps = { power: false, run: false, stop: false, error: false, warning: false, link: false }

/** Rails from one edge of the stage to the other, with devices in their true proportion on them. */
export function Wall({ rails, awake = true, more }: { rails: Rail[]; awake?: boolean; more?: (n: number) => string }) {
  const box = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState({ w: 0, h: 0 })
  useLayoutEffect(() => {
    const el = box.current
    if (!el) return
    const measure = () => setRoom({ w: el.clientWidth, h: el.clientHeight })
    measure()
    const watcher = new ResizeObserver(measure)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])

  const { rails: shown, hidden, scale } = arrange(rails, room)
  let place = 0
  return (
    <div ref={box} className="relative my-5 min-h-0 flex-1">
      {room.h > 0 && (
        <div className="absolute inset-0 flex flex-col justify-center">
          {shown.map(({ rail: r, height }) => (
            <section key={r.key} className="relative shrink-0">
              {r.name && (
                <h2
                  className={cx(
                    'absolute left-5 max-w-3/4 truncate text-[13px] font-medium text-ink-2 sm:left-8',
                    r.devices.length ? 'top-1' : 'bottom-[calc(50%+12px)]',
                  )}
                >
                  {r.name}
                </h2>
              )}
              <div className="grid grid-rows-1 items-center" style={{ height }}>
                <span aria-hidden="true" className="rail-in din-rail h-4" />
                {r.devices.length > 0 && (
                  <ul className="absolute inset-x-0 flex justify-center" style={{ gap: GAP * scale }}>
                    {r.devices.map((d) => (
                      <li
                        key={d.model.id}
                        className={cx('stage-in relative flex items-center justify-center', d.name && 'sm:min-w-31')}
                        style={{ '--i': place++ } as CSSProperties}
                      >
                        <Device model={d.model} scale={scale} awake={awake} />
                        {d.name && (
                          <span className="absolute top-full left-1/2 mt-1.5 -translate-x-1/2 text-xs whitespace-nowrap text-ink-2 max-sm:hidden">
                            {d.name}
                          </span>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </section>
          ))}
          {hidden > 0 && <p className="mt-1 px-5 text-[13px] text-ink-3 sm:px-8">{more?.(hidden)}</p>}
        </div>
      )}
    </div>
  )
}

function Device({ model: any, scale, awake }: { model: Model; scale: number; awake: boolean }) {
  const model = named(
    any,
    usePrefs((s) => s.lang),
  )
  const size = {
    width: (model.size.width + 2 * MARGIN) * scale,
    height: (model.size.height + 2 * MARGIN) * scale,
  }
  return (
    <span className="stage-device block" style={size}>
      <img src={deviceImage(model, awake ? SHOWCASE : DARK)} alt={model.name} {...size} />
    </span>
  )
}
