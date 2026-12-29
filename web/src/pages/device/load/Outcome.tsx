import { BadgeCheck } from 'lucide-react'
import type { Job } from '../../../api/types'
import { type Key, useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { workOf } from './state'

export function endedTitle(job: Job): Key {
  const { end, code, can_return } = workOf(job)
  if (code === 'load_stopped') return 'load_stopped'
  if (end === 'done') return can_return ? 'load_done' : 'load_done_final'
  return end ? `load_${end}` : 'load_unknown'
}

/** What the board runs now, and what to do. The server has written the sentence for all that is not done. */
export function Outcome({ job }: { job: Job }) {
  const { t, text } = useI18n()
  const { end, can_return, before, text: why, code } = workOf(job)
  if (end === 'done')
    return (
      <div className="flex items-start gap-3">
        <BadgeCheck size={20} className="mt-px shrink-0 text-ok" />
        <div className="flex max-w-prose flex-col gap-3">
          <p>{t(can_return ? 'load_done_p' : 'load_done_final_p')}</p>
          <p className="font-medium">{t('load_done_check')}</p>
          {before && <p className="text-ink-2">{t('load_done_back', { n: before })}</p>}
        </div>
      </div>
    )
  if (code === 'load_stopped') return <p className="max-w-prose">{text(why)}</p>
  const lost = end !== 'unchanged' && end !== 'returned'
  return (
    <div
      role="alert"
      className={cx('flex items-start gap-3 rounded-xl px-4 py-3.5', lost ? 'bg-fault-soft' : 'bg-warn-soft')}
    >
      <Mark c={lost ? 'fault' : 'warning'} size={18} className="mt-0.5" />
      <p className="min-w-0 max-w-prose flex-1 [overflow-wrap:anywhere]">{text(why)}</p>
    </div>
  )
}
