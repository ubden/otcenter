import { ChevronDown } from 'lucide-react'
import type { DataGap } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { shownPath } from './names'
import { sortedGaps } from './state'

/** Files that stayed on the panel, with the reason for each kind of them. */
export function Gaps({ gaps }: { gaps: DataGap[] }) {
  const { t } = useI18n()
  if (!gaps.length) return null
  return (
    <ul className="divide-y divide-line border-y border-line">
      {sortedGaps(gaps).map((g) => (
        <li key={g.reason}>
          <details className="group">
            <summary className="flex list-none items-start gap-3 py-2.5 text-[13px] [&::-webkit-details-marker]:hidden">
              <span className="min-w-0 flex-1">
                <span className="font-medium">{t('data_gap_n', { n: g.count })}</span>{' '}
                <span className="text-ink-2">{t(`data_gap_${g.reason}`)}</span>
              </span>
              <ChevronDown
                size={15}
                aria-hidden="true"
                className="mt-0.5 shrink-0 text-ink-3 transition-transform group-open:rotate-180"
              />
            </summary>
            <ul className="max-h-48 overflow-y-auto pb-3 font-mono text-[13px] text-ink-2">
              {g.files.map((f) => (
                <li key={f} className="py-0.5 wrap-anywhere">
                  {shownPath(f)}
                </li>
              ))}
              {g.count > g.files.length && (
                <li className="py-0.5 font-sans text-ink-3">{t('data_more_n', { n: g.count - g.files.length })}</li>
              )}
            </ul>
          </details>
        </li>
      ))}
    </ul>
  )
}
