import { Moon, Sun } from 'lucide-react'
import { usePrefs } from '../prefs'
import { cx, DEMO, EDGE, HOME, LIBRARY, Sign, SOURCE } from './ui'
import { useWords } from './words'

/** Stands on whatever is behind it: the wall of the landing page, the sheet of the library. */
export function Header({ page }: { page: 'home' | 'library' }) {
  const w = useWords().head
  const link = 'rounded-full px-3.5 py-2 text-[15px] font-medium transition-colors hover:bg-ink/9'
  return (
    <header className="relative z-5">
      <div className={cx(page === 'library' ? 'px-5 sm:px-8' : EDGE, 'flex h-16 items-center gap-2 sm:h-20')}>
        <a href={HOME} aria-label={w.home} className="mr-auto flex items-center gap-2.5 rounded-lg">
          <Sign size={30} />
          <span className="text-[19px] font-semibold tracking-[-0.02em] [font-stretch:108%]">OTCenter</span>
        </a>
        <nav aria-label={w.menu} className="flex items-center">
          <a
            href={LIBRARY}
            aria-current={page === 'library' ? 'page' : undefined}
            className={cx(link, page === 'library' && 'bg-ink/9', 'max-sm:hidden')}
          >
            {w.library}
          </a>
          <a href={DEMO} className={cx(link, 'max-sm:hidden')}>
            {w.demo}
          </a>
          <a href={SOURCE} className={cx(link, 'max-md:hidden')}>
            GitHub
          </a>
        </nav>
        <Switches />
      </div>
    </header>
  )
}

/** Language and light. */
export function Switches() {
  const w = useWords().head
  const { lang, set } = usePrefs()
  // Subscribes to the choice; what the system wants is read from the page.
  usePrefs((s) => s.theme)
  const dark = document.documentElement.dataset.theme === 'dark'
  return (
    <div className="flex items-center gap-1.5 sm:ml-2">
      <fieldset className="flex rounded-full bg-ink/9 p-1">
        <legend className="sr-only">{w.language}</legend>
        {(['tr', 'en'] as const).map((l) => (
          <button
            key={l}
            type="button"
            lang={l}
            aria-pressed={lang === l}
            aria-label={l === 'tr' ? 'Türkçe' : 'English'}
            onClick={() => set({ lang: l })}
            className={cx(
              'h-8 rounded-full px-3 text-[13px] font-semibold transition-colors',
              lang === l ? 'bg-ink text-panel' : 'text-ink-2 hover:text-ink',
            )}
          >
            {l === 'tr' ? 'TR' : 'EN'}
          </button>
        ))}
      </fieldset>
      <button
        type="button"
        aria-label={dark ? w.toLight : w.toDark}
        title={dark ? w.toLight : w.toDark}
        onClick={() => set({ theme: dark ? 'light' : 'dark' })}
        className="grid size-10 place-items-center rounded-full bg-ink/9 transition-colors hover:bg-ink/16"
      >
        {dark ? <Sun size={17} /> : <Moon size={17} />}
      </button>
    </div>
  )
}
