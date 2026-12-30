import { ArrowRight, BadgeCheck, Check, HardDriveDownload, Upload } from 'lucide-react'
import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { api } from '../../../api/client'
import { useRunning } from '../../../api/load'
import { useBackups, useCan, useChange, useCompared } from '../../../api/queries'
import type { Device, RunningProgram, Stream, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, DriverSays, ErrorNote } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { approvedOf, newestOf, type Places, shortName, touchedBy } from './life'
import { useBackupNow } from './useBackupNow'
import { backupOf, type Way } from './way'

/** Which program the device holds, when that was seen, and whether it is the one that should be there. */
export function Now({
  device,
  versions,
  places,
  way,
  takes,
  onImport,
}: {
  device: Device
  versions: Version[]
  places: Record<Stream, Places | undefined>
  way: Way
  /** The device says itself which program it runs. */
  takes: boolean
  /** Opens the dialog for project files, for those who may add them. */
  onImport?: () => void
}) {
  const { t, ago } = useI18n()
  const state = useBackups().get(device.id)
  const running = useRunning(device.id, takes).data
  const inDevice = newestOf(versions, 'device')
  const project = newestOf(versions, 'project')
  const main = inDevice ?? project
  if (!main) return null
  const { changed } = backupOf(state)
  // What the device held at the last backup is not what it holds now.
  const title = !inDevice ? 'now_project' : changed ? 'now_stored' : 'now_device'
  if (takes) return <OnBoard device={device} running={running} project={main} />
  return (
    <div className="min-w-0 flex-1 basis-80">
      <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
        {t(title, { n: main.number })}
      </h2>
      <p className="mt-1 max-w-prose text-ink-2">
        {inDevice ? (
          <span key={state?.verified_at} className="fresh">
            {state?.verified_at && t('backup_verified', { t: ago(state.verified_at), v: inDevice.number })}
          </span>
        ) : (
          t(way !== 'never' ? 'backup_never' : state?.is_watched ? 'now_project_watched' : 'now_project_p')
        )}
        {inDevice && project && ` ${t('now_project', { n: project.number })}, ${ago(project.at)}.`}
      </p>
      <Replaced
        device={device}
        way={way}
        newest={Math.max(inDevice?.number ?? 0, project?.number ?? 0)}
        onImport={onImport}
      />
      <Failed device={device} />
      <Approval main={main} versions={versions} places={places[main.stream]} />
    </div>
  )
}

/** The same for a board, which says itself what it runs. */
function OnBoard({
  device,
  running,
  project,
}: {
  device: Device
  running: RunningProgram | null | undefined
  project: Version
}) {
  const { t, ago } = useI18n()
  const title = !running?.elf ? 'now_board_unknown' : running.number ? 'now_board' : 'now_board_other'
  return (
    <div className="min-w-0 flex-1 basis-80">
      <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
        {running === undefined ? '…' : t(title, { n: running?.number ?? '' })}
      </h2>
      <p className="mt-1 max-w-prose text-ink-2">
        {running?.elf && `${t('now_board_asked', { t: ago(running.at) })}. `}
        {project.number !== running?.number && `${t('now_project', { n: project.number })}, ${ago(project.at)}.`}
      </p>
      <Failed device={device} />
    </div>
  )
}

