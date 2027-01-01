import { type ReactNode, useState } from 'react'
import { api } from '../../../api/client'
import { useBackupJob, useCan, useChange, useDrivers, useStatus } from '../../../api/queries'
import type { Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Modal } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { holdsInStop, programOf, wayOf } from './way'

/** The driver through which the program comes. */
export const useProgramDriver = (device: Device) => {
  const { driver } = programOf(device)
  return useDrivers().data?.find((d) => d.id === driver)
}

/** Undefined until the drivers are known. */
export function useWay(device: Device) {
  const isKnown = !!useDrivers().data
  const driver = useProgramDriver(device)
  return isKnown ? wayOf(driver, programOf(device).options) : undefined
}

/** Starts a backup, after a question where the controller has to stand still for it. */
export function useBackupNow(device: Device) {
  const operator = useCan('operator')
  const way = useWay(device)
  const holds = holdsInStop(useProgramDriver(device), programOf(device).options)
  const stands = useStatus(device.id)?.mode === 'stop'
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
    can: operator && (way === 'alone' || way === 'stopped'),
    job,
    busy: run.isPending || !!job,
    error: asking ? null : run.error,
    start: () => (way === 'stopped' || (holds && stands) ? setAsking(true) : run.mutate()),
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
  const mode = useStatus(device.id)?.mode ?? 'unknown'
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
