import type { ReactNode, Ref } from 'react'
import { useI18n } from '../i18n'
import { cx } from './base'

/**
 * The lit cabinet wall on which devices stand. It is dark in both themes, so that lamps
 * and metal show, and a soft light follows the pointer.
 */
export function StageSurface({
  children,
  className,
  alert,
  morph = true,
  ref,
}: {
  children: ReactNode
  className?: string
  /** Something needs a person: healthy devices step back into the shade. */
  alert?: boolean
  /** Flows into the stage of the next page. Only one stage at a time may do this. */
  morph?: boolean
  ref?: Ref<HTMLElement>
}) {
  return (
    <section
      ref={ref}
      data-theme="dark"
      data-alert={alert}
      className={cx('stage relative overflow-hidden', className)}
      style={morph ? ({ '--stage-name': 'stage' } as React.CSSProperties) : undefined}
      onPointerMove={(e) => {
        const box = e.currentTarget.getBoundingClientRect()
        e.currentTarget.style.setProperty('--mx', `${e.clientX - box.left}px`)
        e.currentTarget.style.setProperty('--my', `${e.clientY - box.top}px`)
      }}
    >
      <span aria-hidden="true" className="stage-torch" />
      {children}
    </section>
  )
}

/** The stage while its devices are on their way, already as high as it will be. */
export function StageLoading({ className }: { className?: string }) {
  const { t } = useI18n()
  return (
    <StageSurface className={className} morph={false}>
      <div role="status" aria-label={t('loading')} className="relative z-2 flex flex-col gap-3 px-5 pt-9 sm:px-8">
        <span className="skeleton h-4 w-32 rounded-md" />
        <span className="skeleton h-10 w-[min(26rem,80%)] rounded-xl" />
      </div>
    </StageSurface>
  )
}

/** Round buttons and links that belong on a stage. */
export const STAGE_ACTION =
  'inline-flex h-10 shrink-0 items-center gap-2 rounded-full bg-ink/10 px-4.5 font-medium whitespace-nowrap transition-[background-color,transform] hover:bg-ink/18 active:scale-[0.98] disabled:opacity-50 aria-disabled:cursor-progress aria-disabled:opacity-50'
export const STAGE_PRIMARY =
  'inline-flex h-10 shrink-0 items-center gap-2 rounded-full bg-ink px-4.5 font-medium whitespace-nowrap text-panel transition-[background-color,transform] hover:bg-ink/88 active:scale-[0.98] disabled:opacity-50 aria-disabled:cursor-progress aria-disabled:opacity-50'
/** The largest type of the program: the name of a device, the state of the plant. */
export const DISPLAY = 'text-[clamp(28px,3.4vw,44px)] leading-[1.08] font-[620] tracking-[-0.028em] [font-stretch:112%]'
