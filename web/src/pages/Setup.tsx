import { type FormEvent, useState } from 'react'
import { useNavigate } from 'react-router'
import { ApiError, api } from '../api/client'
import { useAppState } from '../api/queries'
import type { SetupResult } from '../api/types'
import { useI18n } from '../i18n'
import { Button, ErrorNote } from '../ui/base'
import { Mark } from '../ui/device'
import { DISPLAY } from '../ui/stage'
import { type Answers, STEP_OF, STEPS } from './entry/answers'
import { enter } from './entry/enter'
import { Frame } from './entry/Frame'
import { Growing } from './entry/Growing'
import { Recovery, RecoveryPaper } from './entry/Recovery'
import { AdminStep, differs, FirstStep, PlantStep, StorageStep } from './entry/steps'

/** The server accepts the setup only from its own computer. */
const HERE = /^(localhost|127\.\d+\.\d+\.\d+|\[::1\])$/.test(location.hostname)

export function Setup() {
  const { t } = useI18n()
  const go = useNavigate()
  const suggested = useAppState().data?.suggested_storage ?? ''
  const [at, setAt] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<unknown>()
  const [result, setResult] = useState<SetupResult>()
  const [a, setA] = useState<Answers>({
    name: '',
    username: 'admin',
    password: '',
    again: '',
    plant: '',
    areas: ['', ''],
    storage: suggested,
    demo: true,
  })
  const change = (c: Partial<Answers>) => setA((old) => ({ ...old, ...c }))
  // An empty folder means the suggested one, for the server too.
  const known = { ...a, storage: a.storage || suggested }
  const step = STEPS[at]!
  const move = (to: number) => {
    setError(undefined)
    setAt(to)
  }

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (step === 'admin' && differs(a)) return
    if (at < STEPS.length - 1) return move(at + 1)
    setError(undefined)
    setBusy(true)
    try {
      const { again: _, ...input } = a
      setResult(await api<SetupResult>('POST', '/setup', input))
    } catch (err) {
      setError(err)
      const wrong = err instanceof ApiError && STEP_OF[err.code]
      if (wrong) setAt(STEPS.indexOf(wrong))
    }
    setBusy(false)
  }

  if (result)
    return (
      <>
        <Frame stage={<Growing a={known} step={STEPS.length} />}>
          <Recovery
            code={result.recovery_code}
            onDone={() => {
              // An empty plant begins where devices are added.
              if (!a.demo) go('/fabrika')
              enter()
            }}
          />
        </Frame>
        <RecoveryPaper code={result.recovery_code} plant={a.plant} />
      </>
    )

  const elsewhere = error instanceof ApiError && error.code === 'forbidden'
  return (
    <Frame stage={<Growing a={known} step={at} onStep={busy ? undefined : move} />}>
      <form key={step} onSubmit={submit} className="stage-in flex flex-col gap-6">
        <div>
          <h1 className={DISPLAY}>{t(`setup_${step}_h`)}</h1>
          {step !== 'first' && <p className="mt-3 max-w-prose text-ink-2">{t(`setup_${step}_p`)}</p>}
        </div>
        {(!HERE && at === 0) || elsewhere ? (
          <p role={elsewhere ? 'alert' : undefined} className="flex gap-2.5 text-[13px]">
            <Mark c="warning" size={16} className="mt-0.5" />
            {t('setup_elsewhere', { port: location.port || '80' })}
          </p>
        ) : null}
        {step === 'plant' && <PlantStep a={a} change={change} />}
        {step === 'admin' && <AdminStep a={a} change={change} />}
        {step === 'storage' && <StorageStep a={a} change={change} suggested={suggested} />}
        {step === 'first' && <FirstStep a={a} change={change} />}
        {!elsewhere && <ErrorNote error={error} />}
        <div className="mt-2 flex items-center gap-2">
          <Button type="submit" variant="primary" busy={busy} className="h-11 px-6">
            {t(step !== 'first' ? 'next' : busy ? 'setup_busy' : 'setup_finish')}
          </Button>
          {at > 0 && (
            <Button variant="quiet" className="h-11" disabled={busy} onClick={() => move(at - 1)}>
              {t('back')}
            </Button>
          )}
        </div>
      </form>
    </Frame>
  )
}
