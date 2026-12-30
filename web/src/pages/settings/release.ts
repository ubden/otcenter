import type { Update, UpdateNotes, UpdateState } from '../../api/types'

const DAY = 86_400_000
/** The server asks once a day. After more missed days than this, nobody can say "up to date". */
const FRESH = 3 * DAY

/** An installation on its way. Its three parts stand in this order. */
export const WORK = ['downloading', 'waiting', 'installing'] as const satisfies UpdateState[]
export type Work = (typeof WORK)[number]
export const isWork = (state: UpdateState): state is Work => (WORK as readonly UpdateState[]).includes(state)

/**
 * What the panel says first. `nowhere`: this program does not know where its releases are.
 * `never`: GitHub has not answered yet. `none`: it knows no release at all. `old`: there was nothing newer, but that may have changed.
 */
export type Look = Work | 'found' | 'updated' | 'nowhere' | 'never' | 'none' | 'current' | 'old'

/** `runs` is the version of the server. */
export function lookOf(u: Update, runs: string, now: number): Look {
  if (isWork(u.state)) return u.state
  if (u.found) return 'found'
  if (u.last?.ok && u.last.to === runs && now - u.last.at < DAY) return 'updated'
  if (!u.can_check) return 'nowhere'
  if (u.checked_at === null) return 'never'
  // A release that is not right is there all the same.
  const isKnown = now - u.checked_at < FRESH && !isOdd(u.failed?.code ?? '')
  if (!isKnown) return 'old'
  return u.nothing_yet ? 'none' : 'current'
}

/** Reasons that may be gone by themselves the next time, as the server counts them. */
const PASSING = [
  'update_unreachable',
  'update_certificate',
  'update_answer',
  'update_limit',
  'update_no_room',
  'update_disk',
  'update_waited',
  'update_interrupted',
  'update_card',
  'update_helper',
  'internal',
]

/**
 * How the last installation ended, as long as that matters for what is offered now. After
 * `failed` the server never tries this version again by itself.
 */
export function endOf({ last, found }: Update, runs: string): 'stopped' | 'passing' | 'failed' | undefined {
  // Another version runs or is offered meanwhile: then it is history.
  if (!last || last.ok || last.from !== runs || found?.version !== last.to) return undefined
  if (last.code === 'update_stopped') return 'stopped'
  return PASSING.includes(last.code ?? '') ? 'passing' : 'failed'
}

/** Whether GitHub has a release whose files are not right. Every other failed look is usual in a plant. */
export const isOdd = (code: string) => ['update_release', 'update_signature', 'update_manifest'].includes(code)

/** How much of the file is here, from 0 to 1. */
export const shareOf = ({ done, total }: Pick<Update, 'done' | 'total'>) => (total > 0 ? Math.min(1, done / total) : 0)

/** What is new, in the language of the person or else in the other one. */
export function notesOf(notes: UpdateNotes, lang: 'tr' | 'en') {
  const other = lang === 'tr' ? 'en' : 'tr'
  return notes[lang].length ? { lang, list: notes[lang] } : { lang: other, list: notes[other] }
}
