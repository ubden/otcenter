import { useEffect } from 'react'
import { useBlocker } from 'react-router'
import { useI18n } from '../../i18n'
import { Button, Modal } from '../../ui/base'
import { useUnsaved } from './draft'
import { isPage, pageOf } from './pages'

/**
 * Asks before something typed is lost: on the way to another page, also to one of the settings,
 * and when the window is closed.
 */
export function LeaveGuard() {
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
  // The page with the recovery code holds nothing typed: the code itself would be gone.
  const code = unsaved.includes('kurtarma')
  const page = unsaved.find(isPage)
  return (
    <Modal
      title={t(code ? 'leave_code_h' : 'leave_h')}
      onClose={stay}
      footer={
        <>
          <Button variant="quiet" className="text-fault!" onClick={() => blocker.proceed()}>
            {t(code ? 'leave_code_go' : 'leave_go')}
          </Button>
          <Button variant="primary" onClick={stay}>
            {t('leave_stay')}
          </Button>
        </>
      }
    >
      <p className="text-ink-2">
        {code ? t('leave_code_p') : t('leave_p', { page: page ? t(pageOf(page).title) : '' })}
      </p>
    </Modal>
  )
}
