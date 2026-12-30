import { Check } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { ApiError } from '../../api/client'
import { tryTarget } from '../../api/copies'
import type { CopyTargetInput, CopyTrial } from '../../api/types'
import { useI18n } from '../../i18n'
import { cx, ErrorNote } from '../../ui/base'
import { Mark } from '../../ui/device'
import { fileSize } from '../device/history/words'
import { placeKey, settled, type TrialLine, trialLines } from './state'

/** Tries a place. What it found belongs to the folder and the account it was tried with. */
export function useTrial() {
  const [told, setTold] = useState<CopyTrial[]>([])
  const [tried, setTried] = useState<string>()
  const [running, setRunning] = useState(false)
  const [error, setError] = useState<unknown>()
  const open = useRef<AbortController>(undefined)
  useEffect(() => () => open.current?.abort(), [])
  const run = async (input: CopyTargetInput, more: { id?: string; storage?: string } = {}) => {
    open.current?.abort()
    const mine = new AbortController()
    open.current = mine
    const mineOnly = (act: () => void) => open.current === mine && !mine.signal.aborted && act()
    setTold([])
    setError(undefined)
    setTried(placeKey(input))
    setRunning(true)
    try {
      await tryTarget(
        { ...more, target: settled(input) },
        (line) => mineOnly(() => setTold((old) => [...old, line])),
        mine.signal,
      )
    } catch (e) {
      mineOnly(() => setError(e))
    }
    mineOnly(() => setRunning(false))
  }
  return {
    told,
    running,
    error,
    run,
    /** Whether something was found out about exactly this place. */
    isAbout: (input: CopyTargetInput) => tried === placeKey(input),
    isGood: (input: CopyTargetInput) => tried === placeKey(input) && told.some((x) => x.step === 'done'),
  }
}

export type Trial = ReturnType<typeof useTrial>

/** The results, one line for each question, as they come in. */
export function TrialLines({ trial, className }: { trial: Trial; className?: string }) {
  const { t, locale } = useI18n()
  const { told, running } = trial
  const failed = told.find((x) => x.step === 'failed')
  const done = told.find((x) => x.step === 'done')
  const speed = (n: number) => t('copy_speed', { size: fileSize(n, locale) })
  const saysOf = ({ step, is, told: x }: TrialLine) =>
    x?.step === 'apart'
      ? t(x.same_disk ? 'copy_same_h' : x.same_disk === null ? 'copy_t_apart_unknown' : 'copy_t_apart_ok')
      : x?.step === 'written'
        ? t('copy_t_written_ok', { speed: speed(x.speed) })
        : x?.step === 'read'
          ? t('copy_t_read_ok', { speed: speed(x.speed) })
          : t(is === 'done' ? 'copy_t_open_ok' : `copy_t_${step}`)
  if (trial.error) return <ErrorNote error={trial.error} />
  return (
    <div role="status" className={cx('flex flex-col gap-3', className)}>
      <ol className="flex flex-col gap-2">
        {trialLines(told, running).map((line) => {
          const same = line.told?.step === 'apart' && line.told.same_disk
          return (
            <li key={line.step} className={cx('flex gap-2.5', line.is === 'waits' && 'text-ink-3')}>
              <span className="grid h-5.5 w-4 shrink-0 place-items-center">
                {same ? (
                  <Mark c="warning" size={16} />
                ) : line.is === 'done' ? (
                  <Check size={16} strokeWidth={2.4} aria-hidden="true" />
                ) : line.is === 'failed' ? (
                  <Mark c="fault" size={15} />
                ) : (
                  <span
                    aria-hidden="true"
                    className={cx('rounded-full', line.is === 'runs' ? 'size-2.5 bg-ink' : 'size-1.5 bg-line-strong')}
                  />
                )}
              </span>
              <span className="min-w-0">
                <span className={cx(same && 'font-medium', line.is === 'runs' && 'font-medium')}>{saysOf(line)}</span>
                {same && <span className="block text-[13px] text-ink-2">{t('copy_same_p')}</span>}
              </span>
            </li>
          )
        })}
      </ol>
      {failed?.step === 'failed' && <ErrorNote error={new ApiError(409, failed.code, failed.detail)} />}
      {done?.step === 'done' && (
        <p className="border-t border-line pt-3 font-medium">
          {t('copy_t_fine')}
          {done.free !== null && ` ${t('copy_t_free', { size: fileSize(done.free, locale) })}`}
          {done.has_copy && <span className="block font-normal text-ink-2">{t('copy_t_has')}</span>}
        </p>
      )}
    </div>
  )
}
