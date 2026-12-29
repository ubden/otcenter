import { Cpu, Upload } from 'lucide-react'
import { ApiError } from '../../../api/client'
import { isInTheFile } from '../../../api/doubts'
import { useActiveLoad, useLook, useRunning } from '../../../api/load'
import { useCan } from '../../../api/queries'
import type { Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button } from '../../../ui/base'

/**
 * Beside a version of the history: the way into the board, or why its file does not fit. What
 * keeps every version out of the board is said once above the list.
 */
export function LoadHere({ v, near, onLoad }: { v: Version; near: boolean; onLoad: (v: Version) => void }) {
  const { t, error } = useI18n()
  const engineer = useCan('engineer')
  const busy = !!useActiveLoad(v.device_id)
  const runs = useRunning(v.device_id, true).data?.version === v.id
  const look = useLook(v.device_id, v.id, { on: near && engineer && !busy && !runs }).data
  const reason = busy ? undefined : look?.doubts.find(isInTheFile)
  if (runs || reason?.code === 'load_same_program')
    return (
      <p className="mx-3 my-2.5 inline-flex items-center gap-1.5 text-[13px] font-medium">
        <Cpu size={14} />
        {t('load_runs_here')}
      </p>
    )
  if (!look || busy) return null
  if (reason)
    return (
      <p className="max-w-prose basis-full px-3 pb-2.5 text-[13px] text-ink-3 [overflow-wrap:anywhere]">
        {reason.code === 'load_no_program' ? t('load_row_none') : error(new ApiError(409, reason.code, reason.detail))}
      </p>
    )
  if (look.doubts.length) return null
  return (
    <Button small className="mx-3 my-2.5 max-md:mt-0" onClick={() => onLoad(v)}>
      <Upload size={14} />
      {t('load_button')}
    </Button>
  )
}
