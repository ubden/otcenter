import type { Entry } from '../../../api/queries'
import type { CardContent, CardImage, CardWork, Job } from '../../../api/types'
import type { Key } from '../../../i18n'

export const KINDS = ['sd', 'micro_sd', 'cf'] as const
/** A disk is no card, but its images are kept in the same way. */
export type Kind = (typeof KINDS)[number] | 'disk'

/** An industrial computer: its disk stays inside, and a program on it can copy it while it works. */
export const isComputer = (entry: Entry | undefined) => entry?.family.class === 'ipc'

/** The kind of card that this model takes, if it takes one. */
export function slotOf(entry: Entry | undefined): Kind | undefined {
  const slot = entry?.model.ports.map((p) => KINDS.find((k) => k === p.kind)).find(Boolean)
  return slot ?? (entry?.family.class === 'single_board' ? 'micro_sd' : undefined)
}

const NOTHING: CardWork = {
  card: '',
  kind: 'raw',
  program: '',
  content: null,
  note: '',
  image: null,
  before: null,
  touched: false,
  written: false,
  code: null,
}

export const workOf = (job: Job): CardWork => ({ ...NOTHING, ...(job.result as Partial<CardWork>) })

/** Such work needs the reader, and there is one for the whole plant. */
const holdsCard = (j: Job) => j.kind === 'card_read' || j.kind === 'card_write'

/** Such work leaves the reader alone: a file comes from somewhere else. */
export const isDelivery = (j: Job) => j.kind === 'card_upload' || j.kind === 'computer_image'

const interrupted = (j: Job) => j.error_text === 'interrupted'

/** What is going on with the cards of a device, and what went wrong and still matters. */
export function cardWork(jobs: Job[] = [], device: string) {
  const open = jobs.filter((j) => (holdsCard(j) || isDelivery(j)) && !j.finished_at)
  const mine = open.filter((j) => j.device_id === device)
  const ended = jobs
    .filter((j) => (holdsCard(j) || j.kind === 'computer_image') && j.device_id === device && j.finished_at)
    .sort((a, b) => (b.finished_at ?? 0) - (a.finished_at ?? 0))
  // A card that was left half written stays a problem until one was written completely.
  const spoiled = ended.find((j) => j.kind === 'card_write' && (j.state === 'done' || workOf(j).touched))
  const last = spoiled?.state === 'failed' ? spoiled : ended[0]
  const matters =
    last?.state === 'failed' &&
    workOf(last).code !== 'card_stopped' &&
    // The copy was complete when the server ended, and the image is in the list.
    !(last.kind !== 'card_write' && workOf(last).image)
  return {
    running: mine.find(holdsCard) ?? mine[0],
    elsewhere: open.find((j) => holdsCard(j) && j.device_id !== device),
    trouble: matters ? last : undefined,
  }
}

/**
 * Why this image does not fit: to the device, whose cards usually hold something else, or on the
 * card that is in the reader. All of it is said before somebody agrees.
 */
export function doubtsOf(image: CardContent | null, usual: CardContent | null, card: CardContent | null): Key[] {
  const doubts: Key[] = []
  if (image !== usual)
    doubts.push(usual === 'simatic' ? 'card_other_expected' : usual ? 'card_other_image' : 'card_other_unknown')
  if (card === 'simatic' && image !== 'simatic') doubts.push('card_other_card')
  return doubts
}

export interface Failure {
  title: Key
  /** Why it happened, when that says more than the rest. */
  why?: string
  /** In what state the card is now. */
  text: Key
}

