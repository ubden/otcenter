import { ArrowRight, Check, Download } from 'lucide-react'
import { type ReactNode, useEffect, useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../../api/client'
import { queryClient, useJobs, useLibrary, useOrder, useStatus } from '../../../api/queries'
import type { Device, Job, Version, WriteBackInput, WriteBackLook } from '../../../api/types'
import { useWriteBackLook } from '../../../api/writeback'
import { useI18n } from '../../../i18n'
import { Button, cx, DriverSays, ErrorNote, Field, Input, Loading, Modal, Tick } from '../../../ui/base'
import { DeviceArt, Mark } from '../../../ui/device'
import { PasswordInput } from '../../../ui/PasswordInput'
import { Phase, Problem, Todo } from '../cards/Steps'
import { Doubts } from '../load/Check'
import { endOf, PHASES, workOf } from './state'

const NO_ANSWERS = { name: '', safety: false, same: false, empty: false, note: '', username: '', password: '' }
type Answers = typeof NO_ANSWERS

/** Writes a stored version back into the device. The server checks every answer that is given here again. */
export function WriteBackDialog({
  device,
  version,
  job: begun,
  onClose,
}: {
  device: Device
  version: Pick<Version, 'id' | 'number'>
  /** A restore that goes on already. */
  job?: Job
  onClose: () => void
}) {
  const { t, text } = useI18n()
  const form = useRef<HTMLFormElement>(null)
  const [answers, setAnswers] = useState(NO_ANSWERS)
  const [tried, setTried] = useState(false)
  const [followed, setFollowed] = useState(begun)
  const { start, job: ordered } = useOrder((input: WriteBackInput) =>
    api<Job>('POST', `/versions/${version.id}/restore`, input),
  )
  const known = useJobs().data?.find((j) => j.id === followed?.id) ?? followed
  const job = ordered ?? known
  const phase = !job ? 'check' : job.finished_at ? 'end' : 'work'
  const looked = useWriteBackLook(version.id, phase === 'check')
  const look = looked.data
  const say = (change: Partial<Answers>) => setAnswers((was) => ({ ...was, ...change }))
  const wrong = {
    name: answers.name.trim() !== device.name,
    safety: !answers.safety,
    same: !!look?.ask_same_device && !answers.same,
  }
  const send = () => {
    setTried(true)
    if (wrong.name || wrong.safety || wrong.same) {
      requestAnimationFrame(() => {
        const field = form.current?.querySelector<HTMLElement>('[aria-invalid=true]')
        field?.focus()
        field?.parentElement?.scrollIntoView({ block: 'nearest' })
      })
      return
    }
    start.mutate(
      {
        device_name: answers.name,
        safety: answers.safety,
        same_device: answers.same,
        nothing_to_save: answers.empty,
        note: answers.note,
        username: answers.username.trim(),
        password: answers.password,
      },
      { onError: () => queryClient.invalidateQueries({ queryKey: ['write-back', version.id] }) },
    )
  }
  const again = () => {
    start.reset()
    setFollowed(undefined)
    setAnswers(NO_ANSWERS)
    setTried(false)
  }
  const title = !job
    ? t('wb_q', { n: version.number })
    : t(phase === 'end' ? endOf(job).title : `wb_${workOf(job).phase}`)
  const by = look?.way === 'program'
  return (
    <Modal
      title={title}
      onClose={onClose}
      aside={<Stage device={device} number={version.number} />}
      footer={
        <>
          {phase === 'check' && (
            <>
              <Button onClick={onClose}>{t('cancel')}</Button>
              {look?.doubts.length === 0 && (
                <Button variant="primary" type="submit" form="write-back" busy={start.isPending}>
                  {t('wb_send')}
                </Button>
              )}
            </>
          )}
          {phase === 'work' && <Button onClick={onClose}>{t('card_background')}</Button>}
          {phase === 'end' && job && workOf(job).end !== 'done' && <Button onClick={again}>{t('load_again')}</Button>}
          {phase === 'end' && (
            <Button variant="primary" onClick={onClose}>
              {t('close')}
            </Button>
          )}
        </>
      }
    >
      <Phase name={phase} title={title}>
        {phase === 'check' &&
          (!look ? (
            looked.error ? (
              <ErrorNote error={looked.error} onRetry={() => looked.refetch()} />
            ) : (
              <Loading className="px-0 py-2 sm:px-0" />
            )
          ) : look.doubts.length ? (
            <Blocked look={look} device={device} version={version.id} onClose={onClose} />
          ) : (
            <form
              ref={form}
              id="write-back"
              noValidate
              className="flex flex-col gap-6"
              onSubmit={(e) => {
                e.preventDefault()
                send()
              }}
            >
              <section>
                <h3 className="mb-3 font-semibold">{t('load_will')}</h3>
                <Todo
                  steps={[
                    t('wb_will_1'),
                    by
                      ? t('wb_will_2_program', {
                          computer: look.computer,
                          program: look.program,
                          n: version.number,
                        })
                      : t('wb_will_2', { n: version.number }),
                    t('wb_will_3'),
                  ]}
                />
              </section>
              {look.warnings.length > 0 && (
                <ul className="flex max-w-prose flex-col gap-1.5 rounded-xl bg-warn-soft px-4 py-3.5">
                  {look.warnings.map((w) => (
                    <li key={w.en} className="flex gap-2.5">
                      <Mark c="warning" size={16} className="mt-0.5 shrink-0" />
                      <span>{text(w)}</span>
                    </li>
                  ))}
                </ul>
              )}
              <section>
                <h3 className="font-semibold">{t('load_safe')}</h3>
                <p className="mt-1 max-w-prose text-ink-2">{t('wb_safe_p')}</p>
                <Answer
                  label={t('wb_safety')}
                  missing={tried && wrong.safety && t('card_tick_needed')}
                  checked={answers.safety}
                  onChange={(safety) => say({ safety })}
                />
                {look.ask_same_device && (
                  <Answer
                    label={t('wb_same_device')}
                    missing={tried && wrong.same && t('card_tick_needed')}
                    checked={answers.same}
                    onChange={(same) => say({ same })}
                  />
                )}
              </section>
              {by && (
                <section>
                  <Tick
                    className="max-w-prose"
                    label={t('wb_empty')}
                    checked={answers.empty}
                    onChange={(e) => say({ empty: e.target.checked })}
                  />
                  <p className="mt-1 max-w-prose pl-7 text-[13px] text-ink-2">{t('wb_empty_p')}</p>
                </section>
              )}
              {!by && (
                <section>
                  <h3 className="font-semibold">{t('wb_account')}</h3>
                  <p className="mt-1 max-w-prose text-ink-2">{t('wb_account_p')}</p>
                  <div className="mt-3 grid items-start gap-4 sm:grid-cols-2">
                    <Field label={`${t('device_user')} (${t('optional')})`}>
                      <Input
                        value={answers.username}
                        autoComplete="off"
                        spellCheck={false}
                        onChange={(e) => say({ username: e.target.value })}
                      />
                    </Field>
                    <Field label={`${t('device_password')} (${t('optional')})`}>
                      <PasswordInput
                        value={answers.password}
                        autoComplete="new-password"
                        onChange={(e) => say({ password: e.target.value })}
                      />
                    </Field>
                  </div>
                </section>
              )}
              <Field label={`${t('wb_note')} (${t('optional')})`}>
                <Input value={answers.note} maxLength={300} onChange={(e) => say({ note: e.target.value })} />
              </Field>
              <Field
                label={t('card_type_name', { name: device.name })}
                error={tried && wrong.name ? t('err_load_name_mismatch') : undefined}
              >
                <Input
                  value={answers.name}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={(e) => say({ name: e.target.value })}
                />
              </Field>
              <Problem error={start.error} />
            </form>
          ))}
        {phase === 'work' && job && <Underway job={job} />}
        {phase === 'end' && job && <Outcome job={job} />}
      </Phase>
    </Modal>
  )
}

/** What is in the way, how to clear it, and the way that always works. */
function Blocked({
  look,
  device,
  version,
  onClose,
}: {
  look: WriteBackLook
  device: Device
  version: string
  onClose: () => void
}) {
  const { t } = useI18n()
  const noWay = look.doubts.some((d) => d.code === 'restore_no_way' || d.code === 'restore_no_program')
  return (
    <>
      <div role="status" className="rounded-xl bg-warn-soft px-4 py-3.5">
        <p className="flex items-center gap-2.5 font-semibold">
          <Mark c="warning" size={16} />
          {t('wb_blocked')}
        </p>
        <Doubts list={look.doubts} className="mt-1.5 pl-[26px]" />
        {noWay && (
          <p className="mt-2 pl-[26px]">
            <Link
              to={`/cihaz/${device.id}?sekme=connection`}
              onClick={onClose}
              className="font-medium text-accent hover:underline"
            >
              {t('wb_to_connection')}
            </Link>
          </p>
        )}
      </div>
      <section>
        <h3 className="font-semibold">{t('wb_by_hand')}</h3>
        <p className="mt-1 max-w-prose text-ink-2">{t('wb_by_hand_p')}</p>
        <a
          href={`/api/v1/versions/${version}/zip`}
          className="mt-3 inline-flex items-center gap-2 font-medium text-accent hover:underline"
        >
          <Download size={16} />
          {t('wb_zip')}
        </a>
      </section>
    </>
  )
}

function Stage({ device, number }: { device: Device; number: number }) {
  const entry = useLibrary().byId.get(device.model_id)
  const status = useStatus(device.id)
  return (
    <div className="grid flex-1 place-items-center px-6 py-6 max-md:py-4">
      <div className="flex flex-col items-center gap-5 text-center">
        <span className="look-device">
          <DeviceArt model={entry?.model} status={status ?? null} fit={{ w: 290, h: 200 }} />
        </span>
        <p className="flex items-center gap-2.5 font-medium">
          <span className="rounded-md bg-ink/8 px-2 py-0.5 font-mono text-[13px] tabular-nums">v{number}</span>
          <ArrowRight size={16} aria-hidden="true" className="text-ink-3" />
          {device.name}
        </p>
      </div>
    </div>
  )
}

function Answer({
  label,
  missing,
  checked,
  onChange,
}: {
  label: string
  missing: string | false
  checked: boolean
  onChange: (on: boolean) => void
}) {
  return (
    <>
      <Tick
        className="mt-3 max-w-prose font-medium"
        label={label}
        checked={checked}
        aria-invalid={!!missing}
        onChange={(e) => onChange(e.target.checked)}
      />
      {missing && (
        <p role="alert" className="mt-1 pl-7 text-[13px] text-fault">
          {missing}
        </p>
      )}
    </>
  )
}

/** The three steps, and below the one that goes on now what the program says about it. */
function Underway({ job }: { job: Job }) {
  const { t } = useI18n()
  const { phase, before } = workOf(job)
  const at = PHASES.indexOf(phase)
  return (
    <>
      <p className="sr-only" role="status">
        {t(`wb_${phase}`)}
      </p>
      <ol className="steps">
        {PHASES.map((step, i) => (
          <li
            key={step}
            aria-current={i === at ? 'step' : undefined}
            className={cx('flex gap-4 pb-5 last:pb-0', i > at && 'text-ink-3')}
          >
            <span
              className={cx(
                'steps-node text-[13px] font-semibold tabular-nums',
                i === at ? 'bg-ink text-panel' : 'ring-1 ring-line-strong ring-inset',
                i < at && 'text-ink-2',
              )}
            >
              {i < at ? <Check size={14} strokeWidth={2.6} /> : i + 1}
            </span>
            <div className="min-w-0 flex-1 pt-[3px]">
              <p className={i === at ? 'font-semibold' : undefined}>
                {step === 'saving' && i < at && before ? t('wb_saved', { n: before }) : t(`wb_${step}`)}
              </p>
              {i === at && (
                <>
                  <p className="mt-1 max-w-prose text-ink-2">{t(`wb_${step}_p`)}</p>
                  {job.step && <p className="mt-2 font-mono text-[12.5px] break-all text-ink-3">{job.step}</p>}
                </>
              )}
            </div>
          </li>
        ))}
      </ol>
    </>
  )
}

/** What the device holds now, and what to do. */
export function Outcome({ job }: { job: Job }) {
  const { t, has, text: inLocale } = useI18n()
  const { text, mark } = endOf(job)
  const { before, end, after, said, phase } = workOf(job)
  const why = `err_device_${job.error_kind}`
  return (
    <div className="flex flex-col gap-4">
      <Told mark={mark}>
        <p>{t(text)}</p>
        {job.error_kind && has(why) && <p className="mt-2 font-medium">{t(why)}</p>}
        <DriverSays kind={job.error_kind ?? 'io'} words={job.error_text} />
      </Told>
      {end === 'done' && after && (
        <Told mark="warning">
          <p className="font-semibold">{t('wb_after')}</p>
          <p className="mt-1">{inLocale(after)}</p>
        </Told>
      )}
      {end === 'done' && said && (
        <div>
          <p className="font-semibold">{t('wb_said')}</p>
          <p className="mt-0.5 max-w-prose text-ink-2 [overflow-wrap:anywhere]">{said}</p>
        </div>
      )}
      {end !== 'unchanged' && before && <p className="max-w-prose text-ink-2">{t('wb_back', { n: before })}</p>}
      {end !== 'unchanged' && !before && phase !== 'saving' && (
        <p className="max-w-prose text-ink-2">{t('wb_no_back')}</p>
      )}
    </div>
  )
}

const SOFT = { ok: 'bg-raised', fault: 'bg-fault-soft', warning: 'bg-warn-soft', unknown: 'bg-raised' } as const

function Told({ mark, children }: { mark: ReturnType<typeof endOf>['mark']; children: ReactNode }) {
  const c = mark in SOFT ? (mark as keyof typeof SOFT) : 'unknown'
  return (
    <div
      role={c === 'fault' || c === 'warning' ? 'alert' : 'status'}
      className={cx('flex items-start gap-3 rounded-xl px-4 py-3.5', SOFT[c])}
    >
      <Mark c={mark} size={18} className="mt-0.5" />
      <div className="min-w-0 max-w-prose flex-1 [overflow-wrap:anywhere]">{children}</div>
    </div>
  )
}

/** A dialog must not disappear with the page that opened it, so this lives as long as the job is known. */
export function useWriteBackDialog(device: Device | undefined) {
  const [open, setOpen] = useState<{ version: Pick<Version, 'id' | 'number'>; job?: Job }>()
  const id = device?.id
  // Another device closes the dialog of the last one.
  useEffect(() => setOpen(undefined), [id])
  return {
    open: setOpen,
    dialog: open && device && <WriteBackDialog device={device} {...open} onClose={() => setOpen(undefined)} />,
  }
}
