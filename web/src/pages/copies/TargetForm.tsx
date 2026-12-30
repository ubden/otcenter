import { type FormEvent, useEffect, useRef, useState } from 'react'
import { api } from '../../api/client'
import { useAppState, useChange } from '../../api/queries'
import type { CopyTarget, CopyTargetInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, Field, Input, Modal, Tick } from '../../ui/base'
import { timeOfDay } from '../../ui/clock'
import { Phase, Problem } from '../device/cards/Steps'
import { FolderFields, KindPicker } from './fields'
import { freshInput, inputOf, type Kind, kindOf, placeKey, settled } from './state'
import { TrialLines, useTrial } from './Trial'
import { Way } from './Way'

const STEPS = ['place', 'folder', 'rules'] as const
type Step = (typeof STEPS)[number]

/** Adds a place for second copies or changes one, in three small steps. */
export function TargetForm({ target, onClose }: { target?: CopyTarget; onClose: () => void }) {
  const { t } = useI18n()
  const [step, setStep] = useState<Step>(target ? 'folder' : 'place')
  const [kind, setKind] = useState<Kind>(target ? kindOf(target) : 'nas')
  const [input, setInput] = useState<CopyTargetInput>(() => (target ? inputOf(target) : freshInput()))
  const trial = useTrial()
  const form = useRef<HTMLFormElement>(null)
  // Every step starts at its first question.
  useEffect(() => {
    const find = (what: string) => form.current?.querySelector<HTMLElement>(what)
    ;(find('[type=radio]:checked') ?? find('input'))?.focus()
  }, [step])
  const change = (c: Partial<CopyTargetInput>) => setInput((old) => ({ ...old, ...c }))
  const save = useChange(
    (i: CopyTargetInput) => api<CopyTarget>(target ? 'PUT' : 'POST', `/copies${target ? `/${target.id}` : ''}`, i),
    'copies',
    'copied',
  )
  const suggested = t(`copy_name_${kind}`)
  const moved = !target || placeKey(input) !== placeKey(inputOf(target))
  const good = trial.isGood(input)
  const at = STEPS.indexOf(step)
  const last = at === STEPS.length - 1
  // Nobody finds out on the last page that the folder was wrong.
  const tries = step === 'folder' && moved && !good
  const go = (to: Step) => {
    save.reset()
    setStep(to)
  }
  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (save.isPending || trial.running) return
    if (tries) return void trial.run(input, { id: target?.id })
    if (!last) return go(STEPS[at + 1]!)
    save.mutate({ ...settled(input), kind, name: input.name.trim() || suggested }, { onSuccess: onClose })
  }
  /** Those behind lie open, and with a working place the others too. */
  const reachable = (i: number) => i !== at && !save.isPending && (i < 2 ? i < at || !!target : !moved || good)

  return (
    <Modal
      title={target ? t('copy_edit_h', { name: target.name }) : t('copy_add_h')}
      onClose={onClose}
      aside={<FormStage kind={kind} name={input.name.trim() || suggested} trial={trial} input={input} />}
      footer={
        <>
          {at > 0 && (
            <Button className="mr-auto" variant="quiet" disabled={save.isPending} onClick={() => go(STEPS[at - 1]!)}>
              {t('back')}
            </Button>
          )}
          {!at && <Button onClick={onClose}>{t('cancel')}</Button>}
          {step === 'folder' && !tries && (
            <Button busy={trial.running} onClick={() => trial.run(input, { id: target?.id })}>
              {t('copy_try_again')}
            </Button>
          )}
          <Button type="submit" form="copy-target" variant="primary" busy={save.isPending || trial.running}>
            {t(
              tries
                ? trial.running
                  ? 'copy_trying'
                  : 'copy_try'
                : !last
                  ? 'next'
                  : save.isPending
                    ? moved
                      ? 'copy_trying'
                      : 'save'
                    : target
                      ? 'save'
                      : 'copy_save',
            )}
          </Button>
        </>
      }
    >
      <ol className="mb-6 flex gap-2" aria-label={t('copy_steps')}>
        {STEPS.map((s, i) => (
          <li key={s} aria-current={i === at ? 'step' : undefined} className="min-w-0 flex-1">
            <button
              type="button"
              disabled={!reachable(i)}
              onClick={() => go(s)}
              className={cx(
                'w-full rounded-lg pb-1 text-left text-[13px] font-medium outline-offset-4 enabled:hover:underline',
                i === at ? 'text-ink' : i < at || reachable(i) ? 'text-ink-2' : 'text-ink-3',
              )}
            >
              <span
                className={cx(
                  'mb-2 block h-1 rounded-full transition-colors duration-300',
                  i <= at ? 'bg-ink' : 'bg-line-strong',
                )}
              />
              {t(`copy_f_${s}`)}
            </button>
          </li>
        ))}
      </ol>
      <form ref={form} id="copy-target" onSubmit={submit}>
        <Phase name={step} title={t(`copy_f_${step}`)}>
          {step === 'place' && (
            <>
              <h3 className="text-lg font-semibold">{t('copy_f_place_q')}</h3>
              <KindPicker value={kind} onChange={setKind} />
            </>
          )}
          {step === 'folder' && (
            <>
              <FolderFields kind={kind} value={input} onChange={change} kept={target?.has_password} />
              {trial.isAbout(input) ? (
                <TrialLines trial={trial} />
              ) : (
                <p className="text-[13px] text-ink-2">{t('copy_t_none')}</p>
              )}
            </>
          )}
          {step === 'rules' && <Rules input={input} change={change} suggested={suggested} fresh={!target} />}
          <Problem error={save.error} />
        </Phase>
      </form>
    </Modal>
  )
}

