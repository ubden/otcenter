import { HardDriveDownload, Upload } from 'lucide-react'
import { useCallback, useMemo, useState } from 'react'
import { useTakesPrograms } from '../../api/load'
import { useBackups, useCan, useDrivers, useRetry, useVersion, useVersions } from '../../api/queries'
import type { Device, Job, Stream, Version } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Loading } from '../../ui/base'
import { DropHere, ImportFiles, merged, useDrop } from './history/ImportFiles'
import { newestOf, placesOf } from './history/life'
import { Failed, Now, Replaced } from './history/Now'
import { Progress } from './history/Reading'
import { Schedule } from './history/Source'
import { Story } from './history/Story'
import { useBackupNow, useWay } from './history/useBackupNow'
import type { Way } from './history/way'
import { LoadDialog } from './load/LoadDialog'
import { LoadNow } from './load/LoadNow'
import { Trust } from './load/Trust'
import { Watches } from './Watches'
import { useWriteBackDialog } from './writeback/WriteBackDialog'
import { WriteBackNow } from './writeback/WriteBackNow'

/** The parts of the newest version of a stream, the columns of the maps of all its versions. */
function usePlaces(versions: Version[] | undefined, stream: Stream) {
  const detail = useVersion(newestOf(versions ?? [], stream)?.id).data
  return useMemo(() => detail && versions && placesOf(detail, versions), [detail, versions])
}

/** The life of the program in this device, and where its versions come from. */
export function HistoryTab({ device }: { device: Device }) {
  const { t } = useI18n()
  const { data: versions, error } = useVersions(device.id)
  const { error: driversError } = useDrivers()
  const way = useWay(device)
  const engineer = useCan('engineer')
  const retry = useRetry()
  const places = { device: usePlaces(versions, 'device'), project: usePlaces(versions, 'project') }
  /** Files to be added; the dialog is open while there is a list. */
  const [files, setFiles] = useState<File[]>()
  const takes = useTakesPrograms(device)
  const [loading, setLoading] = useState<{ version: Version; job?: Job }>()
  const load = useCallback((version: Version, job?: Job) => setLoading({ version, job }), [])
  const back = useWriteBackDialog(device)
  const over = useDrop(engineer, (fresh) => setFiles((old) => merged(old ?? [], fresh)))
  if (!versions || !way) {
    const failed = error ?? driversError
    return failed ? <ErrorNote error={failed} onRetry={retry} /> : <Loading className="px-0 sm:px-0" />
  }
  const add = engineer ? () => setFiles([]) : undefined
  return (
    <div className="grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1fr)_20rem]">
      <div className="min-w-0">
        {versions.length ? (
          <>
            <div className="mb-6 flex flex-wrap items-start justify-between gap-x-8 gap-y-3">
              <Now device={device} versions={versions} places={places} way={way} takes={takes} onImport={add} />
              {add && (
                <Button onClick={add}>
                  <Upload size={15} />
                  {t('import_files')}
                </Button>
              )}
            </div>
            {!takes && <WriteBackNow device={device} onOpen={back.open} />}
            {takes && <LoadNow device={device} versions={versions} onImport={add} onOpen={load} />}
            <Story
              key={device.id}
              device={device}
              versions={versions}
              places={places}
              reads={way !== 'never'}
              onLoad={takes ? load : undefined}
            />
          </>
        ) : (
          <NoVersions device={device} way={way} onImport={add} />
        )}
      </div>
      <aside className="flex min-w-0 flex-col gap-10">
        <Schedule device={device} way={way} />
        <Watches device={device} />
        {takes && engineer && <Trust device={device} />}
      </aside>
      {loading && <LoadDialog device={device} {...loading} onClose={() => setLoading(undefined)} />}
      {back.dialog}
      {over && !files && <DropHere device={device} />}
      {files && (
        <ImportFiles device={device} files={files} over={over} onFiles={setFiles} onClose={() => setFiles(undefined)} />
      )}
    </div>
  )
}

/** Before the first version: a line that has not begun yet, and both ways to begin it. */
function NoVersions({ device, way, onImport }: { device: Device; way: Way; onImport?: () => void }) {
  const { t } = useI18n()
  const failed = (useBackups().get(device.id)?.failures ?? 0) > 0
  const backup = useBackupNow(device)
  return (
    <div className="flex gap-6">
      <span aria-hidden="true" className="relative w-4 shrink-0">
        <span className="absolute top-3 left-1/2 size-3 -translate-x-1/2 rounded-full border-2 border-line-strong" />
        <span className="absolute top-7 bottom-0 left-1/2 w-0 border-l-2 border-dashed border-line-strong" />
      </span>
      <div className="min-w-0 flex-1 pb-10">
        <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
          {t('versions_none')}
        </h2>
        <p className="mt-1 max-w-prose text-ink-2">{t(way === 'never' ? 'versions_none_files' : 'versions_none_p')}</p>
        <Replaced device={device} way={way} />
        <Failed device={device} />
        {backup.job && <Progress job={backup.job} />}
        <div className="mt-5 flex flex-wrap gap-2">
          {backup.can && !failed && (
            <Button variant="primary" busy={backup.busy} onClick={backup.start}>
              <HardDriveDownload size={16} />
              {t('backup_now')}
            </Button>
          )}
          {onImport && (
            <Button variant={backup.can ? 'plain' : 'primary'} onClick={onImport}>
              <Upload size={16} />
              {t('import_files')}
            </Button>
          )}
        </div>
        {backup.error && (
          <div className="mt-4">
            <ErrorNote error={backup.error} />
          </div>
        )}
        {backup.question}
      </div>
    </div>
  )
}
