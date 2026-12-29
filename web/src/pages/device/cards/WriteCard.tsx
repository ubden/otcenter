import { useMutation } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { useCardOrder } from '../../../api/cards'
import { ApiError, api } from '../../../api/client'
import type { CardImage, CardLook, CardWriteInput, Job, PresentContent } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, Facts, Field, Input, Modal, Tick } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { fileSize } from '../history/words'
import { ChooseCard, useCardWords, useChoice } from './ChooseCard'
import { endedTitle, Written } from './Ended'
import { Bound, CardStage, Phase, Problem, StepOf, type Subject, TakeOut } from './Steps'
import { Working } from './Working'
import { doubtsOf, workOf } from './work'

/** Puts an image on a card. The server checks every answer that is given here again. */
export function WriteCard({ subject, image, onClose }: { subject: Subject; image: CardImage; onClose: () => void }) {
  const { t, locale } = useI18n()
  const words = useCardWords()
  const { device, usual } = subject
  const form = useRef<HTMLFormElement>(null)
  const look = useMutation({ mutationFn: (disk: number) => api<CardLook>('GET', `/cards/${disk}`) })
  const [present, setPresent] = useState<PresentContent>('save')
  const [name, setName] = useState('')
  const [safety, setSafety] = useState(false)
  const [other, setOther] = useState(false)
  /** What is missing is named only after somebody wanted to go on. */
  const [tried, setTried] = useState(false)
  const line = useRef<AbortController>(undefined)
  /** Whoever closes the dialog while the server is still looking at the card has not agreed. */
  useEffect(() => () => line.current?.abort(), [])
  const { start, job } = useCardOrder((input: CardWriteInput) => {
    line.current = new AbortController()
    return api<Job>('POST', `/card-images/${image.id}/write`, input, line.current.signal)
  })
  const phase = job ? (job.finished_at ? 'end' : 'work') : look.data ? 'check' : 'pick'
  const choice = useChoice({ on: phase === 'pick', need: image.size })
  const found = look.data?.card
  const card = found ?? choice.chosen

  const code = start.error instanceof ApiError ? start.error.code : undefined
  const doubts = doubtsOf(image.content, usual, found?.content ?? null)
  if (!doubts.length && code === 'card_kind_differs') doubts.push('card_other_image')
  const odd = doubts.length > 0
  const bound = usual === 'simatic' || image.content === 'simatic'
  const missing = {
    name: name.trim() !== device.name,
    safety: !safety,
    other: odd && !other,
  }

  const again = () => {
    start.reset()
    look.reset()
    // Every answer was about the card that was looked at. The next one may be another.
    setPresent('save')
    setName('')
    setSafety(false)
    setOther(false)
    setTried(false)
  }
  const send = () => {
    setTried(true)
    if (missing.name || missing.safety || missing.other) {
      requestAnimationFrame(() => form.current?.querySelector<HTMLElement>('[aria-invalid=true]')?.focus())
      return
    }
    if (look.data)
      start.mutate({
        disk: look.data.card.number,
        token: look.data.token,
        device_name: name,
        safety,
        present,
        other_kind: odd && other,
      })
  }

  const title = {
    pick: t('card_pick_write'),
    check: t('card_check'),
    work: t('card_writing'),
    end: job ? t(endedTitle(job, 'card_written')) : '',
  }[phase]
  const share = job?.total ? job.done / job.total : 0
  const failed = job?.state === 'failed'
  const emptied = !!job && workOf(job).touched && !workOf(job).written
  const art = {
    pick: card ? { step: 'read', size: card.size } : { absent: true },
    // It is not empty: something is on it that will be gone.
    check: { step: 'verify', size: card?.size },
    work:
      job?.step === 'check_image' || !job?.step
        ? { step: 'verify', size: card?.size }
        : { step: job.step, share, size: card?.size },
    end: failed ? { step: emptied ? 'read' : 'verify', size: card?.size } : { size: image.size },
  }[phase]
  return (
    <Modal
      title={title}
      onClose={onClose}
      aside={
        <CardStage subject={subject} art={art}>
          <p className="font-medium">{card?.name ?? device.name}</p>
          <p className="mt-0.5 text-[13px] text-ink-2">
            {t('card_image_of', { t: words.at(image.at), size: fileSize(image.size, locale) })}
          </p>
        </CardStage>
      }
      footer={
        <>
          {phase !== 'end' && <StepOf n={phase === 'pick' ? 1 : phase === 'check' ? 2 : 3} all={3} />}
          {phase === 'pick' && (
            <>
              <Button onClick={onClose}>{t('cancel')}</Button>
              <Button
                variant="primary"
                disabled={!card}
                busy={look.isPending}
                onClick={() => card && look.mutate(card.number)}
              >
                {t(look.isPending ? 'card_looking' : 'next')}
              </Button>
            </>
          )}
          {phase === 'check' && (
            <>
              <Button disabled={start.isPending} onClick={again}>
                {t('back')}
              </Button>
              <Button variant="danger" type="submit" form="card-write" busy={start.isPending}>
                {t(start.isPending ? 'card_looking' : 'card_write')}
              </Button>
            </>
          )}
          {phase === 'work' && <Button onClick={onClose}>{t('card_background')}</Button>}
          {phase === 'end' && (
            <Button variant={failed ? 'plain' : 'primary'} onClick={onClose}>
              {t('close')}
            </Button>
          )}
          {phase === 'end' && failed && (
            <Button
              variant="primary"
              onClick={() => {
                again()
                choice.pick(undefined)
              }}
            >
              {t('card_write_again')}
            </Button>
          )}
        </>
      }
    >
      <Phase name={phase} title={title}>
        {phase === 'pick' && (
          <>
            <p className="max-w-prose text-ink-2">{t('card_pick_write_p')}</p>
            <ChooseCard choice={choice} />
            <details className="group">
              <summary className="w-fit text-[13px] font-medium text-accent hover:underline">
                {t('card_still_in')}
              </summary>
              <div className="pt-4">
                <p className="mb-4 max-w-prose font-medium">{t('card_out_first')}</p>
                <TakeOut subject={subject} />
              </div>
            </details>
            {look.isPending && (
              <p role="status" className="text-ink-2">
                {t('card_looking_p')}
              </p>
            )}
            <Problem error={look.error} />
          </>
        )}
        {phase === 'check' && found && (
          <form
            ref={form}
            id="card-write"
            noValidate
            className="flex flex-col gap-6"
            onSubmit={(e) => {
              e.preventDefault()
              send()
            }}
          >
            <section>
              <h3 className="mb-2 font-semibold">{t('card_now')}</h3>
              <Facts
                rows={[
                  [t('card_card'), found.name || t('card_unnamed')],
                  [t('card_size'), fileSize(found.size, locale)],
                  [t('card_content'), words.contentOnly(found.content)],
                  [t('card_volumes'), words.volumes(found)],
                ]}
              />
              <p className="mt-3 max-w-prose font-medium">{t('card_replaced')}</p>
            </section>
            <fieldset>
              <legend className="mb-2 font-semibold">{t('card_present')}</legend>
              <div className="flex flex-col gap-2">
                {(['save', 'may_be_lost'] as const).map((way) => (
                  <label key={way} className="flex cursor-pointer items-start gap-3">
                    <input
                      type="radio"
                      name="present"
                      checked={present === way}
                      onChange={() => setPresent(way)}
                      className="mt-0.5 size-4.5 shrink-0 appearance-none rounded-full border border-line-strong bg-panel checked:border-[5.5px] checked:border-ink"
                    />
                    <span>
                      <span className="font-medium">{t(`card_present_${way}`)}</span>
                      <span className="block text-[13px] text-ink-2">
                        {t(`card_present_${way}_p`, { size: fileSize(found.size, locale) })}
                      </span>
                    </span>
                  </label>
                ))}
              </div>
            </fieldset>
            {odd && (
              <div className="flex items-start gap-3 rounded-xl bg-warn-soft px-4 py-3.5">
                <Mark c="warning" size={18} className="mt-0.5" />
                <div>
                  {doubts.map((doubt) => (
                    <p key={doubt} className="max-w-prose not-first:mt-1.5">
                      {t(doubt, { content: words.content(image.content) })}
                    </p>
                  ))}
                  <Tick
                    className="mt-3 font-medium"
                    label={t('card_other_yes')}
                    checked={other}
                    aria-invalid={tried && missing.other}
                    onChange={(e) => setOther(e.target.checked)}
                  />
                  <Missing show={tried && missing.other}>{t('card_tick_needed')}</Missing>
                </div>
              </div>
            )}
            <div>
              <Tick
                label={t('card_safety')}
                checked={safety}
                aria-invalid={tried && missing.safety}
                onChange={(e) => setSafety(e.target.checked)}
              />
              <Missing show={tried && missing.safety}>{t('err_card_safety_needed')}</Missing>
            </div>
            <Field
              label={t('card_type_name', { name: device.name })}
              error={tried && missing.name ? t('err_card_name_mismatch') : undefined}
            >
              <Input value={name} autoComplete="off" spellCheck={false} onChange={(e) => setName(e.target.value)} />
            </Field>
            {bound && <Bound />}
            {/* Another card, or another content: what was agreed to above is no longer true. */}
            <Problem error={start.error} onRetry={code === 'card_changed' ? again : undefined} />
          </form>
        )}
        {phase === 'work' && job && <Working job={job} />}
        {phase === 'end' && job && <Written job={job} bound={bound} />}
      </Phase>
    </Modal>
  )
}

const Missing = ({ show, children }: { show: boolean; children: string }) => (
  <p role="alert" className={cx('mt-1 pl-7 text-[13px] text-fault', !show && 'hidden')}>
    {children}
  </p>
)
