import { QueryClientProvider } from '@tanstack/react-query'
import { Code, House, type LucideIcon, RotateCcw } from 'lucide-react'
import { queryClient, useAppState } from '../api/queries'
import { usePrefs } from '../prefs'
import { wordsIn } from './words'

const PROJECT = import.meta.env.BASE_URL
const SOURCE = 'https://github.com/ubden/otcenter'

const LOOK =
  'inline-flex h-8 min-w-8 items-center justify-center gap-1.5 rounded-[8px] px-2 font-medium text-ink-2 transition-colors hover:bg-ink/5 hover:text-ink'

function Way({ icon: Icon, text }: { icon: LucideIcon; text: string }) {
  return (
    <>
      <Icon size={15} strokeWidth={1.8} aria-hidden="true" />
      <span className="max-md:sr-only">{text}</span>
    </>
  )
}

function Line() {
  const w = wordsIn(usePrefs((p) => p.lang))
  const { data } = useAppState()
  const isOut = data && !data.user
  return (
    <aside
      aria-label={w.label}
      className="flex h-9 items-center gap-2 bg-bg pr-1.5 pl-3 text-[13px] text-ink-2 max-md:border-b max-md:border-line md:pl-5.5"
    >
      <p className="min-w-0 flex-1 truncate">
        <span className="mr-2 font-semibold text-ink">{w.short}</span>
        <span className="max-sm:hidden">{isOut ? w.login : w.about}</span>
        <span className="sm:hidden">{isOut ? w.loginBrief : w.brief}</span>
      </p>
      <a href={PROJECT} className={LOOK}>
        <Way icon={House} text={w.project} />
      </a>
      <a href={SOURCE} target="_blank" rel="noreferrer" className={LOOK}>
        <Way icon={Code} text={w.source} />
      </a>
      <button
        type="button"
        onClick={() => {
          location.hash = '#/'
          location.reload()
        }}
        className={LOOK}
      >
        <Way icon={RotateCcw} text={w.again} />
      </button>
    </aside>
  )
}

/** Says that this is a demo, on a line of its own above the program, so that it covers nothing. */
export const Sign = () => (
  <QueryClientProvider client={queryClient}>
    <Line />
  </QueryClientProvider>
)
