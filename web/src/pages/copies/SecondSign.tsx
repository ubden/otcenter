import { CopyCheck } from 'lucide-react'
import type { Second } from '../../api/copied'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'

/** Beside a version or the image of a card: whether a second copy holds it too. */
export function SecondSign({ at, className }: { at: Second | null | undefined; className?: string }) {
  const { t } = useI18n()
  if (!at) return null
  const { there, waiting } = at
  const title = [
    there.length && t('copy_has_at', { way: there.join(', ') }),
    waiting.length && t('copy_waits_at', { way: waiting.join(', ') }),
  ]
    .filter(Boolean)
    .join('\n')
  return (
    <span title={title} className={cx('inline-flex items-center gap-1', !there.length && 'text-ink-3', className)}>
      {there.length > 0 && <CopyCheck size={13} aria-hidden="true" />}
      {t(there.length ? 'copy_has' : 'copy_waits')}
    </span>
  )
}
