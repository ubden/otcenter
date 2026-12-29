import type { ReactNode } from 'react'
import { useI18n } from '../../i18n'
import { usePrefs } from '../../prefs'
import { StageSurface } from '../../ui/stage'

/** The way into the program: the plant on a stage, and beside it the sheet that asks. */
export function Frame({ stage, children }: { stage: ReactNode; children: ReactNode }) {
  return (
    <div className="flex min-h-full flex-col bg-sheet lg:h-full lg:flex-row print:hidden">
      <StageSurface className="flex shrink-0 flex-col max-lg:h-[40dvh] max-lg:min-h-64 lg:min-w-0 lg:flex-1">
        <div className="relative z-2 flex min-h-0 flex-1 flex-col max-lg:pb-6 lg:pr-7">{stage}</div>
      </StageSurface>
      <main className="relative z-3 flex flex-1 flex-col bg-sheet max-lg:-mt-6 max-lg:rounded-t-[24px] lg:w-[46%] lg:max-w-[640px] lg:flex-none lg:-ml-7 lg:overflow-y-auto lg:rounded-l-[28px]">
        <Language />
        <div className="m-auto w-full max-w-lg px-6 pt-2 pb-12 sm:px-10">{children}</div>
      </main>
    </div>
  )
}

function Language() {
  const { t } = useI18n()
  const { lang, set } = usePrefs()
  const [other, name] = lang === 'tr' ? (['en', 'English'] as const) : (['tr', 'Türkçe'] as const)
  return (
    <button
      type="button"
      lang={other}
      aria-label={`${t('language')}: ${name}`}
      onClick={() => set({ lang: other })}
      className="m-3 h-9 self-end rounded-[10px] px-3 text-[13px] font-medium text-ink-2 transition-colors hover:bg-raised hover:text-ink sm:m-5"
    >
      {name}
    </button>
  )
}
