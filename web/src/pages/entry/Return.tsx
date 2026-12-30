import { useQuery, useQueryClient } from '@tanstack/react-query'
import { type FormEvent, type ReactNode, useEffect, useRef, useState } from 'react'
import { ApiError, api } from '../../api/client'
import { useAppState } from '../../api/queries'
import type { RestoreFound, RestoreInput, RestoreLook, RestoreState } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote, Field, Input, Select } from '../../ui/base'
import { Mark } from '../../ui/device'
import { Wordmark } from '../../ui/Shell'
import { DISPLAY } from '../../ui/stage'
import { type Folder, FolderFields } from '../copies/fields'
import { isShare } from '../copies/state'
import { Way } from '../copies/Way'
import { useSpan } from '../device/cards/Working'
import { follow, paceOf, type Sample } from '../device/cards/work'
import { fileSize } from '../device/history/words'
import { Elsewhere, HERE } from './Elsewhere'
import { enter } from './enter'
import { Frame } from './Frame'
import { againAt, chosenOf } from './found'

const MB = 1 << 20
const STEPS = ['folder', 'found', 'code', 'run'] as const
type Step = (typeof STEPS)[number]
const RUN_STEPS = ['database', 'files', 'history', 'finish'] as const

/** The work goes on in the server, so a page that was closed finds it again. */
export const useRestore = () =>
  useQuery({
    queryKey: ['restore'],
    queryFn: () => api<RestoreState>('GET', '/restore'),
    refetchInterval: (q) => (q.state.data?.phase === 'running' ? 1000 : false),
    staleTime: 0,
  })