function Rules({
  input,
  change,
  suggested,
  fresh,
}: {
  input: CopyTargetInput
  change: (c: Partial<CopyTargetInput>) => void
  suggested: string
  fresh: boolean
}) {
  const { t } = useI18n()
  return (
    <>
      <div className="grid items-start gap-4 sm:grid-cols-2">
        <Field label={t('copy_f_name')} hint={fresh ? t('copy_f_name_p') : undefined}>
          <Input
            value={input.name}
            placeholder={suggested}
            maxLength={60}
            onChange={(e) => change({ name: e.target.value })}
          />
        </Field>
        <Field label={t('copy_f_daily')} hint={t('copy_f_daily_p')}>
          <Input
            type="time"
            required
            value={timeOfDay(input.daily_at)}
            onChange={(e) => {
              const [h, m] = e.target.value.split(':').map(Number)
              if (h !== undefined && m !== undefined) change({ daily_at: h * 60 + m })
            }}
          />
        </Field>
      </div>
      <fieldset className="flex flex-col gap-4">
        <legend className="mb-3 font-semibold">{t('copy_f_what')}</legend>
        <Tick checked disabled label={<Taken title={t('copy_f_always')} text={t('copy_f_always_p')} />} />
        <Tick
          checked={input.images}
          onChange={(e) => change({ images: e.target.checked })}
          label={<Taken title={t('copy_f_images')} text={t('copy_f_images_p')} />}
        />
        <Tick
          checked={input.screens}
          onChange={(e) => change({ screens: e.target.checked })}
          label={<Taken title={t('copy_f_screens')} text={t('copy_f_screens_p')} />}
        />
      </fieldset>
    </>
  )
}

const Taken = ({ title, text }: { title: string; text: string }) => (
  <>
    <span className="block font-medium">{title}</span>
    <span className="block text-[13px] text-ink-2">{text}</span>
  </>
)

/** The way that is being set up. It closes as soon as the place has answered. */
function FormStage({
  kind,
  name,
  trial,
  input,
}: {
  kind: Kind
  name: string
  trial: ReturnType<typeof useTrial>
  input: CopyTargetInput
}) {
  const { t } = useI18n()
  const storage = useAppState().data?.storage
  const about = trial.isAbout(input)
  const good = trial.isGood(input)
  const failed = about && !trial.running && !good
  return (
    <div className="flex flex-1 flex-col justify-center gap-6 px-6 py-5 md:py-8">
      <Way
        large
        from={{ place: 'here', name: t('network_here'), on: true }}
        to={{ place: kind, name, on: good || (about && trial.told.length > 0 && !failed) }}
        wire={good ? 'whole' : failed ? 'cut' : 'none'}
        share={about && trial.running ? null : undefined}
        busy={trial.running}
        mark={failed ? 'warning' : undefined}
      />
      {storage && (
        <p className="text-center text-[13px] break-words text-ink-3 max-md:hidden">
          {t('storage_folder')}
          <span className="block font-mono text-[12.5px] text-ink-2">{storage}</span>
        </p>
      )}
    </div>
  )
}
