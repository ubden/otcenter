import { BadgeCheck } from 'lucide-react'
import { Children, type ReactNode } from 'react'
import { useCardImages } from '../../../api/cards'
import type { CardImage, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Facts, Loading } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { fileSize } from '../history/words'
import { useCardWords } from './ChooseCard'
import { PutBack, type Subject } from './Steps'
import { useSpan } from './Working'
import { type Failure, failureOf, unreadBytes, workOf } from './work'

/** What went wrong and in what state the card is now. A dialog has the first line as its title. */
export function Failed({ job, untitled, children }: { job: Job; untitled?: boolean; children?: ReactNode }) {
  const { t, has } = useI18n()
  const { title, why, text } = failureOf(job)
  return (
    <div role="alert" className="flex items-start gap-3 rounded-xl bg-warn-soft px-4 py-3.5">
      <Mark c="warning" size={18} className="mt-0.5" />
      <div className="min-w-0 flex-1">
        {!untitled && <p className="mb-1 font-semibold">{t(title)}</p>}
        <p className="max-w-prose" title={job.error_text ?? undefined}>
          {why && has(why) && `${t(why)} `}
          {t(text)}
        </p>
        {workOf(job).code === 'image_program_failed' && job.error_text && (
          <p className="mt-2 max-w-prose font-mono text-[13px] break-words">{job.error_text}</p>
        )}
        {Children.toArray(children).length > 0 && <div className="mt-3 flex flex-wrap gap-2">{children}</div>}
      </div>
    </div>
  )
}

/** Whether the image is of use, in one line. */
export function useVerdict() {
  const { t, locale } = useI18n()
  return (i: CardImage) => {
    if (i.unreadable.length)
      return t('card_image_partial', { n: i.unreadable.length, size: fileSize(unreadBytes(i), locale) })
    if (i.proven_at)
      return t('card_image_proven', {
        t: new Date(i.proven_at).toLocaleDateString(locale, { day: 'numeric', month: 'long', year: 'numeric' }),
      })
    if (i.program) return t('image_checked')
    return t(i.origin === 'upload' ? 'card_image_as_sent' : 'card_image_whole')
  }
}

function Took({ job }: { job: Job }) {
  const span = useSpan()
  return span(((job.finished_at ?? 0) - job.created_at) / 1000)
}

/** After a copy: what was read, and what to do with the card in the reader. */
export function Copied({ job, subject }: { job: Job; subject: Subject }) {
  const { t, locale } = useI18n()
  const words = useCardWords()
  const { data } = useCardImages(subject.device.id)
  if (job.state === 'failed') return <Failed job={job} untitled />
  const image = data?.images.find((i) => i.id === workOf(job).image)
  if (!image) return <Loading className="px-0 py-2 sm:px-0" />
  return (
    <>
      {image.unreadable.length > 0 && (
        <div className="flex items-start gap-3 rounded-xl bg-warn-soft px-4 py-3.5">
          <Mark c="warning" size={18} className="mt-0.5" />
          <p className="max-w-prose">
            {t('card_partial_p', { n: image.unreadable.length, size: fileSize(unreadBytes(image), locale) })}
          </p>
        </div>
      )}
      <Facts
        rows={[
          [t('card_card'), image.card],
          [t('card_content'), words.contentOnly(image.content)],
          [t('card_size'), fileSize(image.size, locale)],
          [t('card_took'), <Took key="took" job={job} />],
          [
            'SHA-256',
            <code key="sum" className="font-mono text-[13px] break-all">
              {image.sha256}
            </code>,
          ],
        ]}
      />
      <PutBack />
    </>
  )
}

/** After writing: an honest word about the card, and the way back into the device. */
export function Written({ job, bound }: { job: Job; bound: boolean }) {
  const { t } = useI18n()
  if (job.state === 'failed')
    return (
      <Failed job={job} untitled>
        {workOf(job).before && t('card_before_kept')}
      </Failed>
    )
  return (
    <>
      <div className="flex items-start gap-3">
        <BadgeCheck size={20} className="mt-px shrink-0 text-ok" />
        <p className="max-w-prose">
          {t('card_written_p')} {t(workOf(job).before ? 'card_before_kept' : 'card_before_lost')}
        </p>
      </div>
      <PutBack written bound={bound} />
    </>
  )
}

export const endedTitle = (job: Job, good: Failure['title']) => (job.state === 'failed' ? failureOf(job).title : good)
