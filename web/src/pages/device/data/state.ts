import type { DataGap, DataTrial, DataWay, DataWayInput, Family, Job, Model } from '../../../api/types'

/**
 * `waits`: switched on, nothing has come yet. `person`: nothing happens before somebody does
 * something. `again`: failed, and tried again by itself. `partly`: some files stayed out.
 */
export type State = 'off' | 'queued' | 'running' | 'waits' | 'person' | 'again' | 'partly' | 'fine'

export function stateOf(way: DataWay, job: Pick<Job, 'state'> | undefined): State {
  if (job) return job.state === 'queued' ? 'queued' : 'running'
  if (!way.enabled) return 'off'
  if (way.error_code) return way.due_at === null ? 'person' : 'again'
  // After another connection was entered, what came before says nothing about it.
  if (way.done_at === null || (way.tried_at ?? 0) > way.done_at) return 'waits'
  // A file of another kind is not missed.
  return way.gaps.some((g) => g.reason !== 'unknown') ? 'partly' : 'fine'
}

/** Codes for which there is more to say than what went wrong. */
const HELP = {
  device_auth: 'auth',
  device_protected: 'auth',
  device_timeout: 'reach',
  device_unreachable: 'reach',
  device_io: 'transfer',
  data_settings: 'settings',
} as const
export const helpOf = (code: string | null) =>
  HELP[code as keyof typeof HELP] as (typeof HELP)[keyof typeof HELP] | undefined

/** What needs a person comes first, what the next round brings last. */
const URGENT: DataGap['reason'][] = [
  'refused',
  'broken',
  'slow',
  'too_large',
  'no_size',
  'unread',
  'changing',
  'later',
  'unknown',
]
export const sortedGaps = (gaps: DataGap[]) =>
  gaps.toSorted((a, b) => URGENT.indexOf(a.reason) - URGENT.indexOf(b.reason))

/** The gaps to show. After a failure only the files that may have caused it. */
export const shownGaps = (way: Pick<DataWay, 'error_code' | 'gaps'>) =>
  !way.error_code
    ? way.gaps
    : way.error_code === 'device_io'
      ? way.gaps.filter((g) => g.reason === 'broken' || g.reason === 'slow')
      : []

export const DRIVER = 'hmi-ftp'

/** What a person finds in the form before anything was entered. */
export function firstInput(panel: string | null): DataWayInput {
  return {
    driver: DRIVER,
    port: null,
    options: panel ? { panel } : {},
    username: '',
    password: '',
    enabled: true,
    every_hours: 24,
    keep_days: 365,
    recipe_words: ['recipe', 'reçete', 'recete'],
    log_events: false,
  }
}

/** The settings as they are. The stored password stays where it is. */
export const inputOf = (w: DataWay): DataWayInput => ({
  driver: w.driver,
  port: w.port,
  options: w.options,
  username: w.username,
  password: w.has_password ? null : '',
  enabled: w.enabled,
  every_hours: w.every_hours,
  keep_days: w.keep_days,
  recipe_words: w.recipe_words,
  log_events: w.log_events,
})

/** What a trial depends on: with another answer to one of these it has to be done again. */
export const connectionOf = (f: DataWayInput) =>
  JSON.stringify([f.port, f.options, f.username.trim(), f.password, f.recipe_words])

/** The words as people type them, with commas or on lines of their own. */
export const wordsOf = (text: string) => [
  ...new Set(
    text
      .split(/[,;\n]/)
      .map((w) => w.trim())
      .filter(Boolean),
  ),
]

export type Verdict = 'good' | 'no_recipes' | 'nothing'
/** Signing in alone is not enough: the files must be there, and recipes known as such. */
export const verdictOf = (t: DataTrial): Verdict => (t.recipes ? 'good' : t.logs ? 'no_recipes' : 'nothing')

/** The numbers to choose from, with the one that is set already. */
export const choices = (usual: number[], set: number | null) =>
  set === null || usual.includes(set) ? usual : [...usual, set].sort((a, b) => a - b)

/** The families whose documents speak of an FTP server and that the driver was made for. */
const MADE_FOR = /^(weintek\.|delta\.dop-1|mitsubishi\.got2000$)/

/** Whether the library knows that a model hands out recipes and logs. */
export function handsOut(family: Pick<Family, 'id' | 'protocols' | 'models'>, model: Pick<Model, 'ports'>) {
  if (!MADE_FOR.test(family.id)) return undefined
  const over = family.protocols?.find((p) => p.name === 'FTP')
  const wired = (m: Pick<Model, 'ports'>) => !!m.ports?.some((p) => p.kind === 'ethernet')
  // Some series have types with and without a network.
  return over && (wired(model) || !family.models.some(wired)) ? over : undefined
}

/** One changed recipe, as an event tells it. */
export interface Changed {
  path: string
  change: 'added' | 'changed' | 'removed'
  file?: string
  content: number | null
  older?: number | null
}

/** Share of the way from `from` to `to`, for the line of the changes. */
export const along = (at: number, from: number, to: number) =>
  Math.min(1, Math.max(0, (at - from) / Math.max(1, to - from)))
