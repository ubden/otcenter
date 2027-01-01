import type { Job, WriteBackPhase, WriteBackWork } from '../../../api/types'
import type { Key } from '../../../i18n'
import type { Shown } from '../../../ui/attention'

const NOTHING: WriteBackWork = {
  version: '',
  number: 0,
  way: null,
  before: null,
  phase: 'saving',
  writing: false,
  end: null,
  check: null,
  after: null,
  said: '',
}

export const workOf = (job: Job): WriteBackWork => ({ ...NOTHING, ...(job.result as Partial<WriteBackWork>) })

export const PHASES: readonly WriteBackPhase[] = ['saving', 'writing', 'checking']

/** How a restore ended, and how bad that is. Only an equal program counts as done without a word of care. */
export function endOf(job: Job): { title: Key; text: Key; mark: Shown } {
  const { end, check } = workOf(job)
  if (end === 'unchanged') return { title: 'wb_unchanged', text: 'wb_unchanged_p', mark: 'warning' }
  if (end !== 'done') return { title: 'wb_unknown', text: 'wb_unknown_p', mark: 'fault' }
  switch (check) {
    case 'same':
      return { title: 'wb_same', text: 'wb_same_p', mark: 'ok' }
    case 'different':
      return { title: 'wb_different', text: 'wb_different_p', mark: 'warning' }
    case 'unclear':
      return { title: 'wb_unclear', text: 'wb_unclear_p', mark: 'unknown' }
    default:
      return { title: 'wb_unread', text: 'wb_unread_p', mark: 'warning' }
  }
}

const DAY = 86_400_000

/** The last restore of a device, while it needs a person. `jobs` are only its restores. */
export function troubleOf(jobs: Job[], now: number): Job | undefined {
  const last = jobs
    .filter((j) => j.finished_at)
    .reduce<Job | undefined>((a, b) => (a && a.finished_at! >= b.finished_at! ? a : b), undefined)
  if (!last || endOf(last).mark === 'ok' || endOf(last).mark === 'unknown') return undefined
  // The device holds what it held before; that is no news forever.
  return workOf(last).end === 'unchanged' && now - last.finished_at! > DAY ? undefined : last
}
