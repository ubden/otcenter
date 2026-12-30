import { ArrowUpRight, Play } from 'lucide-react'
import { useState } from 'react'
import { Header } from '../Header'
import { cx, DEMO, EDGE, HERO, LEAD, LIBRARY, PRIMARY, SECOND, SOURCE, Wall } from '../ui'
import { useWords } from '../words'
import { CabinetWall } from './CabinetWall'

export function Hero() {
  const { hero: w, head } = useWords()
  const [trouble, setTrouble] = useState(false)
  return (
    <Wall alert={trouble} aria-labelledby="what">
      <Header page="home" />
      <div className={cx(EDGE, 'relative z-2 pt-4 pb-10 sm:pt-3 sm:pb-11')}>
        <CabinetWall onTrouble={setTrouble}>
          <h1 id="what" className={HERO}>
            {w.title}
          </h1>
          <p className={cx(LEAD, 'mt-5 max-w-[80ch]')}>{w.lead}</p>
          <div className="mt-7 flex flex-wrap gap-2.5">
            <a href={DEMO} className={cx(PRIMARY, 'max-sm:px-4')}>
              <Play size={16} fill="currentColor" />
              {w.demo}
            </a>
            <a href={SOURCE} className={cx(SECOND, 'max-sm:px-4')}>
              {w.source}
              <ArrowUpRight size={17} className="max-sm:hidden" />
            </a>
            {/* A phone has no room for the links of the header. */}
            <a href={LIBRARY} className={cx(SECOND, 'max-sm:px-4 sm:hidden')}>
              {head.library}
            </a>
          </div>
          <p className="mt-5 max-w-[92ch] text-sm text-ink-2">
            {w.status}{' '}
            <a href="#durum" className="text-ink underline underline-offset-3">
              {w.statusLink}
            </a>
          </p>
        </CabinetWall>
      </div>
    </Wall>
  )
}
