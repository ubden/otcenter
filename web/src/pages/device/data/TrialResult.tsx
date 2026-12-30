import { Check } from 'lucide-react'
import type { DataTrial } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Mark } from '../../../ui/device'
import { fileSize } from '../history/words'
import { Gaps } from './Gaps'
import { shownPath } from './names'
import { verdictOf } from './state'

/** What the panel has shown. Recipes are named, so that somebody sees whether they are the right ones. */
export function TrialResult({ found, words }: { found: DataTrial; words: boolean }) {
  const { t, locale } = useI18n()
  const verdict = verdictOf(found)
  const more = found.recipes - found.first_recipes.length
  return (
    <div className="flex flex-col gap-3 border-t border-line pt-4">
      <div className="flex gap-2.5">
        <span className="grid h-5.5 w-4 shrink-0 place-items-center">
          {verdict === 'good' ? (
            <Check size={16} strokeWidth={2.4} aria-hidden="true" />
          ) : (
            <Mark c="warning" size={16} />
          )}
        </span>
        <div className="min-w-0">
          <p className="font-medium">
            {verdict === 'nothing'
              ? t('data_t_nothing')
              : t('data_t_found', { r: found.recipes, l: found.logs, size: fileSize(found.bytes, locale) })}
          </p>
          <p className="text-[13px] text-ink-2">
            {verdict === 'nothing'
              ? t('data_t_nothing_p')
              : verdict === 'no_recipes'
                ? t(words ? 'data_t_no_recipes' : 'data_t_no_recipes_weintek')
                : t('data_t_good', { ms: found.latency_ms })}
          </p>
        </div>
      </div>
      {!!found.recipes && (
        <div>
          <p className="text-[13px] font-medium text-ink-2">{t('data_t_recipes')}</p>
          <ul className="mt-1 font-mono text-[13px]">
            {found.first_recipes.map((x) => (
              <li key={x} className="py-0.5 wrap-anywhere">
                {shownPath(x)}
              </li>
            ))}
          </ul>
          {more > 0 && <p className="text-[13px] text-ink-3">{t('data_more_n', { n: more })}</p>}
        </div>
      )}
      <Gaps gaps={found.gaps} />
    </div>
  )
}
