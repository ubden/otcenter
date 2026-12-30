import { CircleArrowUp } from 'lucide-react'
import { useCan, useUpdate } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'

/** There is something newer. Nothing is wrong, so it has no colour. */
export const NewerSign = ({ className }: { className?: string }) => (
  <CircleArrowUp size={16} strokeWidth={2} aria-hidden="true" className={cx('shrink-0', className)} />
)

/** A quiet mark for administrators in the entry of the settings. */
export function UpdateMark() {
  const { t } = useI18n()
  const admin = useCan('admin')
  const found = useUpdate(admin).data?.found
  if (!admin || !found) return
  return (
    <span title={t('update_there', { version: found.version })} className="ml-auto">
      <NewerSign />
      <span className="sr-only">{t('update_there', { version: found.version })}</span>
    </span>
  )
}
