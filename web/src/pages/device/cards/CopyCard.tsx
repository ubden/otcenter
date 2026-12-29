import { useState } from 'react'
import { useCardImages } from '../../../api/cards'
import { api } from '../../../api/client'
import { useOrder } from '../../../api/queries'
import type { CardCopyInput, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, Field, Input, Modal } from '../../../ui/base'
import { fileSize } from '../history/words'
import { ChooseCard, useCardWords, useChoice } from './ChooseCard'
import { Copied, endedTitle } from './Ended'
import { CardStage, Phase, Problem, StepOf, type Subject, TakeOut } from './Steps'
import { Working } from './Working'
import { workOf } from './work'

/** From the card in the device to its image, step by step. */
export function CopyCard({ subject, onClose, onAdd }: { subject: Subject; onClose: () => void; onAdd: () => void }) {
  const { t, locale } = useI18n()
  const words = useCardWords()
  const { device } = subject
  const [out, setOut] = useState(false)
  const [note, setNote] = useState('')
  const { start, job } = useOrder((disk: number) =>
    api<Job>('POST', `/devices/${device.id}/card-images/copy`, { disk, note } satisfies CardCopyInput),
  )
  const phase = !job ? (out ? 'pick' : 'out') : job.finished_at ? 'end' : 'work'
  const failed = job?.state === 'failed'
  const choice = useChoice({ on: phase === 'pick', suggest: true })
  const card = choice.chosen
  const image = useCardImages(device.id).data?.images.find((i) => job && i.id === workOf(job).image)
  const title = {
    out: t('card_out'),
    pick: t('card_pick'),
    work: t('card_reading'),
    end: job ? t(endedTitle(job, image?.unreadable.length ? 'card_copied_partly' : 'card_copied')) : '',
  }[phase]

  const art = {
    out: {},
    pick: card ? { size: card.size } : { absent: true },
    work: { step: job?.step || 'read', share: job?.total ? job.done / job.total : 0, size: card?.size },
    end: image ? { size: image.size, unreadable: image.unreadable } : { step: 'read', size: card?.size },
  }[phase]
  return (
    <Modal
      title={title}
      onClose={onClose}
      aside={
        <CardStage
          subject={subject}
          art={phase === 'pick' && card ? { ...art, step: 'read' } : art}
          device={phase === 'out'}
        >
          <p className="font-medium">{phase === 'out' || !card ? device.name : card.name}</p>
          {phase !== 'out' && card && (
            <p className="mt-0.5 text-[13px] text-ink-2">
              {[fileSize(card.size, locale), words.content(card.content)].join(' · ')}
            </p>
          )}
        </CardStage>
      }
      footer={
        <>
          {phase !== 'end' && <StepOf n={phase === 'out' ? 1 : phase === 'pick' ? 2 : 3} all={3} />}
          {phase === 'out' && (
            <Button variant="primary" onClick={() => setOut(true)}>
              {t('card_is_out')}
            </Button>
          )}
          {phase === 'pick' && (
            <>
              <Button onClick={() => setOut(false)}>{t('back')}</Button>
              <Button
                variant="primary"
                disabled={!card}
                busy={start.isPending}
                onClick={() => card && start.mutate(card.number)}
              >
                {t('card_copy_start')}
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
            <Button variant="primary" onClick={() => start.reset()}>
              {t('card_copy_again')}
            </Button>
          )}
        </>
      }
    >
      <Phase name={phase} title={title}>
        {phase === 'out' && (
          <>
            <p className="max-w-prose font-medium">{t('card_out_first')}</p>
            <TakeOut subject={subject} />
          </>
        )}
        {phase === 'pick' && (
          <>
            <p className="max-w-prose text-ink-2">{t('card_pick_p')}</p>
            <ChooseCard choice={choice}>
              <Button small onClick={onAdd}>
                {t('card_add')}
              </Button>
            </ChooseCard>
            {card && (
              <Field label={`${t('note')} (${t('optional')})`} hint={t('card_note_hint')}>
                <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
              </Field>
            )}
            <Problem error={start.error} />
          </>
        )}
        {phase === 'work' && job && <Working job={job} />}
        {phase === 'end' && job && <Copied job={job} subject={subject} />}
      </Phase>
    </Modal>
  )
}