/** Brings an old installation back to this computer: folder, what was found, code, progress, end. */
export function Return({ onBack }: { onBack: () => void }) {
  const { t, error: words } = useI18n()
  const client = useQueryClient()
  const suggested = useAppState().data?.suggested_storage ?? ''
  const state = useRestore().data
  const [step, setStep] = useState<Step>(state && state.phase !== 'idle' ? 'run' : 'folder')
  const [folder, setFolder] = useState<Folder>({ path: '', username: '', password: '' })
  const [found, setFound] = useState<RestoreFound[]>([])
  const [chosen, setChosen] = useState<string>()
  const [day, setDay] = useState('')
  const [code, setCode] = useState('')
  const [storage, setStorage] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<unknown>()
  const at = STEPS.indexOf(step)
  const pick = chosenOf(found, chosen)
  const move = (to: Step) => {
    setError(undefined)
    setStep(to)
  }

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (busy) return
    if (step === 'found') return move('code')
    setBusy(true)
    setError(undefined)
    const from: RestoreLook = { path: folder.path.trim(), username: folder.username, password: folder.password ?? '' }
    try {
      if (step === 'folder') {
        const list = await api<RestoreFound[]>('POST', '/restore/look', from)
        setFound(list)
        setChosen(list[0]?.folder)
        setDay('')
        setStep('found')
      } else if (pick) {
        const input: RestoreInput = {
          ...from,
          installation: pick.installation,
          folder: pick.folder,
          day: day || null,
          storage,
          recovery_code: code,
        }
        client.setQueryData(['restore'], await api<RestoreState>('POST', '/restore', input))
        setStep('run')
      }
    } catch (err) {
      setError(err)
    }
    setBusy(false)
  }

  const badCode = error instanceof ApiError && error.code.endsWith('_recovery_code')
  const refused = error instanceof ApiError && error.code === 'forbidden'
  const place = !folder.path || isShare(folder.path) ? 'nas' : 'disk'
  const running = step === 'run' && state?.phase === 'running'
  const done = step === 'run' && state?.phase === 'done'
  const failed = step === 'run' && state?.phase === 'failed'
  const share = state?.total ? Math.min(1, state.done / state.total) : null
  return (
    <Frame
      stage={
        <>
          <div className="px-5 pt-5 sm:px-8 sm:pt-7">
            <Wordmark className="max-lg:hidden" />
            <p
              className={cx(
                'max-lg:truncate lg:mt-10 lg:line-clamp-2 lg:pb-1',
                DISPLAY,
                !pick && !done && 'text-ink-3',
              )}
            >
              {pick?.plant || t('return_none')}
            </p>
          </div>
          <div className="grid flex-1 place-items-center px-5 sm:px-10">
            <div className="w-full max-w-xl">
              <Way
                large
                from={{ place, name: t('return_copy'), on: found.length > 0 || running || done }}
                to={{ place: 'here', name: t('network_here'), on: done }}
                wire={done ? 'whole' : failed ? 'cut' : 'none'}
                share={running ? share : undefined}
                busy={running}
                mark={failed ? 'warning' : undefined}
              />
            </div>
          </div>
        </>
      }
    >
      <form key={step} onSubmit={submit} className="stage-in flex flex-col gap-6">
        {step === 'run' ? (
          <Outcome
            state={state}
            onAgain={() => move(againAt(pick))}
            onOpen={() => {
              client.removeQueries({ queryKey: ['restore'] })
              enter()
            }}
          />
        ) : (
          <>
            <Head step={step} empty={step === 'found' && !found.length} />
            {((!HERE && step === 'folder') || refused) && <Elsewhere refused={refused} />}
            {step === 'folder' && (
              <FolderFields
                tall
                autoFocus
                kind={place}
                value={folder}
                onChange={(c) => setFolder((old) => ({ ...old, ...c }))}
                hint={t('return_folder_hint')}
                account={t('return_account_hint')}
              />
            )}
            {step === 'found' && found.length > 0 && (
              <FoundList list={found} chosen={chosen} onChoose={setChosen} day={day} onDay={setDay} />
            )}
            {step === 'code' && (
              <>
                <Field label={t('return_code')} hint={t('return_code_hint')} error={badCode ? words(error) : undefined}>
                  <Input
                    value={code}
                    onChange={(e) => {
                      setCode(e.target.value.toUpperCase())
                      setError(undefined)
                    }}
                    placeholder="XXXXX-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX"
                    className="h-11 font-mono text-[13px]"
                    spellCheck={false}
                    autoCapitalize="characters"
                    autoComplete="off"
                    required
                    autoFocus
                  />
                </Field>
                <Field label={t('storage_folder')} hint={t('return_storage_hint')}>
                  <Input
                    value={storage}
                    onChange={(e) => setStorage(e.target.value)}
                    placeholder={suggested}
                    className="h-11 font-mono text-[13px]"
                    spellCheck={false}
                  />
                </Field>
              </>
            )}
            {!badCode && !refused && <ErrorNote error={error} />}
            <div className="mt-2 flex flex-wrap items-center gap-2">
              {!(step === 'found' && !found.length) && (
                <Button type="submit" variant="primary" busy={busy} className="h-11 px-6">
                  {t(
                    step === 'folder'
                      ? busy
                        ? 'return_looking'
                        : 'return_look'
                      : step === 'code'
                        ? 'return_go'
                        : 'next',
                  )}
                </Button>
              )}
              <Button
                variant={step === 'found' && !found.length ? 'plain' : 'quiet'}
                className="h-11"
                disabled={busy}
                onClick={() => (at ? move(STEPS[at - 1]!) : onBack())}
              >
                {t(at ? 'back' : 'return_leave')}
              </Button>
            </div>
          </>
        )}
      </form>
    </Frame>
  )
}

/** The heading takes the focus, so that a screen reader begins with it. */
function Title({ children, text }: { children: ReactNode; text?: ReactNode }) {
  const ref = useRef<HTMLHeadingElement>(null)
  useEffect(() => {
    if (!ref.current?.closest('form')?.contains(document.activeElement)) ref.current?.focus()
  }, [])
  return (
    <div>
      <h1 ref={ref} tabIndex={-1} className={cx('outline-none', DISPLAY)}>
        {children}
      </h1>
      {text && <p className="mt-3 max-w-prose text-ink-2">{text}</p>}
    </div>
  )
}

