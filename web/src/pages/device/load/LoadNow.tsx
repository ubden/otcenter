import { Upload } from 'lucide-react'
import { useEffect, useRef } from 'react'
import { isInTheFile } from '../../../api/doubts'
import { isLoadOf, useActiveLoad, useIsMine, useLook, useRunning } from '../../../api/load'
import { queryClient, useCan, useJobs } from '../../../api/queries'
import type { Device, Job, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { Doubts } from './Check'
import { endedTitle } from './Outcome'
import { stepOf, troubleOf, workOf } from './state'
import { Fetched, Left } from './Underway'

/** Above the history of a board: the load that goes on, one that went wrong, or what keeps all of them out. */
export function LoadNow({
  device,
  versions,
  onImport,
  onOpen,
}: {
  device: Device
  versions: Version[]
  onImport?: () => void
  onOpen: (v: Version, job?: Job) => void
}) {
  const { t, text, ago } = useI18n()
  const engineer = useCan('engineer')
  const active = useActiveLoad(device.id)
  const running = useRunning(device.id, true).data
  const trouble = troubleOf(useJobs().data?.filter(isLoadOf(device.id)) ?? [], running, Date.now())
  const look = useLook(device.id, versions[0]?.id, { on: engineer && !active, watch: true })
  const shared = look.data?.doubts.filter((d) => !isInTheFile(d)) ?? []
  // The versions below were looked at while something else was in the way, or while nothing was.
  const state = look.data && shared.map((d) => d.code).join()
  const before = useRef(state)
  useEffect(() => {
    if (state === undefined || state === before.current) return
    if (before.current !== undefined) queryClient.invalidateQueries({ queryKey: ['load', device.id] })
    before.current = state
  }, [state, device.id])

  const versionOf = (job: Job) => versions.find((v) => v.id === workOf(job).version)
  if (active) {
    const v = versionOf(active)
    return <Going job={active} onOpen={v && (() => onOpen(v, active))} />
  }
  const again = engineer && trouble && !shared.length && versionOf(trouble)
  const lost = trouble && workOf(trouble).end === 'unknown'
  return (
    <div className="mb-7 flex flex-col gap-4 empty:hidden">
      {trouble && (
        <div className={cx('flex items-start gap-3 rounded-xl px-4 py-3.5', lost ? 'bg-fault-soft' : 'bg-warn-soft')}>
          <Mark c={lost ? 'fault' : 'warning'} size={18} className="mt-0.5" />
          <div className="min-w-0 max-w-prose flex-1">
            <p className="font-semibold">
              v{workOf(trouble).number} · {t(endedTitle(trouble))}
              {trouble.finished_at && (
                <span className="ml-2.5 text-[13px] font-normal text-ink-2">{ago(trouble.finished_at)}</span>
              )}
            </p>
            <p className="mt-0.5 [overflow-wrap:anywhere]">{text(workOf(trouble).text)}</p>
            {again && (
              <Button small className="mt-3" onClick={() => onOpen(again)}>
                {t('load_again')}
              </Button>
            )}
          </div>
        </div>
      )}
      {shared.length > 0 && (
        <div className="border-l-2 border-line-strong pl-4">
          <p className="font-medium">{t('load_blocked')}</p>
          <Doubts list={shared} className="mt-0.5 text-ink-2" />
          {onImport && shared.some((d) => d.code === 'load_unknown_program') && (
            <Button small className="mt-2.5" onClick={onImport}>
              <Upload size={14} />
              {t('import_files')}
            </Button>
          )}
        </div>
      )}
      <ErrorNote error={look.data ? undefined : look.error} />
      {!engineer && <p className="text-[13px] text-ink-3">{t('load_role')}</p>}
    </div>
  )
}

function Going({ job, onOpen }: { job: Job; onOpen: (() => void) | undefined }) {
  const { t } = useI18n()
  const step = stepOf(job)
  const mine = useIsMine(job)
  const waits = step === 'ready' && mine
  return (
    <section className="mb-7 flex flex-wrap items-center gap-x-8 gap-y-3 border-y border-line py-4">
      <div className="min-w-0 flex-1 basis-64">
        <h3 className="font-semibold">{t('load_now', { n: workOf(job).number })}</h3>
        <p className="text-ink-2" role="status">
          {t(`load_step_${step}`)}
        </p>
        {step === 'fetching' && (
          <div className="mt-2.5">
            <Fetched job={job} />
          </div>
        )}
        {step === 'ready' && <Left job={job} />}
      </div>
      {onOpen && (
        <Button variant={waits ? 'primary' : 'plain'} onClick={onOpen}>
          {t(waits ? 'load_decide' : 'load_open')}
        </Button>
      )}
    </section>
  )
}
