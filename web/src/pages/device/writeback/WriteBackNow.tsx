import { useCan, useJobs } from '../../../api/queries'
import type { Device, Job, Version } from '../../../api/types'
import { isWriteBackOf, useActiveWriteBack } from '../../../api/writeback'
import { useI18n } from '../../../i18n'
import { Button, cx, DriverSays } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { endOf, troubleOf, workOf } from './state'

/** Above the history: the restore that goes on, or the last one while it still needs a person. */
export function WriteBackNow({
  device,
  onOpen,
}: {
  device: Device
  onOpen: (open: { version: Pick<Version, 'id' | 'number'>; job?: Job }) => void
}) {
  const { t, ago } = useI18n()
  const engineer = useCan('engineer')
  const active = useActiveWriteBack(device.id)
  const last = troubleOf(useJobs().data?.filter(isWriteBackOf(device.id)) ?? [], Date.now())
  const job = active ?? last
  if (!job) return null
  const { version, number, phase } = workOf(job)
  const end = endOf(job)
  const lost = !active && end.mark === 'fault'
  return (
    <div
      role={active ? 'status' : undefined}
      className={cx(
        'mb-7 flex items-start gap-3 rounded-xl px-4 py-3.5',
        active ? 'bg-raised' : lost ? 'bg-fault-soft' : 'bg-warn-soft',
      )}
    >
      <Mark c={active ? 'unknown' : end.mark} size={18} className="mt-0.5" />
      <div className="min-w-0 max-w-prose flex-1">
        <p className="font-semibold">
          v{number} · {t(active ? `wb_${phase}` : end.title)}
          {job.finished_at && <span className="ml-2.5 text-[13px] font-normal text-ink-2">{ago(job.finished_at)}</span>}
        </p>
        <p className="mt-0.5">{t(active ? `wb_${phase}_p` : end.text)}</p>
        {!active && <DriverSays kind={job.error_kind ?? 'io'} words={job.error_text} />}
        {engineer && (
          <Button
            small
            className="mt-3"
            onClick={() => onOpen({ version: { id: version, number }, job: active ?? undefined })}
          >
            {t(active ? 'load_open' : 'load_again')}
          </Button>
        )}
      </div>
    </div>
  )
}
