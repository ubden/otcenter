import { Check } from 'lucide-react'
import { type MouseEvent, useState } from 'react'
import { api } from '../../../api/client'
import { useIsMine } from '../../../api/load'
import { useCan, useChange } from '../../../api/queries'
import type { Job, LoadWord } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote } from '../../../ui/base'
import { clock, useSeconds } from '../../../ui/clock'
import { fileSize } from '../history/words'
import { stepOf, stepsOf, workOf } from './state'

/** What is over is told as over. */
const PAST = { fetching: 'load_step_fetched', restarting: 'load_step_restarted' } as const

/** The way of a program into the board. Only the step that goes on now is explained. */
export function Underway({ job }: { job: Job }) {
  const { t } = useI18n()
  const steps = stepsOf(workOf(job))
  const now = stepOf(job)
  const at = steps.indexOf(now)
  return (
    <>
      <p className="sr-only" role="status">
        {t(`load_step_${now}`)}
      </p>
      <ol className="steps">
        {steps.map((step, i) => (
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
                {t(i < at && step in PAST ? PAST[step as keyof typeof PAST] : `load_step_${step}`)}
              </p>
              {i === at && (
                <div className="mt-1 flex flex-col gap-4">
                  <p className="max-w-prose text-ink-2">{t(`load_step_${step}_p`)}</p>
                  {step === 'fetching' && <Fetched job={job} />}
                  {step === 'ready' ? <Decide job={job} /> : i < steps.indexOf('ready') && <Stop job={job} />}
                </div>
              )}
            </div>
          </li>
        ))}
      </ol>
    </>
  )
}

export function Fetched({ job }: { job: Job }) {
  const { t, locale } = useI18n()
  const share = job.total ? job.done / job.total : 0
  return (
    <div className="max-w-md">
      <div
        role="progressbar"
        aria-label={t('load_step_fetching')}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(share * 100)}
        className="h-2 overflow-hidden rounded-[3px] bg-line"
      >
        <span
          className="block h-full origin-left bg-ink transition-transform duration-700"
          style={{ transform: `scaleX(${share})` }}
        />
      </div>
      <p className="mt-1.5 text-[13px] text-ink-2 tabular-nums">
        {fileSize(job.done, locale)} / {fileSize(job.total, locale)}
      </p>
    </div>
  )
}

/** Time until the server gives up a load that nobody decides about. */
export function Left({ job }: { job: Job }) {
  const { t } = useI18n()
  const [, tick] = useState(0)
  useSeconds(() => tick((n) => n + 1))
  return (
    <p className="text-[13px] text-ink-2 tabular-nums">
      {t('load_left', { t: clock(workOf(job).until - Date.now()) })}
    </p>
  )
}

const useWord = (job: Job, word: 'restart' | 'stop') =>
  useChange(() => api('POST', `/devices/${job.device_id}/load/${word}`, { job: job.id } satisfies LoadWord), 'jobs')

/** The button goes away with its step; the keyboard stays in the dialog. */
const keepFocus = (e: MouseEvent) => e.currentTarget.closest<HTMLElement>('section[tabindex]')?.focus()

/** The one click that puts the new program to work. */
function Decide({ job }: { job: Job }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const mine = useIsMine(job)
  const restart = useWord(job, 'restart')
  return (
    <>
      <p className="max-w-prose font-medium">
        {mine ? t('load_only_safe') : t('load_not_you', { who: job.actor })}
        {mine && !workOf(job).can_return && ` ${t('load_only_final')}`}
      </p>
      <div className="flex flex-wrap gap-2">
        {mine && engineer && (
          <Button
            variant="danger"
            busy={restart.isPending || restart.isSuccess}
            onClick={(e) => {
              keepFocus(e)
              restart.mutate()
            }}
          >
            {t('load_restart')}
          </Button>
        )}
        <Stop job={job} busy={restart.isPending || restart.isSuccess} />
      </div>
      <Left job={job} />
      <ErrorNote error={restart.error} />
    </>
  )
}

function Stop({ job, busy }: { job: Job; busy?: boolean }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const stop = useWord(job, 'stop')
  const stopping = stop.isPending || stop.isSuccess
  if (!engineer) return null
  return (
    <>
      <Button
        className="self-start"
        busy={busy || stopping}
        onClick={(e) => {
          keepFocus(e)
          stop.mutate()
        }}
      >
        {t(stopping ? 'card_stopping' : 'card_stop')}
      </Button>
      <ErrorNote error={stop.error} />
    </>
  )
}
