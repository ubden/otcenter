import { FileUp, HardDriveDownload, MonitorDown } from 'lucide-react'
import { type ReactNode, useRef, useState } from 'react'
import { Link } from 'react-router'
import { useCardImages } from '../../../api/cards'
import { type Entry, useCan, useDevices, useJobs } from '../../../api/queries'
import type { CardImage, Device, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Heading, Loading } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { isFailsafe } from '../../library/facts'
import { fileSize } from '../history/words'
import { AddImage } from './AddImage'
import { CardArt } from './CardArt'
import { useCardWords } from './ChooseCard'
import { CopyCard } from './CopyCard'
import { Failed, useVerdict } from './Ended'
import { ImageList } from './ImageList'
import { MakeImage } from './MakeImage'
import { Bound, type Subject } from './Steps'
import { Working } from './Working'
import { WriteCard } from './WriteCard'
import { cardWork, factsOf, isComputer, isDelivery, slotOf, workOf } from './work'

/** Whether there is a card or a disk of this device to copy. */
export function useHasCards(device: Device | undefined, entry: Entry | undefined) {
  const has = !!slotOf(entry) || isComputer(entry)
  const images = useCardImages(device?.id ?? '', !!device && !has).data?.images.length
  return has || !!images
}

/** Images of the memory card or the disk of a device: what there is, what is being done, and how to do it. */
export function CardsTab({ device, entry }: { device: Device; entry: Entry | undefined }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const { data, error, refetch } = useCardImages(device.id)
  const { running, elsewhere, trouble } = cardWork(useJobs().data, device.id)
  const [open, setOpen] = useState<'copy' | 'add' | 'make' | CardImage>()
  const top = useRef<HTMLElement>(null)
  if (!data) return error ? <ErrorNote error={error} onRetry={() => refetch()} /> : <Loading className="px-0 sm:px-0" />

  const { images, usual } = data
  const computer = isComputer(entry)
  const kind = computer ? 'disk' : (slotOf(entry) ?? 'sd')
  const subject: Subject = { device, entry, kind, usual }
  const { last } = factsOf(images)
  // The reader of this computer works for one card at a time; files can be added meanwhile.
  const closed = !!entry && isFailsafe(entry)
  const free = !elsewhere && (!running || isDelivery(running))
  const close = () => {
    setOpen(undefined)
    // The button that opened the dialog may be gone or disabled by now.
    requestAnimationFrame(() => {
      if (document.activeElement === document.body) top.current?.focus()
    })
  }
  const again = trouble?.kind === 'card_write' ? images.find((i) => i.id === workOf(trouble).image) : undefined
  return (
    <div className="grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1fr)_20rem]">
      <div className="flex min-w-0 flex-col gap-12">
        <section
          ref={top}
          tabIndex={-1}
          aria-label={t('tab_cards')}
          className="flex flex-col gap-x-12 gap-y-7 outline-none sm:flex-row"
        >
          <CardArt
            kind={kind}
            absent={!running && !last}
            className={kind === 'sd' ? 'h-36 self-start sm:h-60' : 'h-28 self-start sm:h-48'}
            {...(running ? stepOf(running) : { size: last?.size, unreadable: last?.unreadable })}
          />
          <div className="flex min-w-0 max-w-3xl flex-1 flex-col gap-7">
            {running ? (
              <Working job={running} heading />
            ) : (
              trouble && (
                <Failed job={trouble}>
                  {engineer && free && again && !closed && (
                    <Button small onClick={() => setOpen(again)}>
                      {t('card_write_again')}
                    </Button>
                  )}
                  {engineer && free && trouble.kind === 'card_read' && (
                    <Button small onClick={() => setOpen('copy')}>
                      {t('card_copy_again')}
                    </Button>
                  )}
                  {engineer && trouble.kind === 'computer_image' && (
                    <Button small onClick={() => setOpen('make')}>
                      {t('image_make_again')}
                    </Button>
                  )}
                </Failed>
              )
            )}
            {images.length > 0 ? (
              <Facts images={images} />
            ) : (
              !running && (
                <div>
                  <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
                    {t(computer ? 'image_none' : 'card_none')}
                  </h2>
                  <p className="mt-1 max-w-prose text-ink-2">
                    {t(!engineer ? 'card_none_viewer_p' : computer ? 'image_none_p' : 'card_none_p')}
                  </p>
                </div>
              )
            )}
            {engineer ? (
              !running && (
                <div className="flex flex-wrap gap-2">
                  {computer && (
                    <Button variant="primary" onClick={() => setOpen('make')}>
                      <MonitorDown size={16} />
                      {t('image_make')}
                    </Button>
                  )}
                  <Button variant={computer ? undefined : 'primary'} disabled={!free} onClick={() => setOpen('copy')}>
                    <HardDriveDownload size={16} />
                    {t(computer ? 'image_copy_disk' : 'card_copy')}
                  </Button>
                  <Button onClick={() => setOpen('add')}>
                    <FileUp size={16} />
                    {t('card_add')}
                  </Button>
                </div>
              )
            ) : (
              <p className="text-[13px] text-ink-3">{t('card_role')}</p>
            )}
            {elsewhere && <Elsewhere job={elsewhere} />}
          </div>
        </section>
        {images.length > 0 && (
          <section>
            <Heading>{t('card_images')}</Heading>
            <ImageList images={images} onWrite={free && !closed ? setOpen : undefined} />
          </section>
        )}
      </div>
      <aside className="flex min-w-0 flex-col gap-10">
        {closed && (
          <Aside title={t('card_failsafe')}>
            <p className="max-w-prose text-[13px] text-ink-2">{t('card_failsafe_p')}</p>
          </Aside>
        )}
        {(usual === 'simatic' || images.some((i) => i.content === 'simatic')) && (
          <Aside title={t('card_simatic')}>
            <Bound />
          </Aside>
        )}
        <Aside title={t('card_where')}>
          <p className="max-w-prose text-[13px] text-ink-2">{t('card_where_p')}</p>
          <p className="mt-2 font-mono text-[13px] break-all text-ink-3">images/{device.id}</p>
        </Aside>
      </aside>
      {open === 'copy' && <CopyCard subject={subject} onClose={close} onAdd={() => setOpen('add')} />}
      {open === 'make' && <MakeImage device={device} onClose={close} />}
      {open === 'add' && <AddImage device={device} onClose={close} />}
      {typeof open === 'object' && <WriteCard subject={subject} image={open} onClose={close} />}
    </div>
  )
}

