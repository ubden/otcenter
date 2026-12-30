import type { PointerEvent, ReactNode, Ref } from 'react'

/*
 * The page has its own few helpers although `ui/` has the same: those come with the whole
 * dictionary of the program, and the first screen has to be there at once.
 */

export const cx = (...list: (string | false | null | undefined)[]) => list.filter(Boolean).join(' ')

/** Whether the person asked for no motion. */
export const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches

export const HOME = import.meta.env.BASE_URL
export const LIBRARY = `${HOME}kutuphane/`
export const DEMO = `${HOME}demo/`
export const SOURCE = 'https://github.com/ubden/otcenter'
export const doc = (path: string) => `${SOURCE}/blob/main/${path}`

/** The largest type of the page. */
export const HERO =
  'text-[clamp(34px,4.5vw,66px)] leading-[1.02] font-[640] tracking-[-0.034em] [font-stretch:114%] text-balance'
export const TITLE =
  'text-[clamp(30px,3.9vw,56px)] leading-[1.04] font-[630] tracking-[-0.031em] [font-stretch:113%] text-balance'
export const LEAD = 'text-[clamp(16px,1.25vw,19px)] leading-[1.5] text-ink-2 text-pretty'
/** The edge of the page, the same for every section. */
export const EDGE = 'mx-auto w-full max-w-[1480px] px-5 sm:px-8 xl:px-12'

const PILL =
  'inline-flex h-12 shrink-0 items-center justify-center gap-2.5 rounded-full px-6 text-[15px] font-medium whitespace-nowrap transition-[background-color,transform] active:scale-[0.98]'
export const PRIMARY = `${PILL} bg-ink text-panel hover:bg-ink/86`
export const SECOND = `${PILL} bg-ink/9 hover:bg-ink/16`
export const SMALL =
  'inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-full bg-ink/9 px-4.5 text-sm font-medium whitespace-nowrap transition-[background-color,transform] hover:bg-ink/16 active:scale-[0.98] disabled:pointer-events-none disabled:opacity-45'
/** One that has to wait is `aria-disabled`: a disabled button would lose the focus of the keyboard. */
export const SMALL_PRIMARY =
  'inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-full bg-ink px-4.5 text-sm font-medium whitespace-nowrap text-panel transition-[background-color,transform] hover:bg-ink/86 active:scale-[0.98] aria-disabled:pointer-events-none aria-disabled:opacity-45'

/** The lit cabinet wall, dark in both themes. */
export function Wall({
  children,
  className,
  alert,
  ref,
  ...rest
}: {
  children: ReactNode
  className?: string
  /** Something needs a person: healthy devices step back into the shade. */
  alert?: boolean
  ref?: Ref<HTMLElement>
  id?: string
  'aria-labelledby'?: string
}) {
  const follow = (e: PointerEvent<HTMLElement>) => {
    const box = e.currentTarget.getBoundingClientRect()
    e.currentTarget.style.setProperty('--mx', `${e.clientX - box.left}px`)
    e.currentTarget.style.setProperty('--my', `${e.clientY - box.top}px`)
  }
  return (
    <section
      ref={ref}
      data-theme="dark"
      data-alert={alert}
      className={cx('stage relative overflow-hidden', className)}
      onPointerMove={follow}
      {...rest}
    >
      <span aria-hidden="true" className="site-plate" />
      <span aria-hidden="true" className="stage-torch" />
      {children}
    </section>
  )
}

export type State = 'ok' | 'offline' | 'warning' | 'waiting'
const COLOR: Record<State, string> = {
  ok: 'text-ok',
  offline: 'text-offline',
  warning: 'text-warn',
  waiting: 'text-ink-3',
}

/** The states of the program: each has its own shape, so colour is never the only signal. */
export function Mark({ state, size = 14, className }: { state: State; size?: number; className?: string }) {
  return (
    <svg
      viewBox="0 0 16 16"
      width={size}
      height={size}
      className={cx('shrink-0', COLOR[state], className)}
      aria-hidden="true"
    >
      {state === 'ok' && <circle cx="8" cy="8" r="4" fill="currentColor" />}
      {state === 'offline' && (
        <path
          d="M8 2a6 6 0 1 1 0 12A6 6 0 0 1 8 2ZM3.8 12.2 12.2 3.8"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
        />
      )}
      {state === 'warning' && (
        <>
          <path d="M8 1.2 15.4 14.6H.6Z" fill="currentColor" />
          <path d="M8 6v4.2M8 11.8v1.4" stroke="var(--panel)" strokeWidth="1.7" />
        </>
      )}
      {state === 'waiting' && (
        <circle cx="8" cy="8" r="4.6" fill="none" stroke="currentColor" strokeWidth="1.8" strokeDasharray="2.6 2.2" />
      )}
    </svg>
  )
}

/** The sign of the program, the same as its icon. */
export function Sign({ size = 28 }: { size?: number }) {
  return (
    <svg viewBox="0 0 32 32" width={size} height={size} aria-hidden="true" className="shrink-0">
      <rect width="32" height="32" rx="7" fill="#2456C7" />
      <g fill="none" stroke="#fff" strokeWidth="2.4">
        <rect x="7" y="8" width="7" height="16" rx="1.2" />
        <rect x="18" y="8" width="7" height="9" rx="1.2" />
        <path d="M14 20.5h7.5V17" />
      </g>
      <circle cx="10.5" cy="12" r="1.4" fill="#7CF0A6" />
    </svg>
  )
}
