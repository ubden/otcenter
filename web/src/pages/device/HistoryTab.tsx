import { BadgeCheck, FolderSync, HardDriveDownload, Lock, Upload } from 'lucide-react'
import { useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { useBackups, useCan, useChange, useDrivers, useJobs, useVersions } from '../../api/queries'
import type { BackupState, Device, Job, Version } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, Empty, ErrorNote, Field, Input, Modal, Panel } from '../../ui/base'
import { Mark } from '../../ui/device'
import { Watches } from './Watches'

/** Whether OTCenter can fetch the program of this device over the network by itself. */
export function useReadsProgram(device: Device) {
  const driver = useDrivers().data?.find((d) => d.id === device.driver)
  return driver?.capabilities.some((c) => c.function === 'program_read' && c.access === 'automatic') ?? false
}

/** The newest moment at which the stored program is known to be right. */
export const backupOf = (b: BackupState | undefined) => ({
  at: Math.max(b?.verified_at ?? 0, b?.project_version_at ?? 0),
  failed: (b?.failures ?? 0) > 0,
})

/** What a version changed, in one line. */
export function useSummary() {
  const { t } = useI18n()
  return (v: Version) => {
    if (v.changes.total === 0) return t('v_first', { n: v.files })
    const count = t('v_changed_n', { n: v.changes.total })
    if (v.changes.files.some((f) => f.logic || f.kind !== 'changed')) return count
    // Only claim it when every changed file could be compared.
    return v.changes.total === v.changes.files.length && v.changes.files.every((f) => f.logic === false)
      ? `${count}, ${t('v_same_logic')}`
      : count
  }
}

export function useAuthor() {
  const { t } = useI18n()
  return (v: Version) =>
    v.actor || (v.reason === 'change' || v.reason === 'folder' ? t('v_actor_unknown') : t('v_actor_program'))
}

export function HistoryTab({ device }: { device: Device }) {
  const { t, ago, when } = useI18n()
  const versions = useVersions(device.id).data
  const summary = useSummary()
  const author = useAuthor()
  const engineer = useCan('engineer')
  const [importing, setImporting] = useState(false)
  const both = new Set(versions?.map((v) => v.stream)).size > 1
  return (
    <div className="grid items-start gap-4 xl:grid-cols-[1fr_400px]">
      <Panel
        title={t('versions')}
        className="min-w-0 max-xl:order-2"
        actions={
          engineer && (
            <Button small onClick={() => setImporting(true)}>
              <Upload size={14} />
              {t('import_files')}
            </Button>
          )
        }
      >
        {versions?.length ? (
          <ol className="divide-y divide-line">
            {versions.map((v) => (
              <li key={v.id}>
                <Link to={`/cihaz/${device.id}/surum/${v.id}`} className="flex gap-4 px-4 py-3 hover:bg-raised">
                  <span className="w-10 shrink-0 text-right font-semibold tabular-nums">v{v.number}</span>
                  <span className="min-w-0 flex-1">
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-0.5">
                      <span className="font-medium">{t(`why_${v.reason}`)}</span>
                      {both && <span className="text-[13px] text-ink-3">{t(`stream_${v.stream}`)}</span>}
                      {v.approved_by && (
                        <span className="inline-flex items-center gap-1 text-[13px] font-medium text-ok">
                          <BadgeCheck size={14} />
                          {t('approved')}
                        </span>
                      )}
                      {v.protected && (
                        <span className="inline-flex items-center gap-1 text-[13px] text-ink-3">
                          <Lock size={13} />
                          {t('partly_protected')}
                        </span>
                      )}
                    </span>
                    {v.note && <span className="block break-words">{v.note}</span>}
                    <span className="block truncate text-[13px] text-ink-2">
                      {summary(v)}
                      {v.changes.total > 0 && `: ${v.changes.files.map((f) => f.path).join(', ')}`}
                    </span>
                  </span>
                  <span className="shrink-0 text-right text-[13px] text-ink-3">
                    <time dateTime={new Date(v.at).toISOString()} title={when(v.at)} className="block">
                      {ago(v.at)}
                    </time>
                    {author(v)}
                  </span>
                </Link>
              </li>
            ))}
          </ol>
        ) : (
          versions && (
            <Empty title={t('versions_none')}>
              <p className="text-ink-2">{t('versions_none_p')}</p>
            </Empty>
          )
        )}
      </Panel>
      <div className="flex min-w-0 flex-col gap-4 max-xl:order-1">
        <DeviceBackup device={device} />
        <Watches device={device} />
      </div>
      {importing && <ImportFiles device={device} onClose={() => setImporting(false)} />}
    </div>
  )
}

