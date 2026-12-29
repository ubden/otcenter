import { useState } from 'react'
import { api } from '../../api/client'
import { useChange } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, Confirm, CopyButton } from '../../ui/base'
import { useMarkUnsaved } from './draft'

export function Recovery() {
  const { t, error } = useI18n()
  const [asking, setAsking] = useState(false)
  const [code, setCode] = useState<string>()
  const create = useChange(() => api<string>('POST', '/recovery-code'))
  // The code is shown once, so leaving the page before it is written down would lose it.
  useMarkUnsaved('kurtarma', !!code)
  if (code)
    return (
      <div className="flex flex-col items-start gap-4">
        <p className="text-ink-2">{t('recovery_p')}</p>
        <code className="rounded-xl bg-raised px-4 py-3 font-mono text-[15px] break-all">{code}</code>
        <div className="flex flex-wrap items-center gap-3">
          <CopyButton text={code} />
          <Button onClick={() => setCode(undefined)}>{t('recovery_kept')}</Button>
        </div>
      </div>
    )
  return (
    <>
      <Button onClick={() => setAsking(true)}>{t('recovery_new')}</Button>
      {asking && (
        <Confirm
          title={t('recovery_new')}
          text={t('recovery_new_q')}
          action={t('recovery_new')}
          busy={create.isPending}
          error={create.error ? error(create.error) : undefined}
          onClose={() => setAsking(false)}
          onConfirm={() =>
            create.mutate(undefined, {
              onSuccess: (next) => {
                setCode(next)
                setAsking(false)
              },
            })
          }
        />
      )}
    </>
  )
}
