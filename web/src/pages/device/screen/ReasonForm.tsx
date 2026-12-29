import { useState } from 'react'
import { useScreenPolicy } from '../../../api/queries'
import { useI18n } from '../../../i18n'
import { Button, Field, Input, Modal } from '../../../ui/base'

/** Nobody touches a machine from a distance without saying why. */
export function ReasonForm({ onClose, onDone }: { onClose: () => void; onDone: (reason: string) => void }) {
  const { t } = useI18n()
  const policy = useScreenPolicy().data
  const [reason, setReason] = useState('')
  return (
    <Modal
      title={t('screen_take')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="screen-reason" variant="primary" disabled={!reason.trim()}>
            {t('screen_take')}
          </Button>
        </>
      }
    >
      <form
        id="screen-reason"
        className="flex flex-col gap-5"
        onSubmit={(e) => {
          e.preventDefault()
          if (reason.trim()) onDone(reason.trim())
        }}
      >
        <p className="rounded-xl bg-warn-soft px-4 py-3">{t('screen_control_warning')}</p>
        <Field label={t('screen_reason')} hint={t('screen_reason_hint')}>
          <Input value={reason} maxLength={300} required onChange={(e) => setReason(e.target.value)} />
        </Field>
        {policy && (
          <p className="text-[13px] text-ink-3">
            {policy.record && `${t('screen_will_record')} `}
            {t('screen_will_idle', { n: policy.idle_minutes })}
          </p>
        )}
      </form>
    </Modal>
  )
}
