import { type ReactNode, useState } from 'react'
import { api } from '../../../api/client'
import { useBackupJob, useCan, useChange, useDrivers, useStatuses } from '../../../api/queries'
import type { BackupState, Device, DriverInfo } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Modal } from '../../../ui/base'
import { Mark } from '../../../ui/device'

/**
 * How the program gets out of a device. `alone`: OTCenter reads it by itself. `stopped`: only
 * while somebody keeps the controller in STOP. `never`: not over the network.
 */
export type Way = 'alone' | 'stopped' | 'never'

export function wayOf(driver: DriverInfo | undefined): Way {
  const reads = (['program_read', 'image'] as const)
    .map((f) => driver?.capabilities.find((c) => c.function === f && c.access === 'automatic'))
    .find(Boolean)
  return !reads ? 'never' : reads.requires_stop ? 'stopped' : 'alone'
}

/** Undefined until the drivers are known. */
export function useWay(device: Device) {
  const drivers = useDrivers().data
  return drivers && wayOf(drivers.find((d) => d.id === (device.program?.driver ?? device.driver)))
}

/** Another program than the stored one is in the device: `sure`, or only a sign of it. */
export type Changed = 'sure' | 'maybe' | undefined

/** How well the program of a device is kept. */
export const backupOf = (b: BackupState | undefined) => ({
  /** The newest moment at which the stored program is known to be right. */
  at: Math.max(b?.verified_at ?? 0, b?.project_version_at ?? 0),
  failed: (b?.failures ?? 0) > 0,
  changed: (b?.changed_at == null ? undefined : b.change_is_sure ? 'sure' : 'maybe') as Changed,
})

/** Starts a backup, after a question where the controller has to stand still for it. */
export function useBackupNow(device: Device) {
  const operator = useCan('operator')
  const way = useWay(device)
  const job = useBackupJob(device.id)
  const [asking, setAsking] = useState(false)
  const run = useChange(() => api('POST', `/devices/${device.id}/backup`, {}), 'jobs')
  const close = () => {
    setAsking(false)
    run.reset()
  }
  const question: ReactNode = asking && (
    <StopFirst
      device={device}
      busy={run.isPending}
      error={run.error}
      onStart={() => run.mutate(undefined, { onSuccess: () => setAsking(false) })}
      onClose={close}
    />
  )
  return {
    can: operator && !!way && way !== 'never',
    job,
    busy: run.isPending || !!job,
    error: asking ? null : run.error,
    start: () => (way === 'stopped' ? setAsking(true) : run.mutate()),
    question,
  }
}

/** A person stops the machine, never OTCenter. */
function StopFirst({
  device,
  busy,
  error,
  onStart,
  onClose,
}: {
  device: Device
  busy: boolean
  error: unknown
  onStart: () => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const mode = useStatuses().get(device.id)?.mode ?? 'unknown'
  const runs = mode !== 'stop' && mode !== 'unknown'
  return (
    <Modal
      title={t('stop_first')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button variant="primary" busy={busy} disabled={runs} onClick={onStart}>
            {t('backup_now')}
          </Button>
        </>
      }
    >
      <p className="max-w-prose">{t('stop_first_p')}</p>
      <p className="mt-3 max-w-prose">{t('stop_first_wait')}</p>
      {mode !== 'unknown' && (
        <p role="status" className="mt-5 flex items-center gap-2 border-t border-line pt-4 font-medium">
          <Mark c={runs ? 'warning' : 'ok'} size={16} />
          {t(runs ? 'stop_first_runs' : 'stop_first_ready', { mode: t(`m_${mode}`) })}
        </p>
      )}
      <ErrorNote error={error} />
    </Modal>
  )
}