function DeviceBackup({ device }: { device: Device }) {
  const { t, ago } = useI18n()
  const reads = useReadsProgram(device)
  const state = useBackups().get(device.id)
  const job = useJobs().data?.find((j) => j.device_id === device.id && !j.finished_at)
  const operator = useCan('operator')
  const engineer = useCan('engineer')
  const start = useChange(() => api('POST', `/devices/${device.id}/backup`, {}), 'jobs')
  const automatic = useChange(
    (on: boolean) => api('PUT', `/devices/${device.id}/automatic`, { automatic: on }),
    'backups',
  )
  return (
    <Panel title={t('device_program')}>
      <div className="flex flex-col gap-3 p-4">
        {!reads ? (
          <p className="text-ink-2">{t('program_not_readable')}</p>
        ) : (
          <>
            {state && state.failures > 0 && (
              <p className="flex gap-2 rounded-md bg-warn-soft px-3 py-2 text-[13px]" title={state.error_text ?? ''}>
                <Mark c="warning" className="mt-0.5" />
                <span>
                  {t('backup_failed', { t: state.tried_at ? ago(state.tried_at) : '' })}{' '}
                  {state.error_kind && t(`err_device_${state.error_kind}`)}
                </span>
              </p>
            )}
            <p className="text-ink-2">
              {state?.verified_at
                ? t('backup_verified', { t: ago(state.verified_at), v: state.device_version ?? '' })
                : t('backup_never')}
            </p>
            {job && <Progress job={job} />}
            <ErrorNote error={start.error ?? automatic.error} />
            <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
              {operator && (
                <Button busy={start.isPending || !!job} onClick={() => start.mutate()}>
                  <HardDriveDownload size={16} />
                  {t('backup_now')}
                </Button>
              )}
              <label className="flex items-center gap-2 text-[13px]">
                <input
                  type="checkbox"
                  className="size-4 accent-accent"
                  checked={state?.automatic ?? true}
                  disabled={!engineer || automatic.isPending}
                  onChange={(e) => automatic.mutate(e.target.checked)}
                />
                {t('backup_automatic')}
              </label>
            </div>
          </>
        )}
      </div>
    </Panel>
  )
}

function Progress({ job }: { job: Job }) {
  const { t } = useI18n()
  const share = job.total ? job.done / job.total : 0
  return (
    <div>
      <p className="flex justify-between gap-3 text-[13px] text-ink-2">
        <span className="truncate">{job.state === 'queued' ? t('job_queued') : job.step || t('backup_running')}</span>
        {!!job.total && (
          <span className="tabular-nums">
            {job.done} / {job.total}
          </span>
        )}
      </p>
      <div
        role="progressbar"
        aria-label={t('backup_running')}
        aria-valuenow={Math.round(share * 100)}
        className="mt-1 h-1.5 overflow-hidden rounded bg-line"
      >
        <div className="h-full bg-accent transition-[width]" style={{ width: `${share * 100}%` }} />
      </div>
    </div>
  )
}

function ImportFiles({ device, onClose }: { device: Device; onClose: () => void }) {
  const { t, locale } = useI18n()
  const [files, setFiles] = useState<File[]>([])
  const [note, setNote] = useState('')
  const [over, setOver] = useState(false)
  const [same, setSame] = useState(false)
  const input = useRef<HTMLInputElement>(null)
  const send = useChange(() => {
    const form = new FormData()
    form.set('note', note)
    for (const f of files) form.append('files', f)
    return api<Version | undefined>('POST', `/devices/${device.id}/versions`, form)
  }, 'versions')
  const add = (list: FileList | null) => {
    setSame(false)
    setFiles((old) => {
      const fresh = [...(list ?? [])]
      return [...old.filter((f) => !fresh.some((x) => x.name === f.name)), ...fresh]
    })
  }
  return (
    <Modal
      title={t('import_files')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t(same ? 'close' : 'cancel')}</Button>
          <Button
            variant="primary"
            disabled={!files.length || same}
            busy={send.isPending}
            onClick={() => send.mutate(undefined, { onSuccess: (v) => (v ? onClose() : setSame(true)) })}
          >
            {t(send.isPending ? 'uploading' : 'add')}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <p className="text-ink-2">{t('import_p')}</p>
        <button
          type="button"
          onClick={() => input.current?.click()}
          onDragOver={(e) => {
            e.preventDefault()
            setOver(true)
          }}
          onDragLeave={() => setOver(false)}
          onDrop={(e) => {
            e.preventDefault()
            setOver(false)
            add(e.dataTransfer.files)
          }}
          className={cx(
            'flex flex-col items-center gap-2 rounded-lg border border-dashed px-4 py-6 text-ink-2',
            over ? 'border-accent bg-accent-soft' : 'border-line-strong hover:bg-raised',
          )}
        >
          <FolderSync size={22} strokeWidth={1.6} />
          {t('import_drop')}
        </button>
        <input ref={input} type="file" multiple hidden onChange={(e) => add(e.target.files)} />
        {files.length > 0 && (
          <ul className="divide-y divide-line rounded-md border border-line">
            {files.map((f) => (
              <li key={f.name} className="flex items-center justify-between gap-3 px-3 py-1.5">
                <span className="truncate">{f.name}</span>
                <span className="shrink-0 text-[13px] text-ink-3 tabular-nums">{fileSize(f.size, locale)}</span>
              </li>
            ))}
          </ul>
        )}
        <Field label={`${t('note')} (${t('optional')})`}>
          <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
        </Field>
        {same && <p className="rounded-md bg-raised px-3 py-2 text-[13px]">{t('import_same')}</p>}
        <ErrorNote error={send.error} />
      </div>
    </Modal>
  )
}

export function fileSize(bytes: number, locale: string) {
  const step = Math.min(3, Math.floor(Math.log2(Math.max(bytes, 1)) / 10))
  const value = (bytes / 1024 ** step).toLocaleString(locale, { maximumFractionDigits: step ? 1 : 0 })
  return `${value} ${['B', 'KB', 'MB', 'GB'][step]}`
}