/** What a failed job means for the card in somebody's hand. */
export function failureOf(job: Job): Failure {
  const { touched, written, code } = workOf(job)
  const stopped = code === 'card_stopped'
  const why = interrupted(job) ? 'card_interrupted' : code && !stopped ? `err_${code}` : undefined
  if (job.kind === 'card_upload') return { title: 'card_upload_failed', why, text: 'card_upload_undone' }
  if (job.kind === 'computer_image')
    return { title: stopped ? 'image_stopped' : 'image_failed', why, text: 'image_undone' }
  if (job.kind === 'card_read')
    return { title: stopped ? 'card_copy_stopped' : 'card_copy_failed', why, text: 'card_copy_undone' }
  if (!touched) return { title: stopped ? 'card_write_stopped' : 'card_write_failed', why, text: 'card_untouched' }
  if (interrupted(job)) return { title: 'card_unsure', why, text: 'card_unseen' }
  if (code === 'card_differs') return { title: 'card_unusable', why, text: 'card_replace' }
  // The start of a card is written last. Once it is there, the card looks complete.
  return { title: 'card_unusable', why, text: written ? 'card_unverified' : 'card_empty_now' }
}

/** The newest image of the card itself, and the last one that went to a card and back. */
export function factsOf(images: CardImage[]) {
  const last = images.find((i) => i.origin !== 'before_write') ?? images[0]
  const proven = images.reduce<CardImage | undefined>(
    (best, i) => ((i.proven_at ?? 0) > (best?.proven_at ?? 0) ? i : best),
    undefined,
  )
  return { last, proven }
}

export const unreadBytes = (image: CardImage) => image.unreadable.reduce((sum, [, length]) => sum + length, 0)

export interface Sample {
  at: number
  /** Megabytes. */
  done: number
}

/** Older samples say nothing about how fast the card is now. */
const WINDOW = 20_000

export const follow = (path: Sample[], next: Sample) => [...path.filter((s) => s.at > next.at - WINDOW), next]

/** Megabytes a second over the last seconds, and the seconds that the rest takes at this speed. */
export function paceOf(path: Sample[], total: number, now: number) {
  const [first, last] = [path[0], path.at(-1)]
  if (!first || !last) return undefined
  // There is news every second. Silence for longer than that is time without progress.
  const seconds = ((now - last.at > 3000 ? now : last.at) - first.at) / 1000
  const speed = (last.done - first.done) / seconds
  return seconds >= 2 && speed > 0 ? { speed, left: (total - last.done) / speed } : undefined
}

/** The size that is printed on such a card, if there is one: 15.9 billion bytes are sold as 16 GB. */
export function printedSize(bytes: number) {
  const [unit, name] = bytes < 1e9 ? [1e6, 'MB'] : [1e9, 'GB']
  const size = 2 ** Math.round(Math.log2(bytes / unit))
  return Math.abs(bytes / unit / size - 1) < 0.12 ? `${size} ${name}` : undefined
}

/** What the server takes as an image before it has seen the file: see `ImageKind::is_possible`. */
const KNOWN =
  /\.(gz|xz|zst|bz2|zip|7z|rar|wim|vhdx?|vmdk|qcow2|tar|tgz|ffu|tibx?|mrimg|mrbak|gho|adi|pbd|v2i|spf|sna)$/i
export const isPossible = ({ name, size }: { name: string; size: number }) =>
  size > 0 && (size % 512 === 0 || KNOWN.test(name))
/** Only a bare copy goes back to a card from here. */
export const isBare = (name: string) => !KNOWN.test(name)

export type Cell = 'off' | 'half' | 'on' | 'bad'

/**
 * The state of each of `count` equal parts of a card. `step` is that of a job; without one the
 * parts are those of a finished image.
 */
export function cellsOf(count: number, { step, share = 0, unreadable = [], size = 0 }: CellInput): Cell[] {
  return Array.from({ length: count }, (_, i) => {
    if (step === 'verify') return i < share * count ? 'on' : 'half'
    if (step === 'read' || step === 'save_current') return i < share * count ? 'on' : 'off'
    // The first part of a card comes last, so that a card pulled out halfway is plainly empty.
    if (step === 'write') return i === 0 ? (share >= 1 ? 'on' : 'off') : i <= share * (count - 1) ? 'on' : 'off'
    if (step !== undefined) return 'off'
    const [from, to] = [(i / count) * size, ((i + 1) / count) * size]
    return unreadable.some(([at, length]) => at < to && at + length > from) ? 'bad' : 'on'
  })
}

export interface CellInput {
  step?: string
  /** How much of the step is done, from 0 to 1. */
  share?: number
  unreadable?: [number, number][]
  size?: number
}