function Head({ step, empty }: { step: Exclude<Step, 'run'>; empty: boolean }) {
  const { t } = useI18n()
  return empty ? (
    <Title text={t('return_empty_p')}>{t('return_empty_h')}</Title>
  ) : (
    <Title text={t(`return_${step}_p`)}>{t(`return_${step}_h`)}</Title>
  )
}

/** The installations in the folder; mostly there is one. */
function FoundList({
  list,
  chosen,
  onChoose,
  day,
  onDay,
}: {
  list: RestoreFound[]
  chosen: string | undefined
  onChoose: (folder: string) => void
  day: string
  onDay: (day: string) => void
}) {
  const { t, ago, when, locale } = useI18n()
  const { days, day: last } = chosenOf(list, chosen) ?? { days: [], day: '' }
  const dayName = (d: string) => new Date(`${d}T12:00`).toLocaleDateString(locale, { dateStyle: 'full' })
  /** Somebody may have duplicated the folder; then only its name tells which is which. */
  const isTwice = (f: RestoreFound) => list.some((o) => o !== f && o.installation === f.installation)
  return (
    <>
      <div role="radiogroup" aria-label={t('return_found_h')} className="divide-y divide-line border-y border-line">
        {list.map((f) => (
          <label
            key={f.folder}
            className="-mx-3 flex cursor-pointer gap-4 rounded-xl px-3 py-4 has-focus-visible:outline-2 has-focus-visible:outline-accent"
          >
            <input
              type="radio"
              name="installation"
              className="sr-only"
              checked={f.folder === chosen}
              onChange={() => {
                onChoose(f.folder)
                onDay('')
              }}
              // biome-ignore lint/a11y/noAutofocus: the first question of this step
              autoFocus={f.folder === chosen}
            />
            <span
              aria-hidden="true"
              className={cx(
                'mt-0.5 size-4.5 shrink-0 rounded-full border transition-[border-width,border-color]',
                f.folder === chosen ? 'border-[5.5px] border-ink' : 'border-line-strong',
              )}
            />
            <span className="min-w-0">
              <span className="block text-[15px] font-semibold break-words">{f.plant || t('return_none')}</span>
              {f.computer ? (
                <>
                  <span className="mt-0.5 block text-ink-2 tabular-nums">
                    {t('return_holds', { d: f.devices, n: f.versions, size: fileSize(f.size, locale) })}
                  </span>
                  <span className="block text-[13px] text-ink-3" title={when(f.at)}>
                    {t('return_from', { name: f.computer, ago: ago(f.at) })}
                  </span>
                </>
              ) : (
                <span className="mt-0.5 block text-ink-2">{t('return_nameless')}</span>
              )}
              {isTwice(f) && (
                <span className="block font-mono text-[12.5px] text-ink-3 [overflow-wrap:anywhere]">{f.folder}</span>
              )}
            </span>
          </label>
        ))}
      </div>
      {days.length > 1 && (
        <Field
          label={t('return_day')}
          hint={days[0]! > last ? t('return_day_ahead', { day: dayName(days[0]!) }) : t('return_day_hint')}
        >
          <Select value={day} onChange={(e) => onDay(e.target.value)} className="h-11">
            <option value="">{t('return_day_last', { day: dayName(last) })}</option>
            {days
              .filter((d) => d !== last)
              .map((d) => (
                <option key={d} value={d}>
                  {dayName(d)}
                </option>
              ))}
          </Select>
        </Field>
      )}
    </>
  )
}

