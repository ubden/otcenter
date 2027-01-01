import { useEffect, useState } from 'react'
import { api } from '../../../api/client'
import { useCan, useChange } from '../../../api/queries'
import type { Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, focusPage } from '../../../ui/base'
import { useSeconds } from '../../../ui/clock'
import { fileSize } from '../history/words'
import { follow, paceOf, type Sample, workOf } from './work'

const MB = 1 << 20
const HEADS = {
  card_read: 'card_reading',
  card_write: 'card_writing',
  card_upload: 'card_uploading',
  computer_image: 'image_making',
} as const
const STAGES = ['check_image', 'save_current', 'write', 'verify'] as const

/**
 * What was seen of each step, kept outside of the page: the numbers stay when the dialog is
 * closed and the same work goes on in the tab.
 */
const seen = new Map<string, Sample[]>()
const keyOf = (job: Job) => `${job.id} ${job.step}`

/** Minutes and hours, as exact as an estimate can be. */
export function useSpan() {
  const { t } = useI18n()
  return (seconds: number) => {
    const minutes = Math.round(seconds / 60)
    return seconds < 60
      ? t('card_seconds', { n: Math.max(1, Math.round(seconds)) })
      : minutes < 60
        ? t('card_minutes', { n: minutes })
        : t('card_hours', { h: Math.floor(minutes / 60), n: minutes % 60 })
  }
}

/** Work with a card while it goes on: how far, how fast, how long, and the way to stop it. */
export function Working({ job, heading }: { job: Job; heading?: boolean }) {
  const { t, locale } = useI18n()
  const engineer = useCan('engineer')
  const span = useSpan()
  const [, tick] = useState(0)
  useSeconds(() => tick((n) => n + 1))
  const key = keyOf(job)
  useEffect(() => {
    const path = seen.get(key) ?? []
    if (path.at(-1)?.done !== job.done) seen.set(key, follow(path, { at: Date.now(), done: job.done }))
  }, [key, job.done])

  const work = workOf(job)
  const share = job.total ? job.done / job.total : 0
  const begun = job.state !== 'queued'
  const pace = begun ? paceOf(seen.get(key) ?? [], job.total, Date.now()) : undefined
  const writes = job.kind === 'card_write'
  const elsewhere = job.kind === 'computer_image'
  const leave = elsewhere
    ? 'image_leave'
    : !writes
      ? 'card_leave_read'
      : !work.touched
        ? 'card_leave_unwritten'
        : job.step === 'verify'
          ? 'card_leave_verify'
          : 'card_leave_written'
  const name = t(writes && job.step ? `card_step_${job.step as 'write'}` : HEADS[job.kind as 'card_read'])
  // A program on another computer says how far it is in its own words. The file comes afterwards.
  if (elsewhere && !job.total)
    return (
      <div className="flex min-w-0 flex-col gap-4">
        {heading && (
          <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
            {t('image_making')}
          </h2>
        )}
        <div role="status">
          <p className="font-medium">{work.program}</p>
          <p className={cx('mt-1 min-h-6 break-words text-ink-2', job.step && 'font-mono text-[13px]')}>
            {job.step || t(begun ? 'image_preparing' : 'image_waiting')}
          </p>
        </div>
        <p className="max-w-prose text-ink-2">{t(leave)}</p>
        {engineer && <Stop job={job} />}
      </div>
    )
  return (
    <div className="flex min-w-0 flex-col gap-4">
      {heading && (
        <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
          {t(HEADS[job.kind as 'card_read'])}
        </h2>
      )}
      {writes ? <Stages job={job} share={share} /> : <Bar share={share} />}
      <div>
        <p className="text-2xl leading-tight font-semibold tracking-[-0.01em] tabular-nums [font-stretch:108%]">
          {begun ? fileSize(job.done * MB, locale) : t(writes ? 'card_looking' : 'card_starting')}
          {begun && (
            <span className="ml-1.5 text-base font-normal tracking-normal text-ink-3 [font-stretch:100%]">
              / {fileSize(job.total * MB, locale)}
            </span>
          )}
        </p>
        <p className="mt-1 text-ink-2 tabular-nums">
          {pace
            ? `${t('card_speed', { n: pace.speed.toLocaleString(locale, { maximumFractionDigits: pace.speed < 10 ? 1 : 0 }) })} · ${t(writes ? 'card_left_step' : 'card_left', { t: span(pace.left) })}`
            : (begun || !writes) && t('card_measuring')}
        </p>
      </div>
      <p className="sr-only" role="status">
        {name}
      </p>
      <span
        className="sr-only"
        role="progressbar"
        aria-label={name}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(share * 100)}
      />
      {job.kind !== 'card_upload' && (
        <p className={cx('max-w-prose', work.touched ? 'font-medium' : 'text-ink-2')}>{t(leave)}</p>
      )}
      {engineer && !work.touched && job.kind !== 'card_upload' && <Stop job={job} />}
    </div>
  )
}

/** Asks once more, because hours of copying may be behind it. */
function Stop({ job }: { job: Job }) {
  const { t } = useI18n()
  const [asking, setAsking] = useState(false)
  const stop = useChange(() => api('POST', `/jobs/${job.id}/stop`), 'jobs')
  return (
    <div className="flex min-h-9 flex-wrap items-center gap-2">
      {!asking ? (
        <Button onClick={() => setAsking(true)}>{t('card_stop')}</Button>
      ) : (
        <>
          <p className="mr-2" role="alert">
            {t(
              job.kind === 'card_write'
                ? 'card_stop_write_q'
                : job.kind === 'computer_image'
                  ? 'image_stop_q'
                  : 'card_stop_copy_q',
            )}
          </p>
          <Button autoFocus onClick={() => setAsking(false)}>
            {t('card_go_on')}
          </Button>
          <Button
            variant="danger"
            busy={stop.isPending || stop.isSuccess}
            onClick={(e) => {
              focusPage(e.currentTarget)
              stop.mutate()
            }}
          >
            {t(stop.isPending || stop.isSuccess ? 'card_stopping' : 'card_stop')}
          </Button>
        </>
      )}
      <ErrorNote error={stop.error} />
    </div>
  )
}

const Bar = ({ share }: { share: number }) => (
  <span aria-hidden="true" className="block h-2 overflow-hidden rounded-[3px] bg-line">
    <span
      className="block h-full origin-left bg-ink transition-transform duration-700"
      style={{ transform: `scaleX(${share})` }}
    />
  </span>
)

/** The four things that happen when a card is written. */
function Stages({ job, share }: { job: Job; share: number }) {
  const { t } = useI18n()
  const at = (STAGES as readonly string[]).indexOf(job.step)
  const work = workOf(job)
  // The image of the old content is known as soon as writing has begun.
  const skipped = !work.before && (at > 2 || (at === 2 && job.done > 0))
  return (
    <ol className="grid grid-cols-4 gap-1.5">
      {STAGES.map((stage, i) => (
        <li key={stage} aria-current={i === at ? 'step' : undefined} className="min-w-0">
          {stage === 'save_current' && skipped ? (
            <span aria-hidden="true" className="hatched block h-2 rounded-[3px]" />
          ) : (
            <Bar share={i < at ? 1 : i === at ? share : 0} />
          )}
          <span
            className={cx('mt-1.5 block truncate text-[13px]', i === at ? 'font-semibold' : i < at ? '' : 'text-ink-3')}
          >
            {t(`card_stage_${stage}`)}
          </span>
        </li>
      ))}
    </ol>
  )
}
