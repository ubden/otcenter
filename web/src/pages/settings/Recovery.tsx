import { useState } from 'react'
import { api } from '../../api/client'
import { useChange, useIsUnix } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, Confirm, CopyButton } from '../../ui/base'
import { useMarkUnsaved } from './draft'

export function Recovery() {
  const { t } = useI18n()
  const unix = useIsUnix()
  const [code, setCode] = useState<string>()
  // The code is shown once, so leaving the page before it is written down would lose it.
  useMarkUnsaved('kurtarma', !!code)
  return (
    <div className="flex max-w-3xl flex-col gap-10">
      {code ? <Code code={code} onKept={() => setCode(undefined)} /> : <Make onCode={setCode} />}
      <dl className="divide-y divide-line border-y border-line [&_dd]:mt-0.5 [&_dd]:max-w-prose [&_dd]:text-ink-2 [&_dt]:font-medium [&>div]:py-4">
        <div>
          <dt>{t('recovery_when_h')}</dt>
          <dd>{t('recovery_when_p')}</dd>
        </div>
        <div>
          <dt>{t('recovery_how_h')}</dt>
          <dd>{t(unix ? 'recovery_how_unix' : 'recovery_how_p')}</dd>
        </div>
      </dl>
    </div>
  )
}

function Make({ onCode }: { onCode: (code: string) => void }) {
  const { t, error } = useI18n()
  const [asking, setAsking] = useState(false)
  const create = useChange(() => api<string>('POST', '/recovery-code'))
  return (
    <>
      <Button className="self-start" onClick={() => setAsking(true)}>
        {t('recovery_new')}
      </Button>
      {asking && (
        <Confirm
          title={t('recovery_new')}
          text={t('recovery_new_q')}
          action={t('recovery_new')}
          busy={create.isPending}
          error={create.error ? error(create.error) : undefined}
          onClose={() => {
            create.reset()
            setAsking(false)
          }}
          onConfirm={() => create.mutate(undefined, { onSuccess: onCode })}
        />
      )}
    </>
  )
}

function Code({ code, onKept }: { code: string; onKept: () => void }) {
  const { t } = useI18n()
  return (
    <section role="status" className="rounded-2xl border border-line bg-panel px-5 py-5 shadow-panel sm:px-7 sm:py-6">
      <h2 className="text-lg font-semibold">{t('recovery_h')}</h2>
      <p className="mt-1 max-w-prose text-ink-2">{t('recovery_p')}</p>
      <code
        translate="no"
        className="my-5 grid grid-cols-2 gap-x-4 gap-y-1 text-[clamp(17px,5vw,22px)] font-medium tracking-wide sm:grid-cols-4"
      >
        {code.split('-').map((part, i) => (
          <span key={i}>{part}</span>
        ))}
      </code>
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="primary" onClick={onKept}>
          {t('recovery_kept')}
        </Button>
        <CopyButton text={code} />
      </div>
    </section>
  )
}
