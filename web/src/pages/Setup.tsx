import { Check, Plus, X } from 'lucide-react'
import { type FormEvent, useState } from 'react'
import { api } from '../api/client'
import { queryClient, useAppState } from '../api/queries'
import type { SetupResult } from '../api/types'
import { type Key, useI18n } from '../i18n'
import { usePrefs } from '../prefs'
import { Button, CopyButton, cx, ErrorNote, Field, IconButton, Input, Segmented } from '../ui/base'
import { Wordmark } from '../ui/Shell'

const STEPS: Key[] = ['setup_admin', 'setup_plant', 'setup_storage', 'setup_first']
/** Fields of each step whose error sends the user back there. */
const STEP_OF: Record<string, number> = {
  invalid_username: 0,
  invalid_password_too_short: 0,
  invalid_name: 1,
  invalid_storage: 2,
}

export function Setup() {
  const { t } = useI18n()
  const { lang, set } = usePrefs()
  const suggested = useAppState().data?.suggested_storage ?? ''
  const [step, setStep] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<unknown>()
  const [result, setResult] = useState<SetupResult>()
  const [f, setF] = useState({
    name: '',
    username: 'admin',
    password: '',
    again: '',
    plant: '',
    areas: ['', ''],
    storage: '',
    demo: true,
  })
  const change = (c: Partial<typeof f>) => setF({ ...f, ...c })
  const differs = f.again !== '' && f.again !== f.password

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setError(undefined)
    if (differs) return
    if (step < 3) return setStep(step + 1)
    setBusy(true)
    try {
      const { again: _, ...input } = f
      setResult(await api<SetupResult>('POST', '/setup', input))
    } catch (err) {
      setError(err)
      const code = (err as { code?: string }).code ?? ''
      if (code in STEP_OF) setStep(STEP_OF[code]!)
    }
    setBusy(false)
  }

  if (result) return <Recovery code={result.recovery_code} plant={f.plant} />

  return (
    <div className="grid min-h-full place-items-center p-4">
      <div className="grid w-full max-w-3xl overflow-hidden rounded-xl border border-line bg-panel md:grid-cols-[220px_1fr]">
        <aside className="flex flex-col gap-6 border-line bg-raised p-6 max-md:border-b md:border-r">
          <Wordmark />
          <ol className="flex gap-4 md:flex-col md:gap-3">
            {STEPS.map((s, i) => (
              <li
                key={s}
                aria-current={i === step ? 'step' : undefined}
                className={cx('flex items-center gap-2.5', i === step ? 'font-semibold' : 'text-ink-3')}
              >
                <span
                  className={cx(
                    'grid size-6 place-items-center rounded-full border text-xs tabular-nums',
                    i < step
                      ? 'border-accent bg-accent text-accent-ink'
                      : i === step
                        ? 'border-accent text-accent'
                        : 'border-line-strong',
                  )}
                >
                  {i < step ? <Check size={14} strokeWidth={3} /> : i + 1}
                </span>
                <span className="max-md:hidden">{t(s)}</span>
              </li>
            ))}
          </ol>
          <div className="mt-auto max-md:hidden">
            <Segmented
              label={t('language')}
              value={lang}
              onChange={(v) => set({ lang: v })}
              options={[
                { value: 'tr', label: 'Türkçe' },
                { value: 'en', label: 'English' },
              ]}
            />
          </div>
        </aside>
        <form onSubmit={submit} className="flex min-h-[430px] flex-col gap-5 p-6 md:p-8">
          <div>
            <h1 className="text-xl font-semibold tracking-tight">
              {t((['setup_admin_h', 'setup_plant_h', 'setup_storage_h', 'setup_first_h'] as const)[step]!)}
            </h1>
            {step < 3 && (
              <p className="mt-1 max-w-prose text-ink-2">
                {t((['setup_admin_p', 'setup_plant_p', 'setup_storage_p'] as const)[step]!)}
              </p>
            )}
          </div>

          {step === 0 && (
            <div className="grid gap-4 sm:grid-cols-2">
              <Field label={t('full_name')}>
                <Input
                  value={f.name}
                  onChange={(e) => change({ name: e.target.value })}
                  autoComplete="name"
                  required
                  autoFocus
                />
              </Field>
              <Field label={t('username')}>
                <Input
                  value={f.username}
                  onChange={(e) => change({ username: e.target.value })}
                  autoComplete="username"
                  minLength={3}
                  pattern="\S+"
                  required
                />
              </Field>
              <Field label={t('password')} hint={t('password_rule')}>
                <Input
                  type="password"
                  value={f.password}
                  onChange={(e) => change({ password: e.target.value })}
                  autoComplete="new-password"
                  minLength={10}
                  required
                />
              </Field>
              <Field label={t('password_again')} error={differs ? t('password_differs') : undefined}>
                <Input
                  type="password"
                  value={f.again}
                  onChange={(e) => change({ again: e.target.value })}
                  autoComplete="new-password"
                  required
                />
              </Field>
            </div>
          )}

          {step === 1 && (
            <>
              <Field label={t('plant_name')}>
                <Input
                  value={f.plant}
                  onChange={(e) => change({ plant: e.target.value })}
                  placeholder={t('plant_example')}
                  required
                  autoFocus
                />
              </Field>
              <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 text-[13px] font-medium text-ink-2">
                  {t('areas')} <span className="font-normal text-ink-3">({t('optional')})</span>
                </legend>
                {f.areas.map((a, i) => (
                  <div key={i} className="flex gap-1">
                    <Input
                      value={a}
                      aria-label={`${t('area')} ${i + 1}`}
                      placeholder={i === 0 ? t('area_example') : undefined}
                      onChange={(e) => change({ areas: f.areas.map((x, k) => (k === i ? e.target.value : x)) })}
                    />
                    <IconButton
                      label={t('remove')}
                      className="size-9"
                      onClick={() => change({ areas: f.areas.filter((_, k) => k !== i) })}
                    >
                      <X size={16} />
                    </IconButton>
                  </div>
                ))}
                <Button variant="quiet" className="self-start" onClick={() => change({ areas: [...f.areas, ''] })}>
                  <Plus size={16} />
                  {t('add_area')}
                </Button>
              </fieldset>
            </>
          )}

          {step === 2 && (
            <Field label={t('folder')} hint={t('folder_hint')}>
              <Input
                value={f.storage || suggested}
                onChange={(e) => change({ storage: e.target.value })}
                className="font-mono text-[13px]"
                spellCheck={false}
                autoFocus
              />
            </Field>
          )}

          {step === 3 && (
            <div role="radiogroup" className="grid gap-3 sm:grid-cols-2">
              {([true, false] as const).map((demo) => (
                <label
                  key={String(demo)}
                  className={cx(
                    'flex cursor-pointer flex-col gap-1 rounded-lg border p-4 has-focus-visible:outline-2 has-focus-visible:outline-accent',
                    f.demo === demo ? 'border-accent bg-accent-soft' : 'border-line hover:border-line-strong',
                  )}
                >
                  <input
                    type="radio"
                    name="start"
                    className="sr-only"
                    checked={f.demo === demo}
                    onChange={() => change({ demo })}
                  />
                  <span className="font-semibold">{t(demo ? 'setup_demo' : 'setup_empty')}</span>
                  <span className="text-ink-2">{t(demo ? 'setup_demo_p' : 'setup_empty_p')}</span>
                </label>
              ))}
            </div>
          )}

          <ErrorNote error={error} />
          <div className="mt-auto flex justify-between pt-2">
            <Button variant="quiet" className={step ? '' : 'invisible'} onClick={() => setStep(step - 1)}>
              {t('back')}
            </Button>
            <Button type="submit" variant="primary" busy={busy}>
              {t(step < 3 ? 'next' : 'setup_finish')}
            </Button>
          </div>
        </form>
      </div>
    </div>
  )
}

function Recovery({ code, plant }: { code: string; plant: string }) {
  const { t } = useI18n()
  return (
    <div className="grid min-h-full place-items-center p-4">
      <div className="flex w-full max-w-lg flex-col gap-4 rounded-xl border border-line bg-panel p-8">
        <Wordmark />
        <h1 className="text-xl font-semibold tracking-tight">{t('recovery_h')}</h1>
        <p className="text-ink-2">{t('recovery_p')}</p>
        <div className="rounded-lg border border-line-strong bg-raised p-4 text-center font-mono text-lg leading-8 font-medium tracking-wide">
          {code.split('-').slice(0, 4).join('-')}
          <br />
          {code.split('-').slice(4).join('-')}
        </div>
        <p className="text-[13px] text-ink-3">
          {plant} · {new Date().toLocaleDateString()}
        </p>
        <div className="flex flex-wrap gap-2 print:hidden">
          <CopyButton text={code} />
          <Button small onClick={() => print()}>
            {t('print')}
          </Button>
          <Button
            variant="primary"
            className="ml-auto"
            onClick={() => queryClient.invalidateQueries({ queryKey: ['state'] })}
          >
            {t('recovery_done')}
          </Button>
        </div>
      </div>
    </div>
  )
}
