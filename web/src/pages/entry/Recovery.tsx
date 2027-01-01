import { Printer } from 'lucide-react'
import { useEffect, useRef } from 'react'
import { useIsUnix } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, CopyButton } from '../../ui/base'
import { Mark } from '../../ui/device'
import { DISPLAY } from '../../ui/stage'

/** The one moment at which the code can be seen. */
export function Recovery({
  code,
  copy,
  onDone,
}: {
  code: string
  /** What came of the second copy, when one was wanted. */
  copy?: { error: unknown }
  onDone: () => void
}) {
  const { t, error } = useI18n()
  const unix = useIsUnix()
  const heading = useRef<HTMLHeadingElement>(null)
  useEffect(() => {
    // The button that led here is gone. A screen reader goes on with what must not be missed.
    heading.current?.focus()
    const warn = (e: BeforeUnloadEvent) => e.preventDefault()
    addEventListener('beforeunload', warn)
    return () => removeEventListener('beforeunload', warn)
  }, [])
  return (
    <div className="stage-in">
      <h1 ref={heading} tabIndex={-1} className={`outline-none ${DISPLAY}`}>
        {t('recovery_h')}
      </h1>
      <p className="mt-3 max-w-prose text-ink-2">{t('recovery_p')}</p>
      <Code code={code} className="mt-7 grid-cols-2 text-[clamp(19px,5.6vw,26px)] sm:grid-cols-4" />
      <div className="mt-6 flex flex-wrap items-center gap-2">
        <Button small onClick={() => print()}>
          <Printer size={15} />
          {t('print')}
        </Button>
        <CopyButton text={code} />
      </div>
      {copy && (
        <div className="mt-6 flex gap-2.5 rounded-xl bg-raised px-4 py-3 text-[13px]">
          <Mark c={copy.error ? 'warning' : 'ok'} size={16} className="mt-px" />
          <div className="min-w-0 [overflow-wrap:anywhere]">
            <p className="font-medium">{t(copy.error ? 'setup_copy_failed' : 'setup_copy_done')}</p>
            <p className="text-ink-2">{copy.error ? error(copy.error) : t('setup_copy_done_p')}</p>
          </div>
        </div>
      )}
      <dl className="mt-7 divide-y divide-line border-y border-line text-[13px] [&_dd]:text-ink-2 [&_dt]:font-medium [&>div]:py-3">
        <div>
          <dt>{t('recovery_when_h')}</dt>
          <dd>{t('recovery_when_p')}</dd>
        </div>
        <div>
          <dt>{t('recovery_how_h')}</dt>
          <dd>{t(unix ? 'recovery_how_unix' : 'recovery_how_p')}</dd>
        </div>
        <div>
          <dt>{t('recovery_lost_h')}</dt>
          <dd>{t('recovery_lost_p')}</dd>
        </div>
      </dl>
      <Button variant="primary" className="mt-7 h-11 px-5" onClick={onDone}>
        {t('recovery_done')}
      </Button>
    </div>
  )
}

function Code({ code, className }: { code: string; className: string }) {
  return (
    <p className={`grid gap-x-4 gap-y-1 font-mono font-medium tracking-wide ${className}`} translate="no">
      {code.split('-').map((part, i) => (
        <span key={i}>{part}</span>
      ))}
    </p>
  )
}

/** What comes out of the printer: only the code and what somebody needs who finds the paper in years. */
export function RecoveryPaper({ code, plant }: { code: string; plant: string }) {
  const { t, when } = useI18n()
  const unix = useIsUnix()
  return (
    <div className="hidden bg-white p-10 text-black print:block">
      <p className="text-2xl font-semibold">{t('recovery_paper', { plant })}</p>
      <p className="mt-1">
        {location.host} · {when(Date.now())}
      </p>
      <Code code={code} className="my-10 grid-cols-4 border-y border-black py-8 text-2xl" />
      <p className="font-semibold">{t('recovery_when_h')}</p>
      <p className="max-w-prose">{t('recovery_when_p')}</p>
      <p className="mt-4 font-semibold">{t('recovery_how_h')}</p>
      <p className="max-w-prose">{t(unix ? 'recovery_how_unix' : 'recovery_how_p')}</p>
    </div>
  )
}
