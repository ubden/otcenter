import { ArrowUpRight, Download } from 'lucide-react'
import { useEffect, useMemo, useRef, useState } from 'react'
import { ENDINGS, latestRelease, type Release, type System, systemOf } from '../downloads'
import { cx, doc, EDGE, LEAD, SMALL, SOURCE, TITLE } from '../ui'
import { useLang, useWords } from '../words'
import { useSeen } from './parts'

const GUIDES: Record<System, string> = {
  windows: 'docs/kurulum.md',
  linux: 'docs/kurulum-linux-mac.md#linux',
  mac: 'docs/kurulum-linux-mac.md#mac',
}

/** The files of the latest release. GitHub is asked when somebody comes near. */
export function DownloadScene() {
  const w = useWords().download
  const lang = useLang()
  const here = useRef<HTMLElement>(null)
  const isNear = useSeen(here, '500px')
  // `undefined` until GitHub has answered, `null` while nothing is published.
  const [release, setRelease] = useState<Release | null | 'failed'>()
  useEffect(() => {
    if (isNear) latestRelease().then(setRelease, () => setRelease('failed'))
  }, [isNear])
  const own = useMemo(() => systemOf(navigator.userAgent), [])
  const there = release && release !== 'failed' ? release : undefined
  const size = (bytes: number) =>
    `${(bytes / 1e6).toLocaleString(lang, { maximumFractionDigits: bytes < 1e7 ? 1 : 0 })} MB`
  const systems = (Object.keys(ENDINGS) as System[]).sort((a, b) => Number(b === own) - Number(a === own))
  return (
    <section ref={here} id="indir" aria-labelledby="indir-baslik" className="scroll-mt-6 bg-panel py-20 sm:py-28">
      <div className={EDGE}>
        <h2 id="indir-baslik" className={TITLE}>
          {w.title}
        </h2>
        <p aria-live="polite" className={cx(LEAD, 'mt-6 min-h-[3em] max-w-[62ch]')}>
          {there
            ? w.there(there.version)
            : release === null
              ? w.none
              : release === 'failed' && (
                  <>
                    {w.failed}{' '}
                    <a href={`${SOURCE}/releases`} className="text-accent underline-offset-4 hover:underline">
                      {w.releases}
                    </a>
                  </>
                )}
        </p>
        <div className="mt-10 grid gap-x-14 gap-y-14 lg:grid-cols-3">
          {systems.map((system) => (
            <div key={system}>
              <h3 className="text-[22px] font-semibold tracking-[-0.015em]">{w.systems[system]}</h3>
              <p className="mt-2 text-ink-2 lg:min-h-[6em]">{w.about[system]}</p>
              <ul className="mt-5 border-t border-line-strong">
                {ENDINGS[system].map(([kind, ending]) => {
                  const file = there?.files[kind]
                  const [name, whom] = w.files[kind]
                  return (
                    <li key={kind} className="flex min-h-18 items-center gap-4 border-b border-line py-3">
                      <span className="mr-auto">
                        <span className="block font-medium">{name}</span>
                        <span className="block text-sm text-ink-2">{whom}</span>
                      </span>
                      {file ? (
                        <a href={file.url} aria-label={w.get(name, whom)} className={SMALL}>
                          <Download size={16} />
                          {size(file.size)}
                        </a>
                      ) : (
                        <span className="font-mono text-[13px] text-ink-3">
                          {ending.replace(/^.*?(\.[a-z.]+)$/, '$1')}
                        </span>
                      )}
                    </li>
                  )
                })}
              </ul>
              <a
                href={doc(GUIDES[system])}
                className="group mt-4 inline-flex items-center gap-1.5 py-1.5 text-accent hover:underline"
              >
                {w.guide[system]}
                <ArrowUpRight size={15} />
              </a>
            </div>
          ))}
        </div>
      </div>
    </section>
  )
}
