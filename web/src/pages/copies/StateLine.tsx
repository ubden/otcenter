import { ArrowRight } from 'lucide-react'
import { Link } from 'react-router'
import { useCopies } from '../../api/copies'
import { useCan } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { Mark, STATE_COLOR } from '../../ui/device'
import { summaryOf } from './state'

/** Whether the backups lie a second time somewhere, in one line for the first page. */
export function CopyStateLine({ className }: { className?: string }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const admin = useCan('admin')
  const targets = useCopies().data
  if (!targets) return null
  const { mark, key, values } = summaryOf(targets)
  const bad = mark === 'fault' || mark === 'warning'
  const none = !targets.length
  return (
    <p className={cx('flex flex-wrap items-center gap-x-2 gap-y-1', className)}>
      <Mark c={mark} />
      <span className={bad ? cx('font-medium', STATE_COLOR[mark]) : 'text-ink-2'}>{t(key, values)}</span>
      {(none ? admin : engineer) && (
        <Link
          to="/ayarlar/ikinci-kopya"
          viewTransition
          className="group ml-1 inline-flex min-h-8 items-center gap-1 text-[13px] font-medium hover:underline"
        >
          {t(none ? 'copy_line_add' : 'copy_line_open')}
          <ArrowRight size={14} className="transition-transform group-hover:translate-x-0.5" />
        </Link>
      )}
    </p>
  )
}
