import { type ReactNode, useEffect, useRef } from 'react'
import type { Entry } from '../../../api/queries'
import type { CardContent, Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, ErrorNote } from '../../../ui/base'
import { DeviceArt } from '../../../ui/device'
import { CardArt } from './CardArt'
import { type CellInput, isComputer, type Kind } from './work'

/** The device and the kind of its card, which every step has to know. */
export interface Subject {
  device: Device
  entry: Entry | undefined
  kind: Kind
  /** What a card of this device usually contains. */
  usual: CardContent | null
}

/** The part of a dialog that changes with each step. The focus goes along into a new one. */
export function Phase({ name, title, children }: { name: string; title: string; children: ReactNode }) {
  const ref = useRef<HTMLElement>(null)
  const before = useRef(name)
  useEffect(() => {
    if (before.current === name) return
    before.current = name
    ref.current?.focus()
  }, [name])
  return (
    <section ref={ref} data-first tabIndex={-1} aria-label={title} className="flex flex-col gap-5 outline-none">
      {children}
    </section>
  )
}

/** An answer of the server at the end of a long dialog, where nobody would see it. */
export function Problem({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (error) ref.current?.scrollIntoView({ block: 'nearest' })
  }, [error])
  return (
    <div ref={ref} className={error ? undefined : 'hidden'}>
      <ErrorNote error={error} onRetry={onRetry} />
    </div>
  )
}

/** Where the person is, at the left of the buttons of a dialog. */
export function StepOf({ n, all }: { n: number; all: number }) {
  const { t } = useI18n()
  return <span className="mr-auto text-[13px] text-ink-3 tabular-nums">{t('card_step_of', { n, all })}</span>
}

const HEIGHT: Record<Kind, string> = {
  sd: 'h-20 md:h-68',
  micro_sd: 'h-18 md:h-54',
  cf: 'h-16 md:h-52',
  disk: 'h-20 md:h-60',
}

/** The stage beside a dialog: the card in question, and at first the device it is in. */
export function CardStage({
  subject,
  art,
  device,
  children,
}: {
  subject: Subject
  art: CellInput & { absent?: boolean }
  /** Shows the device above its card. */
  device?: boolean
  children?: ReactNode
}) {
  const { kind, entry } = subject
  return (
    <div className="grid flex-1 place-items-center px-6 py-6 max-md:py-4">
      <div className="flex w-full items-center gap-5 md:flex-col md:gap-7">
        {device && (
          <span className="look-device max-md:hidden">
            <DeviceArt model={entry?.model} fit={{ w: 290, h: 180 }} />
          </span>
        )}
        <CardArt kind={kind} {...art} className={device ? 'h-18 md:h-34' : HEIGHT[kind]} />
        <div className="min-w-0 md:text-center">{children}</div>
      </div>
    </div>
  )
}

/** Things to do in order, away from the screen. */
export function Todo({ steps }: { steps: string[] }) {
  return (
    <ol className="steps">
      {steps.map((step, n) => (
        <li key={step} className="flex gap-4 pb-5 last:pb-0">
          <span className="steps-node text-[13px] font-semibold text-ink-2 tabular-nums ring-1 ring-line-strong ring-inset">
            {n + 1}
          </span>
          <span className="max-w-prose pt-[3px]">{step}</span>
        </li>
      ))}
    </ol>
  )
}

/** Section 16 of docs/arastirma/imaging-storage.md. */
const SIMATIC_SOURCE =
  'https://support.industry.siemens.com/cs/attachments/59193101/s71500_structure_and_use_of_the_PLC_memory_function_manual_en-US_en-US.pdf'

/** How to get the card out of this kind of device without harm to it. */
export function TakeOut({ subject }: { subject: Subject }) {
  const { t } = useI18n()
  const { usual, entry } = subject
  const way =
    usual === 'simatic'
      ? 'simatic'
      : usual === 'raspberry' || entry?.family.class === 'single_board'
        ? 'raspberry'
        : isComputer(entry)
          ? 'computer'
          : 'general'
  return (
    <>
      <Todo steps={[t(`card_out_${way}_1`), t(`card_out_${way}_2`), t(`card_out_${way}_3`)]} />
      <p className="max-w-prose text-[13px] text-ink-3">
        {t(`card_out_${way}_note`)}{' '}
        {way === 'simatic' && (
          <a href={SIMATIC_SOURCE} target="_blank" rel="noreferrer" className="text-accent hover:underline">
            {t('source')}
          </a>
        )}
      </p>
    </>
  )
}

/** The way back into the device, after a copy as well as after writing. */
export function PutBack({ written, bound }: { written?: boolean; bound?: boolean }) {
  const { t } = useI18n()
  return (
    <div>
      <h3 className="mb-4 font-semibold">{t(written ? 'card_back_written' : 'card_back')}</h3>
      <Todo steps={[t('card_back_1'), t('card_back_2'), t(written ? 'card_back_3_written' : 'card_back_3')]} />
      {bound && <Bound className="mt-4" />}
    </div>
  )
}

/** What OTCenter does not do with the cards of SIMATIC controllers. */
export function Bound({ className }: { className?: string }) {
  const { t } = useI18n()
  return <p className={cx('max-w-prose text-[13px] text-ink-2', className)}>{t('card_simatic_p')}</p>
}