const stepOf = (job: Job) => ({
  step: job.step || 'check_image',
  share: job.total ? job.done / job.total : 0,
  size: job.total * 2 ** 20,
})

const Aside = ({ title, children }: { title: string; children: ReactNode }) => (
  <section>
    <Heading>{title}</Heading>
    {children}
  </section>
)

/** Two facts that must not be taken for each other: there is an image, and an image has come back. */
function Facts({ images }: { images: CardImage[] }) {
  const { t, ago, locale } = useI18n()
  const verdict = useVerdict()
  const words = useCardWords()
  const { last, proven } = factsOf(images)
  return (
    <dl className="grid gap-x-10 gap-y-6 sm:grid-cols-2">
      {last && (
        <Fact name={t('card_last')} value={ago(last.at)}>
          {last.unreadable.length > 0 && <Mark c="warning" className="mr-1.5 inline align-[-2px]" />}
          {[fileSize(last.size, locale), verdict(last)].join(' · ')}
        </Fact>
      )}
      <Fact name={t('card_proven')} value={proven?.proven_at ? ago(proven.proven_at) : t('card_proven_none')}>
        {proven
          ? t('card_proven_p', {
              who: proven.proven_by ?? '',
              t: words.at(proven.at),
            })
          : t('card_proven_none_p')}
      </Fact>
    </dl>
  )
}

const Fact = ({ name, value, children }: { name: string; value: string; children: ReactNode }) => (
  <div className="min-w-0 border-t border-line-strong pt-3">
    <dt className="text-[13px] text-ink-3">{name}</dt>
    <dd className="mt-1 text-2xl leading-tight font-semibold tracking-[-0.01em] tabular-nums [font-stretch:108%]">
      {value}
    </dd>
    <dd className="mt-1 max-w-prose text-[13px] text-ink-2">{children}</dd>
  </div>
)

/** Another card is in work, so nothing can be done here now. */
function Elsewhere({ job }: { job: Job }) {
  const { t } = useI18n()
  const name = useDevices().data?.find((d) => d.id === job.device_id)?.name ?? ''
  return (
    <p role="status" className="max-w-prose text-ink-2">
      {t(job.kind === 'card_write' ? 'card_busy_write' : 'card_busy_read', { name })}{' '}
      <Link to={`/cihaz/${job.device_id}?sekme=cards`} className="font-medium text-accent hover:underline">
        {t('card_busy_look')}
      </Link>
    </p>
  )
}
