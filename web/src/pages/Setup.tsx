import { ArrowRight, History } from 'lucide-react'
import { type FormEvent, useState } from 'react'
import { useNavigate } from 'react-router'
import { ApiError, api } from '../api/client'
import { useAppState } from '../api/queries'
import type { SetupResult } from '../api/types'
import { useI18n } from '../i18n'
import { Button, ErrorNote } from '../ui/base'
import { DISPLAY } from '../ui/stage'
import { freshInput, settled } from './copies/state'
import { useTrial } from './copies/Trial'
import { type Answers, STEP_OF, STEPS, setupOf } from './entry/answers'
import { CopyStep } from './entry/CopyStep'
import { Elsewhere, HERE } from './entry/Elsewhere'
import { enter } from './entry/enter'
import { Frame } from './entry/Frame'
import { Growing } from './entry/Growing'
import { Recovery, RecoveryPaper } from './entry/Recovery'
import { Return, useRestore } from './entry/Return'
import { AdminStep, differs, FirstStep, PlantStep, StorageStep } from './entry/steps'

export function Setup() {
  const { t } = useI18n()
  const go = useNavigate()
  const suggested = useAppState().data?.suggested_storage ?? ''
  const [at, setAt] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<unknown>()
  const [result, setResult] = useState<SetupResult & { copyError?: unknown }>()
  const [returns, setReturns] = useState<boolean>()
  const restore = useRestore().data
  const trial = useTrial()
  const [a, setA] = useState<Answers>({
    name: '',
    username: 'admin',
    password: '',
    again: '',
    plant: '',
    areas: ['', ''],
    storage: suggested,
    demo: true,
    copy: { ...freshInput(), kind: 'nas', wanted: false },
  })
  const change = (c: Partial<Answers>) => setA((old) => ({ ...old, ...c }))
  // An empty folder means the suggested one, for the server too.
  const known = { ...a, storage: a.storage || suggested }
  const step = STEPS[at]!
  const move = (to: number) => {
    setError(undefined)
    setAt(to)
  }

  const place = settled(a.copy)
  const tries = step === 'copy' && !trial.isGood(a.copy)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (step === 'admin' && differs(a)) return
    if (step === 'copy') {
      if (trial.running) return
      if (tries) return void trial.run(a.copy, { storage: known.storage })
      change({ copy: { ...a.copy, wanted: true } })
    }
    if (at < STEPS.length - 1) return move(at + 1)
    setError(undefined)
    setBusy(true)
    try {
      const made = await api<SetupResult>('POST', '/setup', setupOf(a))
      // The code is shown whatever happens now: it is seen only this once.
      const { kind, wanted } = a.copy
      const name = t(`copy_name_${kind}`)
      const copyError = wanted
        ? await api('POST', '/copies', { ...place, name, kind }).then(
            () => undefined,
            (err: unknown) => err,
          )
        : undefined
      setResult({ ...made, copyError })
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
            copy={a.copy.wanted ? { error: result.copyError } : undefined}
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

  if (returns ?? (restore && restore.phase !== 'idle')) return <Return onBack={() => setReturns(false)} />

  const elsewhere = error instanceof ApiError && error.code === 'forbidden'
  return (
    <Frame stage={<Growing a={known} step={at} onStep={busy ? undefined : move} />}>
      <form key={step} onSubmit={submit} className="stage-in flex flex-col gap-6">
        <div>
          <h1 className={DISPLAY}>{t(`setup_${step}_h`)}</h1>
          {step !== 'first' && <p className="mt-3 max-w-prose text-ink-2">{t(`setup_${step}_p`)}</p>}
        </div>
        {((!HERE && at === 0) || elsewhere) && <Elsewhere refused={elsewhere} />}
        {step === 'plant' && <PlantStep a={a} change={change} />}
        {step === 'admin' && <AdminStep a={a} change={change} />}
        {step === 'storage' && <StorageStep a={a} change={change} suggested={suggested} />}
        {step === 'copy' && (
          <CopyStep copy={a.copy} trial={trial} change={(c) => change({ copy: { ...a.copy, ...c, wanted: false } })} />
        )}
        {step === 'first' && <FirstStep a={a} change={change} />}
        {!elsewhere && <ErrorNote error={error} />}
        <div className="mt-2 flex flex-wrap items-center gap-2">
          <Button type="submit" variant="primary" busy={busy || trial.running} className="h-11 px-6">
            {t(
              tries
                ? trial.running
                  ? 'copy_trying'
                  : 'copy_try'
                : step !== 'first'
                  ? 'next'
                  : busy
                    ? 'setup_busy'
                    : 'setup_finish',
            )}
          </Button>
          {step === 'copy' && (
            <Button
              className="h-11 px-5"
              onClick={() => {
                change({ copy: { ...a.copy, wanted: false } })
                move(at + 1)
              }}
            >
              {t('setup_copy_skip')}
            </Button>
          )}
          {at > 0 && (
            <Button variant="quiet" className="h-11" disabled={busy} onClick={() => move(at - 1)}>
              {t('back')}
            </Button>
          )}
        </div>
        {at === 0 && (
          <button
            type="button"
            onClick={() => setReturns(true)}
            className="group flex items-center gap-3 border-t border-line pt-5 text-left"
          >
            <History size={18} aria-hidden="true" className="shrink-0 text-ink-2" />
            <span className="min-w-0 flex-1">
              <span className="block font-medium group-hover:underline">{t('return_open')}</span>
              <span className="block text-[13px] text-ink-2">{t('return_open_p')}</span>
            </span>
            <ArrowRight size={16} aria-hidden="true" className="shrink-0 text-ink-3" />
          </button>
        )}
      </form>
    </Frame>
  )
}
