import type { CopyTarget, CopyTargetInput, CopyTrial, CopyWork, Job } from '../../api/types'
import type { Place } from '../../drawings/places'
import type { Key } from '../../i18n'
import type { Shown } from '../../ui/device'

export type Kind = Exclude<Place, 'here'>
export const KINDS: Kind[] = ['nas', 'disk', 'computer']

export const isShare = (path: string) => path.trim().startsWith('\\\\')

/** What stands there. Nobody has said it for a target that was added by a command. */
export const kindOf = ({ kind, path }: Pick<CopyTarget, 'kind' | 'path'>): Kind =>
  kind === 'folder' ? (isShare(path) ? 'nas' : 'disk') : kind

/** A folder as it could look on the computer with the server. */
export const exampleOf = (kind: Kind, storage: string | null | undefined) =>
  storage?.startsWith('/')
    ? { nas: '/mnt/nas/yedek', disk: '/media/usb/yedek', computer: '/mnt/ofis-pc/yedek' }[kind]
    : { nas: '\\\\nas\\yedek\\otcenter', disk: 'E:\\OTCenter', computer: '\\\\ofis-pc\\yedek' }[kind]

export const workOf = (job: Job) => job.result as Partial<CopyWork> | null

/** The copy or the check that is going on for a target. */
export const jobOf = (jobs: Job[] | undefined, target: string) =>
  jobs?.find((j) => (j.kind === 'copy' || j.kind === 'copy_check') && !j.finished_at && workOf(j)?.target === target)

export const STEPS = ['connect', 'look', 'programs', 'history', 'database', 'images', 'screens', 'check'] as const
export const isStep = (s: string): s is (typeof STEPS)[number] => (STEPS as readonly string[]).includes(s)

/** A person has stopped it: nothing is wrong with the place. */
export const isStopped = (t: CopyTarget) => t.error_code === 'copy_stopped'

/** Copies are not made, and nobody has asked for that. */
export const isTroubled = (t: CopyTarget) => (t.state === 'failing' || t.state === 'late') && !isStopped(t)

/** Copies are made, but what lies there cannot be read again. One and the same trouble is told once. */
export const isUnchecked = (t: CopyTarget) =>
  t.state !== 'off' && !!t.check_error_code && !(isTroubled(t) && t.error_code === t.check_error_code)

/** The mark beside the name of a target. A copy that only waits for its turn is healthy. */
export function markOf(t: CopyTarget): Shown {
  if (t.lost) return 'fault'
  if (isTroubled(t) || isUnchecked(t)) return 'warning'
  if (t.state === 'failing' || t.state === 'off') return 'none'
  return t.state === 'new' ? 'unknown' : 'ok'
}

const HELP: Record<string, Key> = {
  copy_denied: 'copy_help_denied',
  copy_full: 'copy_help_full',
  copy_no_key: 'copy_help_key',
  copy_other_writer: 'copy_help_writer',
}

/** What helps against an error, where its own sentence does not say all of it. */
export const helpOf = (t: CopyTarget, code = t.error_code): Key | undefined => {
  // Linux and Mac mount every place themselves, and OTCenter runs with an account of its own.
  const unix = t.path.startsWith('/')
  if (code === 'copy_unreachable') return unix ? 'copy_help_mounted' : `copy_help_${kindOf(t)}`
  return code === 'copy_denied' && unix ? 'copy_help_denied_unix' : HELP[code ?? '']
}

/** Less than a tenth is free, or not even as much as the copy takes. */
export const isTight = ({ free, total, bytes }: CopyTarget) =>
  free !== null && !!total && (free < total / 20 || free < bytes / 10)

export interface Summary {
  mark: Shown
  key: Key
  values?: Record<string, string | number>
}

/** The state of all second copies in one line, the worst first. */
export function summaryOf(targets: CopyTarget[]): Summary {
  const lost = targets.reduce((sum, t) => sum + t.lost, 0)
  if (lost) return { mark: 'fault', key: 'copy_line_lost', values: { n: lost } }
  if (!targets.length) return { mark: 'none', key: 'copy_line_none' }
  const on = targets.filter((t) => t.enabled)
  if (!on.length) return { mark: 'none', key: 'copy_line_off' }
  // As long as one place holds everything, a plant is safe. Another one in trouble is told all the same.
  // A copy that dies together with the backups does not count next to one that does not.
  const apart = on.filter((t) => !t.same_disk)
  const best = (apart.length ? apart : on).reduce((a, b) => (b.versions_open < a.versions_open ? b : a))
  const bad = on.find(isTroubled)
  const n = best.versions_open
  if (bad)
    return n
      ? { mark: 'warning', key: 'copy_line_stuck', values: { n, way: bad.name } }
      : { mark: 'warning', key: 'copy_line_bad', values: { way: bad.name } }
  if (!apart.length) return { mark: 'warning', key: 'copy_line_same' }
  const unchecked = on.find(isUnchecked)
  if (unchecked) return { mark: 'warning', key: 'copy_line_check', values: { way: unchecked.name } }
  if (!best.done_at) return { mark: 'unknown', key: 'copy_line_new', values: { way: best.name } }
  return n ? { mark: 'unknown', key: 'copy_line_wait', values: { n } } : { mark: 'ok', key: 'copy_line_all' }
}

export const TRIAL = ['open', 'apart', 'written', 'read'] as const
export type TrialStep = (typeof TRIAL)[number]
export type TrialLine = { step: TrialStep; is: 'waits' | 'runs' | 'done' | 'failed'; told?: CopyTrial }

/** The lines of a trial, those that are still to come too. */
export function trialLines(told: CopyTrial[], running: boolean): TrialLine[] {
  const failed = told.some((t) => t.step === 'failed')
  return TRIAL.map((step, i) => {
    const mine = told.find((t) => t.step === step)
    if (mine) return { step, is: 'done', told: mine }
    const next = i === 0 || told.some((t) => t.step === TRIAL[i - 1])
    if (!next) return { step, is: 'waits' }
    return { step, is: failed ? 'failed' : running ? 'runs' : 'waits' }
  })
}

export const inputOf = (t: CopyTarget): CopyTargetInput => ({
  name: t.name,
  kind: t.kind,
  path: t.path,
  username: t.username,
  password: null,
  images: t.images,
  screens: t.screens,
  daily_at: t.daily_at,
  enabled: t.enabled,
})

/** 02:30 is after the daily backup of a plant that kept the suggested times. */
export const freshInput = (): CopyTargetInput => ({
  name: '',
  kind: 'nas',
  path: '',
  username: '',
  password: null,
  images: false,
  screens: false,
  daily_at: 150,
  enabled: true,
})

/** A disk of this computer has no account, also when one was typed before. */
export const settled = (i: CopyTargetInput): CopyTargetInput =>
  isShare(i.path) ? { ...i, path: i.path.trim() } : { ...i, path: i.path.trim(), username: '', password: '' }

/** What a trial depends on. Another name or time does not need a new one. */
export const placeKey = (i: CopyTargetInput) => {
  const { path, username, password } = settled(i)
  return JSON.stringify([path, username, password])
}