/** Another program was seen in the device, one that OTCenter cannot fetch by itself. */
export function Replaced({
  device,
  way,
  newest,
  onImport,
}: {
  device: Device
  way: Way
  /** Number of the newest stored version. */
  newest?: number
  onImport?: () => void
}) {
  const { t, ago } = useI18n()
  const state = useBackups().get(device.id)
  const { changed } = backupOf(state)
  const engineer = useCan('engineer')
  const backup = useBackupNow(device)
  const settle = useChange(
    () => api('POST', `/devices/${device.id}/settle`, { changed_at: state?.changed_at }),
    'backups',
  )
  if (!changed || !state?.changed_at) return null
  return (
    <div className="mt-4 max-w-2xl rounded-xl bg-warn-soft py-3 pr-3 pl-4">
      <div className="flex gap-3">
        <span className="mt-0.5 shrink-0">
          <Mark c="warning" size={16} />
        </span>
        <div className="min-w-0">
          <p className="font-medium">
            {t(changed === 'sure' ? 'replaced' : 'replaced_maybe', { t: ago(state.changed_at) })}
          </p>
          <p className="mt-0.5 max-w-prose text-ink-2">
            {newest ? t('replaced_stored', { n: newest }) : t('replaced_none')}{' '}
            {t(way === 'stopped' ? 'replaced_stopped' : way === 'held' ? 'replaced_held' : 'replaced_files')}
          </p>
        </div>
      </div>
      {!!newest && (backup.can || engineer) && (
        <div className="mt-3 flex flex-wrap gap-2 pl-7">
          {backup.can && (
            <Button small busy={backup.busy} onClick={backup.start}>
              <HardDriveDownload size={14} />
              {t('backup_now')}
            </Button>
          )}
          {onImport && (
            <Button small onClick={onImport}>
              <Upload size={14} />
              {t('replaced_add')}
            </Button>
          )}
          {engineer && (
            <Button small busy={settle.isPending} onClick={() => settle.mutate()}>
              <Check size={14} />
              {t('replaced_same', { n: newest })}
            </Button>
          )}
        </div>
      )}
      <ErrorNote error={settle.error ?? backup.error} />
      {backup.question}
    </div>
  )
}

/** Why the last attempt to read the program did not work. */
export function Failed({ device }: { device: Device }) {
  const { t, ago } = useI18n()
  const state = useBackups().get(device.id)
  const again = useBackupNow(device)
  if (!state?.failures) return null
  return (
    <Notice
      action={
        again.can && (
          <Button small busy={again.busy} onClick={again.start}>
            {t('retry')}
          </Button>
        )
      }
    >
      {t('backup_failed', { t: state.tried_at ? ago(state.tried_at) : '' })}{' '}
      {state.error_kind && t(`err_device_${state.error_kind}`)}
      <DriverSays kind={state.error_kind} words={state.error_text} />
      <ErrorNote error={again.error} />
      {again.question}
    </Notice>
  )
}

function Notice({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="mt-4 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-xl bg-warn-soft py-2.5 pr-3 pl-4">
      <Mark c="warning" size={16} />
      <div className="min-w-0 flex-1 basis-52">{children}</div>
      {action}
    </div>
  )
}

/** Whether the newest version is the one somebody approved for the plant. */
function Approval({ main, versions, places }: { main: Version; versions: Version[]; places: Places | undefined }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const approved = approvedOf(versions, main.stream)
  const equal = approved?.content_hash === main.content_hash
  const { data, error } = useCompared(main.id, approved && !equal ? approved.id : undefined)
  if (!approved)
    return engineer ? <p className="mt-2 max-w-prose text-[13px] text-ink-3">{t('now_none_approved')}</p> : null
  if (equal)
    return (
      <p className="mt-2 flex items-center gap-1.5 font-medium text-ok">
        <BadgeCheck size={16} />
        {approved.id === main.id
          ? t('approved_by', { who: approved.approved_by ?? '' })
          : t('now_like_approved', { n: approved.number })}
      </p>
    )
  // Whether that matters is not known before both are compared.
  if (!data && !error) return <p className="mt-2 text-ink-2">{t('now_comparing', { n: approved.number })}</p>
  if (data?.every((f) => f.logic === false))
    return <p className="mt-2 font-medium text-ink-2">{t('now_same_logic', { n: approved.number })}</p>
  const names = touchedBy(data ?? [], places).map((x) => shortName(x.key))
  return (
    <Notice
      action={
        <Link
          to={`/cihaz/${main.device_id}/surum/${main.id}?eski=${approved.id}`}
          viewTransition
          className="group inline-flex h-8 items-center gap-1.5 rounded-lg px-2 font-medium hover:bg-ink/6"
        >
          {t('now_difference')}
          <ArrowRight size={15} className="transition-transform group-hover:translate-x-0.5" />
        </Link>
      }
    >
      <span className="font-medium">
        {t(main.stream === 'device' ? 'now_device_differs' : 'now_project_differs', { n: approved.number })}
      </span>
      {names.length > 0 && (
        <span className="block text-[13px] text-ink-2">
          {names.slice(0, 5).join(', ')}
          {names.length > 5 && ` ${t('and_more', { n: names.length - 5 })}`}
        </span>
      )}
    </Notice>
  )
}