/** The progress, and what came of it. */
function Outcome({
  state,
  onAgain,
  onOpen,
}: {
  state: RestoreState | undefined
  onAgain: () => void
  onOpen: () => void
}) {
  const { t, locale, error } = useI18n()
  const span = useSpan()
  const path = useRef<Sample[]>([])
  const [halting, setHalting] = useState(false)
  useEffect(() => {
    if (state && path.current.at(-1)?.done !== state.done)
      path.current = follow(path.current, { at: Date.now(), done: state.done })
  }, [state])
  if (!state || state.phase === 'idle') return <Title text={t('loading')}>{t('return_run_h')}</Title>
  if (state.phase === 'running') {
    const step = RUN_STEPS.find((s) => s === state.step)
    const share = state.total ? Math.min(1, state.done / state.total) : 0
    const pace = state.total ? paceOf(path.current, state.total, Date.now()) : undefined
    return (
      <>
        <Title text={t('return_run_p')}>{t('return_run_h')}</Title>
        <div>
          <span aria-hidden="true" className="block h-2 overflow-hidden rounded-[3px] bg-line">
            <span
              className="block h-full origin-left bg-ink transition-transform duration-700"
              style={{ transform: `scaleX(${share})` }}
            />
          </span>
          <p className="mt-3 font-medium" role="status">
            {step && t(`return_step_${step}`)}
          </p>
          <p className="text-ink-2 tabular-nums">
            {state.total > 0 &&
              `${fileSize(state.done * MB, locale)} / ${fileSize(state.total * MB, locale)}${pace ? ` · ${t('card_left', { t: span(pace.left) })}` : ''}`}
          </p>
          <span
            className="sr-only"
            role="progressbar"
            aria-label={t('return_run_h')}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(share * 100)}
          />
        </div>
        <Button
          className="self-start"
          busy={halting}
          onClick={() => {
            setHalting(true)
            api('POST', '/restore/stop').catch(() => setHalting(false))
          }}
        >
          {t(halting ? 'card_stopping' : 'card_stop')}
        </Button>
      </>
    )
  }
  if (state.phase === 'failed') {
    const stopped = state.code === 'copy_stopped'
    return (
      <>
        <Title text={t('return_failed_p')}>{t(stopped ? 'return_stopped_h' : 'return_failed_h')}</Title>
        {!stopped && (
          <p role="alert" className="flex gap-2.5 [overflow-wrap:anywhere]">
            <Mark c="fault" size={16} className="mt-0.5" />
            {error(new ApiError(409, state.code ?? 'internal', state.detail))}
          </p>
        )}
        <Button variant="primary" className="h-11 self-start px-6" onClick={onAgain}>
          {t(stopped ? 'card_go_on' : 'retry')}
        </Button>
      </>
    )
  }
  return (
    <>
      <Title text={t('return_done_p', { n: state.files - state.not_compared })}>{t('return_done_h')}</Title>
      {state.missing > 0 && (
        <div>
          <p className="flex gap-2.5 font-medium">
            <Mark c="warning" size={16} className="mt-0.5" />
            {t('return_missing_h', { n: state.missing })}
          </p>
          <p className="mt-1 pl-6.5 text-ink-2">{t('return_missing_p')}</p>
          <ul className="mt-2 max-h-40 overflow-y-auto pl-6.5 font-mono text-[12.5px] text-ink-2 [overflow-wrap:anywhere]">
            {state.missing_files.map((f) => (
              <li key={f}>{f}</li>
            ))}
            {state.missing > state.missing_files.length && <li>…</li>}
          </ul>
        </div>
      )}
      <dl className="divide-y divide-line border-y border-line text-[13px] [&_dd]:text-ink-2 [&_dt]:font-medium [&>div]:py-3">
        {state.missing_images > 0 && (
          <div>
            <dt>{t('return_images_h', { n: state.missing_images })}</dt>
            <dd>{t('return_images_p')}</dd>
          </div>
        )}
        {state.missing_screens > 0 && (
          <div>
            <dt>{t('return_screens_h', { n: state.missing_screens })}</dt>
            <dd>{t('return_screens_p')}</dd>
          </div>
        )}
        {state.not_compared > 0 && (
          <div>
            <dt>{t('return_unknown_h', { n: state.not_compared })}</dt>
            <dd>{t('return_unknown_p')}</dd>
          </div>
        )}
        <div>
          <dt>{t('return_accounts_h')}</dt>
          <dd>{t('return_accounts_p')}</dd>
        </div>
        <div>
          <dt>{t('return_off_h')}</dt>
          <dd>{t('return_off_p')}</dd>
        </div>
      </dl>
      <Button variant="primary" className="h-11 self-start px-6" onClick={onOpen}>
        {t('return_open_login')}
      </Button>
    </>
  )
}
