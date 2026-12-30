import type { Job, LoadLook, LoadProgram, LoadWork, RunningProgram } from '../../../api/types'

const NOTHING: LoadWork = {
  version: '',
  number: 0,
  program: '',
  before: null,
  can_return: true,
  until: 0,
  restarted: false,
  end: null,
  code: null,
  text: null,
}

export const workOf = (job: Job): LoadWork => ({ ...NOTHING, ...(job.result as Partial<LoadWork>) })

/** The steps of chapter 3 of docs/protokol/otc-dugumu.md. */
const STEPS = ['offered', 'fetching', 'ready', 'restarting', 'confirming'] as const
export type Step = (typeof STEPS)[number]

/** A board that keeps no old program has nothing to confirm. */
export const stepsOf = (work: LoadWork): readonly Step[] => (work.can_return ? STEPS : STEPS.slice(0, -1))

/** Until the first byte is on its way the board has not said that it accepts the job. */
export function stepOf(job: Job): Step {
  if (job.step === 'fetching' && !job.done) return 'offered'
  return STEPS.find((s) => s === job.step) ?? 'offered'
}

/** What a half of the memory of the board holds, or what became of it. */
export type Half =
  | 'runs'
  | 'free'
  | 'fetching'
  | 'ready'
  | 'kept'
  | 'gone'
  | 'starting'
  | 'trial'
  | 'history'
  | 'dropped'
  | 'unused'
  | 'unknown'

/** The half with the old program and the one with the new. Without a job nothing was sent yet and `look` says what could be. */
export function halvesOf(job: Job | undefined, look?: LoadLook): [old: Half, next: Half] {
  if (!job) return [look?.board ? 'runs' : 'unknown', look && !look.doubts.length ? 'free' : 'history']
  const { end, can_return } = workOf(job)
  if (job.finished_at)
    switch (end) {
      case 'done':
        return [can_return ? 'history' : 'gone', 'runs']
      case 'unchanged':
        return ['runs', 'unused']
      case 'returned':
        return ['runs', 'dropped']
      default:
        return ['unknown', 'unknown']
    }
  const kept = can_return ? 'kept' : 'gone'
  switch (stepOf(job)) {
    case 'offered':
      return ['runs', 'free']
    case 'fetching':
      return ['runs', 'fetching']
    case 'ready':
      return ['runs', 'ready']
    case 'restarting':
      return [kept, 'starting']
    case 'confirming':
      return [kept, 'trial']
  }
}

const DAY = 86_400_000

/** The last load of a device, if it went wrong and that still matters. `jobs` are only its loads. */
export function troubleOf(jobs: Job[], running: RunningProgram | null | undefined, now: number): Job | undefined {
  const last = jobs
    .filter((j) => j.finished_at)
    .reduce<Job | undefined>((a, b) => (a && a.finished_at! >= b.finished_at! ? a : b), undefined)
  if (last?.state !== 'failed') return undefined
  const { end, code, until } = workOf(last)
  if (code === 'load_stopped') return undefined
  // The board runs what it ran before; that is no news forever.
  if (end === 'unchanged' && now - last.finished_at! > DAY) return undefined
  // The new program still lies ready in the board, whatever it runs now.
  if (code === 'load_not_taken' && now < until) return last
  // The board has said since then what it runs.
  if (end === 'unknown' && running?.elf) return undefined
  return last
}

/** `esp32s3` as it is printed on the chip. */
export const chipName = (chip: string) =>
  chip.startsWith('esp') ? chip.toUpperCase().replace(/^(ESP32)(.+)$/, '$1-$2') : chip

/** Chips carry their revision as major * 100 + minor. */
export const revisionName = (n: number) => `v${Math.floor(n / 100)}.${n % 100}`

/** The chip revisions that a program was built for; nothing when it takes them all. */
export function revisionsOf({ lowest, highest }: LoadProgram) {
  if (highest !== null) return `${revisionName(lowest)}–${revisionName(highest)}`
  return lowest ? `≥ ${revisionName(lowest)}` : ''
}
