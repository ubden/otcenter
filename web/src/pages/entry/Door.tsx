import { useEffect, useState } from 'react'
import { useAppState } from '../../api/queries'
import { useI18n } from '../../i18n'
import { ErrorNote } from '../../ui/base'
import { Wordmark } from '../../ui/Shell'

/** Before the server has said who is there: only the name, or the reason why no answer comes. */
export function Door() {
  const { t } = useI18n()
  const { error, refetch } = useAppState()
  // The query forgets its error while it asks again. The reason stays in view until there is an answer.
  const [reason, setReason] = useState(error)
  if (error && error !== reason) setReason(error)
  const failed = !!reason

  useEffect(() => {
    if (!failed) return
    const again = setInterval(refetch, 5000)
    return () => clearInterval(again)
  }, [failed, refetch])

  return (
    <main className="mx-auto flex h-full max-w-md flex-col justify-center gap-5 p-6">
      <Wordmark className="self-center" />
      {failed ? (
        <>
          <ErrorNote error={reason} onRetry={refetch} />
          <p className="text-center text-[13px] text-ink-2">{t('door_again')}</p>
        </>
      ) : (
        <p role="status" className="text-center text-[13px] text-ink-3">
          {t('loading')}
        </p>
      )}
    </main>
  )
}
