import { useBackupJob, useBackups } from '../../../api/queries'
import type { Device, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'

/** More steps than this are shown as a bar instead of one field for each. */
const FIELDS = 60

/** The upper end of the line: the last look at the device, or the version that is being read now. */
export function Reading({ device, lane, indent }: { device: Device; lane: number; indent: number }) {
  const { t, ago } = useI18n()
  const state = useBackups().get(device.id)
  const job = useBackupJob(device.id)
  const looked = Math.max(state?.checked_at ?? 0, state?.verified_at ?? 0)
  return (
    <div className="relative flex min-h-10 items-center" style={{ paddingLeft: indent + 12 }}>
      <span
        aria-hidden="true"
        className="absolute top-1/2 bottom-0 w-0.5 -translate-x-1/2 bg-line-strong"
        style={{ left: lane }}
      />
      <span
        aria-hidden="true"
        className={cx('absolute top-1/2 h-0.5 w-5 -translate-1/2 rounded-full', job ? 'bg-accent' : 'bg-ink')}
        style={{ left: lane }}
      />
      {job ? (
        <Progress job={job} />
      ) : (
        <p className="text-[13px] text-ink-2">
          <span className="font-semibold text-ink">{t('now')}</span>
          {looked > 0 && <span className="ml-2.5">{t('looked', { t: ago(looked) })}</span>}
        </p>
      )}
    </div>
  )
}

export function Progress({ job }: { job: Job }) {
  const { t } = useI18n()
  const share = job.total ? job.done / job.total : 0
  return (
    <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-4 gap-y-1 py-2">
      <p className="min-w-52 text-[13px]" role="status">
        <span className="font-medium">{t(job.state === 'queued' ? 'job_queued' : 'backup_running')}</span>
        {job.step && <span className="ml-2 font-mono text-ink-2">{job.step}</span>}
      </p>
      <div
        role="progressbar"
        aria-label={t('backup_running')}
        aria-valuenow={Math.round(share * 100)}
        className="flex h-3 max-w-96 min-w-40 flex-1 gap-0.5"
      >
        {job.total > 0 && job.total <= FIELDS ? (
          Array.from({ length: job.total }, (_, i) => (
            <span
              key={i}
              className={cx('min-w-0 flex-1 rounded-[2px] transition-colors', i < job.done ? 'bg-ink' : 'hatched')}
            />
          ))
        ) : (
          <span className="w-full overflow-hidden rounded-[2px] bg-line">
            <span
              className="block h-full origin-left bg-ink transition-transform"
              style={{ transform: `scaleX(${share})` }}
            />
          </span>
        )}
      </div>
      {!!job.total && (
        <span className="text-[13px] text-ink-2 tabular-nums">
          {job.done} / {job.total}
        </span>
      )}
    </div>
  )
}
