import { Plus } from 'lucide-react'
import { useState } from 'react'
import { useCan } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button } from '../../ui/base'
import { STAGE_PRIMARY } from '../../ui/stage'
import { DeviceForm } from '../device/DeviceForm'

/** What to do in a plant without devices, below a heading that says so. */
export function FirstDevice({ onStage }: { onStage?: boolean }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const [adding, setAdding] = useState(false)
  const add = () => setAdding(true)
  const label = (
    <>
      <Plus size={16} />
      {t('add_device')}
    </>
  )
  if (!engineer) return <p className="text-ink-2">{t('devices_empty_viewer')}</p>
  return (
    <>
      <p className="max-w-md text-ink-2">{t('overview_empty_p')}</p>
      {onStage ? (
        <button type="button" className={STAGE_PRIMARY} onClick={add}>
          {label}
        </button>
      ) : (
        <Button variant="primary" onClick={add}>
          {label}
        </Button>
      )}
      {adding && <DeviceForm onClose={() => setAdding(false)} />}
    </>
  )
}
