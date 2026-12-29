import { useEffect } from 'react'
import { useBlocker } from 'react-router'
import { type Key, useI18n } from '../../i18n'
import { Button, Modal } from '../../ui/base'
import { useUnsaved } from './draft'

/** Asks before unsaved changes are lost, also when the window is closed. */
export function LeaveGuard({ titles }: { titles: Map<string, Key> }) {
  const { t } = useI18n()
  const unsaved = useUnsaved((s) => s.ids)
  const blocker = useBlocker(
    ({ currentLocation, nextLocation }) => unsaved.length > 0 && currentLocation.pathname !== nextLocation.pathname,
  )
  useEffect(() => {
    if (!unsaved.length) return
    const ask = (e: BeforeUnloadEvent) => e.preventDefault()
    addEventListener('beforeunload', ask)
    return () => removeEventListener('beforeunload', ask)
  }, [unsaved])
  if (blocker.state !== 'blocked') return null
  const stay = () => blocker.reset()
  return (
    <Modal
      title={t('leave_h')}
      onClose={stay}
      footer={
        <>
          <Button variant="quiet" className="text-fault" onClick={() => blocker.proceed()}>
            {t('leave_go')}
          </Button>
          <Button variant="primary" onClick={stay}>
            {t('leave_stay')}
          </Button>
        </>
      }
    >
      <p className="text-ink-2">{t('leave_p')}</p>
      <ul className="mt-2 font-medium">
        {unsaved.map((id) => {
          const title = titles.get(id)
          return title && <li key={id}>{t(title)}</li>
        })}
      </ul>
    </Modal>
  )
}
