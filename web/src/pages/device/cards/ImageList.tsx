import { BadgeCheck, Download, MessageSquareText, SquarePen } from 'lucide-react'
import { useState } from 'react'
import { api } from '../../../api/client'
import type { Second } from '../../../api/copied'
import { useCopied } from '../../../api/copies'
import { useCan, useChange } from '../../../api/queries'
import type { CardImage, CardImageInput } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Field, IconButton, Input, Modal } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { SecondSign } from '../../copies/SecondSign'
import { fileSize } from '../history/words'
import { useCardWords } from './ChooseCard'
import { useVerdict } from './Ended'

/** The images of the cards of a device, newest first. */
export function ImageList({ images, onWrite }: { images: CardImage[]; onWrite: ((i: CardImage) => void) | undefined }) {
  const [noting, setNoting] = useState<CardImage>()
  const [asking, setAsking] = useState<CardImage>()
  const copied = useCopied(images[0]?.device_id ?? '')
  return (
    <>
      <ul className="divide-y divide-line border-y border-line">
        {images.map((i) => (
          <Row
            key={i.id}
            image={i}
            second={copied?.(i.id, true)}
            onWrite={onWrite}
            onNote={() => setNoting(i)}
            onAsk={() => setAsking(i)}
          />
        ))}
      </ul>
      {noting && <NoteForm image={noting} onClose={() => setNoting(undefined)} />}
      {asking && <HowBack image={asking} onClose={() => setAsking(undefined)} />}
    </>
  )
}

function Row({
  image: i,
  second,
  onWrite,
  onNote,
  onAsk,
}: {
  image: CardImage
  second: Second | null | undefined
  onWrite: ((i: CardImage) => void) | undefined
  onNote: () => void
  onAsk: () => void
}) {
  const { t, ago, locale } = useI18n()
  const engineer = useCan('engineer')
  const verdict = useVerdict()
  const words = useCardWords()
  const partial = i.unreadable.length > 0
  return (
    <li className="grid gap-x-8 gap-y-2.5 py-4 md:grid-cols-[13rem_minmax(0,1fr)_auto]">
      <div>
        <p className="font-semibold tabular-nums">{words.at(i.at)}</p>
        <p className="text-[13px] text-ink-3">
          {ago(i.at)}, {i.actor}
        </p>
      </div>
      <div className="min-w-0">
        <p className="flex items-start gap-2 font-medium">
          {partial ? (
            <Mark c="warning" size={16} className="mt-0.5" />
          ) : (
            i.proven_at && <BadgeCheck size={17} className="mt-px shrink-0 text-ok" />
          )}
          {verdict(i)}
        </p>
        <p className="mt-0.5 text-[13px] break-words text-ink-2">
          {[
            fileSize(i.size, locale),
            i.program ? t('image_by', { program: i.program }) : t(`card_origin_${i.origin}`),
            i.card,
            i.kind === 'raw' ? words.content(i.content) : t(`image_kind_${i.kind}`),
          ]
            .filter(Boolean)
            .join(' · ')}
        </p>
        <SecondSign at={second} className="mt-0.5 text-[13px] text-ink-2" />
        {i.note && (
          <p className="mt-2 flex max-w-prose items-start gap-2 break-words">
            <MessageSquareText size={15} className="mt-[3px] shrink-0 text-ink-3" aria-hidden="true" />
            {i.note}
          </p>
        )}
      </div>
      {engineer && (
        <div className="flex items-start gap-1">
          {i.kind === 'raw' ? (
            <Button small disabled={!onWrite || partial} onClick={() => onWrite?.(i)}>
              {t('card_write')}
            </Button>
          ) : (
            <Button small onClick={onAsk}>
              {t('image_how')}
            </Button>
          )}
          <IconButton label={t(i.note ? 'card_note_edit' : 'add_note')} onClick={onNote}>
            <SquarePen size={16} />
          </IconButton>
          <a
            href={`/api/v1/card-images/${i.id}/file`}
            download
            title={t('card_download')}
            aria-label={`${t('card_download')}, ${words.at(i.at)}`}
            className="inline-grid size-8 shrink-0 place-items-center rounded-[9px] text-ink-2 transition-colors hover:bg-raised hover:text-ink"
          >
            <Download size={16} />
          </a>
        </div>
      )}
    </li>
  )
}

/** An image that only its own program can bring back. */
function HowBack({ image: { kind, card }, onClose }: { image: CardImage; onClose: () => void }) {
  const { t } = useI18n()
  return (
    <Modal title={t('image_how')} onClose={onClose} footer={<Button onClick={onClose}>{t('close')}</Button>}>
      <div className="flex flex-col gap-4">
        <p className="font-medium break-words">{card}</p>
        <p className="max-w-prose">{t(`image_how_${kind as 'wim'}`)}</p>
        <p className="max-w-prose text-ink-2">{t('image_how_trial')}</p>
      </div>
    </Modal>
  )
}

function NoteForm({ image, onClose }: { image: CardImage; onClose: () => void }) {
  const { t } = useI18n()
  const words = useCardWords()
  const [note, setNote] = useState(image.note)
  const save = useChange(
    () => api('PATCH', `/card-images/${image.id}`, { note } satisfies CardImageInput),
    'card-images',
  )
  return (
    <Modal
      title={t('card_image_at', { t: words.at(image.at) })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="card-note" variant="primary" busy={save.isPending}>
            {t('save')}
          </Button>
        </>
      }
    >
      <form
        id="card-note"
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('note')} hint={t('card_note_hint')}>
          <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
        </Field>
        <ErrorNote error={save.error} />
      </form>
    </Modal>
  )
}
