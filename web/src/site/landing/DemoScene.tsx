import { ArrowUpRight, Play } from 'lucide-react'
import { useState } from 'react'
import type { Lang } from '../../prefs'
import wall from '../data/wall.json'
import { cx, DEMO, EDGE, LEAD, PRIMARY, SMALL, TITLE, Wall } from '../ui'
import { useLang, useWords } from '../words'

/** The pictures are made by another script, and the English one may not be there yet. */
const STILLS = import.meta.glob<string>('../../../../docs/gorsel/ekran-genel-bakis*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
})
const stillIn = (lang: Lang) => {
  const ending = (end: string) => Object.entries(STILLS).find(([path]) => path.endsWith(`genel-bakis${end}`))?.[1]
  return (lang === 'en' && ending('-en.webp')) || ending('.webp')
}

/** The button that was pressed is gone; whoever uses the keyboard goes on inside. */
const enter = (frame: HTMLIFrameElement | null) => frame?.focus({ preventScroll: true })

/** The program in a window. It is fetched only when somebody starts it. */
export function DemoScene() {
  const w = useWords().demo
  const picture = stillIn(useLang())
  const [started, setStarted] = useState(false)
  return (
    <Wall id="demo" aria-labelledby="demo-baslik" className="py-20 sm:py-28 xl:py-32">
      <div className={cx(EDGE, 'relative z-2')}>
        <div className="flex flex-wrap items-end justify-between gap-x-14 gap-y-6">
          <div className="max-w-[64ch]">
            <h2 id="demo-baslik" className={TITLE}>
              {w.title}
            </h2>
            <p className={cx(LEAD, 'mt-5')}>{w.lead}</p>
          </div>
          <a href={DEMO} className={SMALL}>
            {w.full}
            <ArrowUpRight size={16} />
          </a>
        </div>
        <div className="site-window mt-10 sm:mt-14">
          <div className="flex h-11 items-center gap-3 px-4">
            <span className="truncate font-mono text-[13px] text-ink-2">ubden.github.io{DEMO}</span>
          </div>
          <div className="relative aspect-[16/9.4] max-h-[86vh] w-full overflow-hidden bg-[#0f181d] max-sm:aspect-[3/4.6]">
            {started ? (
              <iframe
                ref={enter}
                src={`${DEMO}#/`}
                title={w.frame}
                allow="fullscreen"
                className="absolute inset-0 size-full border-0"
              />
            ) : (
              <button
                type="button"
                onClick={() => setStarted(true)}
                className="group absolute inset-0 grid size-full place-items-center"
              >
                {picture ? (
                  <img
                    src={picture}
                    alt={w.still}
                    loading="lazy"
                    className="absolute inset-0 size-full object-cover object-left-top opacity-55 transition-opacity duration-300 group-hover:opacity-75"
                  />
                ) : (
                  <Waiting />
                )}
                <span className={cx(PRIMARY, 'relative shadow-pop group-hover:bg-ink/90')}>
                  <Play size={16} fill="currentColor" />
                  {w.start}
                </span>
              </button>
            )}
          </div>
        </div>
      </div>
    </Wall>
  )
}

/** Stands in the window while there is no picture of the demo: the devices with their lamps out. */
function Waiting() {
  return (
    <span
      aria-hidden="true"
      className="absolute inset-0 flex items-end justify-center gap-[1.2%] px-[4%] pb-[9%] opacity-40"
    >
      {wall.map((d) => (
        <img
          key={d.id}
          src={`data:image/svg+xml,${encodeURIComponent(d.dark)}`}
          alt=""
          className="h-auto min-w-0"
          style={{ width: `${(d.w / 1200) * 100}%` }}
        />
      ))}
    </span>
  )
}
