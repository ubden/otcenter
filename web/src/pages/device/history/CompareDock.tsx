import { ArrowRight, X } from 'lucide-react'
import { useEffect } from 'react'
import { Link } from 'react-router'
import { useCompared } from '../../../api/queries'
import type { Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { IconButton } from '../../../ui/base'
import { STAGE_PRIMARY } from '../../../ui/stage'
import { type Places, shortName, touchedBy } from './life'

const NAMES = 3

/** What was chosen on the line, and the way to the difference. */
export function CompareDock({
  pair: [older, newer],
  places,
  onClear,
}: {
  /** In the order of their age; the second is missing while only one is chosen. */
  pair: [Version, Version?]
  places: Places | undefined
  onClear: () => void
}) {
  const { t } = useI18n()
  const { data } = useCompared(newer?.id ?? '', newer && older.id)
  const names = data && touchedBy(data, places).map((x) => shortName(x.key))
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !document.querySelector('dialog[open]')) onClear()
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [onClear])
  return (
    <div
      data-theme="dark"
      className="dock-in sticky bottom-4 z-20 mt-4 flex w-fit max-w-full items-center gap-3 rounded-full border border-line bg-panel py-1.5 pr-1.5 pl-5 text-ink shadow-pop"
    >
      <p role="status" className="min-w-0">
        <span className="font-semibold whitespace-nowrap tabular-nums">
          v{older.number}
          {newer && ` → v${newer.number}`}
        </span>
        <span className="ml-2.5 text-[13px] text-ink-2">
          {!newer
            ? t('choose_second')
            : names &&
              (names.length
                ? `${names.slice(0, NAMES).join(', ')}${names.length > NAMES ? ` ${t('and_more', { n: names.length - NAMES })}` : ''}`
                : t('compare_equal'))}
        </span>
      </p>
      {newer && (
        <Link
          to={`/cihaz/${newer.device_id}/surum/${newer.id}?eski=${older.id}`}
          viewTransition
          className={STAGE_PRIMARY}
        >
          {t('compare')}
          <ArrowRight size={16} />
        </Link>
      )}
      <IconButton label={t('choose_clear')} className="size-9 rounded-full" onClick={onClear}>
        <X size={16} />
      </IconButton>
    </div>
  )
}
