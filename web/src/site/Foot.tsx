import { Switches } from './Header'
import { cx, DEMO, doc, EDGE, HOME, LIBRARY, Sign, SOURCE, Wall } from './ui'
import { useWords } from './words'

export function Foot() {
  const words = useWords()
  const w = words.foot
  const link = 'underline-offset-4 hover:underline'
  return (
    <Wall>
      <footer className={cx(EDGE, 'relative z-2 py-14 sm:py-16')}>
        <div className="flex flex-wrap items-start justify-between gap-x-14 gap-y-8">
          <a href={HOME} aria-label={words.head.home} className="flex items-center gap-3 rounded-lg">
            <Sign size={40} />
            <span className="text-[26px] font-semibold tracking-[-0.025em] [font-stretch:110%]">OTCenter</span>
          </a>
          <nav aria-label={w.page} className="flex flex-wrap gap-x-8 gap-y-3 text-[15px] font-medium sm:pt-2.5">
            <a href={DEMO} className={link}>
              {words.head.demo}
            </a>
            <a href={LIBRARY} className={link}>
              {words.head.library}
            </a>
            <a href={SOURCE} className={link}>
              {words.head.source}
            </a>
            <a href={`${SOURCE}/issues`} className={link}>
              {words.head.issues}
            </a>
          </nav>
        </div>
        <div className="mt-12 grid gap-x-14 gap-y-6 border-t border-line-strong pt-7 text-sm text-ink-2 md:grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)]">
          <div className="flex flex-col items-start gap-1.5">
            <p>
              {w.made}{' '}
              <a href="https://www.ubden.com" className={cx(link, 'font-semibold text-ink')}>
                Ubden®
              </a>
            </p>
            <a href="mailto:support@ubden.com" className={link}>
              support@ubden.com
            </a>
            <a href={doc('LICENSE')} className={link}>
              {w.licence}
            </a>
            <a href={`${HOME}licences/scripts.txt`} className={link}>
              {w.parts}
            </a>
          </div>
          <div>
            <p className="max-w-[82ch]">{w.marks}</p>
            <div className="mt-5 sm:-ml-2">
              <Switches />
            </div>
          </div>
        </div>
      </footer>
    </Wall>
  )
}
