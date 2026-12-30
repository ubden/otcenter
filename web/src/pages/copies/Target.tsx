import { Ellipsis, Pencil, Power, Trash2 } from 'lucide-react'
import { type ReactNode, useEffect, useId, useState } from 'react'
import { ApiError, api } from '../../api/client'
import { useCan, useChange, useJobs, useOrder } from '../../api/queries'
import type { CopyTarget, Job } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, cx, ErrorNote, Facts, IconButton, Menu, MenuItem } from '../../ui/base'
import { timeOfDay, useSeconds } from '../../ui/clock'
import { Mark, STATE_COLOR } from '../../ui/device'
import { StageSurface } from '../../ui/stage'
import { useSpan } from '../device/cards/Working'
import { follow, paceOf, type Sample } from '../device/cards/work'
import { fileSize } from '../device/history/words'
import {
  helpOf,
  inputOf,
  isStep,
  isStopped,
  isTight,
  isTroubled,
  isUnchecked,
  jobOf,
  kindOf,
  markOf,
  workOf,
} from './state'
import { Way, type Wire } from './Way'

const MB = 1 << 20

/** What was seen of the running work, kept outside of the page like that of the memory cards. */
const seen = new Map<string, Sample[]>()

const percent = (share: number, lang: string) => {
  const n = Math.floor(share * 100)
  return lang === 'tr' ? `%${n}` : `${n}%`
}

/** One place with a second copy: how it stands, what is wrong and what can be done. */
export function Target({ target: v, onEdit }: { target: CopyTarget; onEdit: () => void }) {
  const { t, lang } = useI18n()
  const id = useId()
  const admin = useCan('admin')
  const engineer = useCan('engineer')
  const job = jobOf(useJobs().data, v.id)
  const { start, job: ordered } = useOrder((task: 'start' | 'check') => api<Job>('POST', `/copies/${v.id}/${task}`))
  const [removing, setRemoving] = useState(false)
  const flip = useChange(
    (enabled: boolean) => api('PUT', `/copies/${v.id}`, { ...inputOf(v), enabled }),
    'copies',
    'copied',
  )
  const [, tick] = useState(0)
  // "Two minutes ago" is only true for a minute.
  useSeconds(() => tick((n) => n + 1))

  const mark = job ? 'ok' : markOf(v)
  const troubled = !job && isTroubled(v)
  const unchecked = !job && isUnchecked(v)
  const told = troubled || unchecked || !!v.lost
  const state = job
    ? t(job.state === 'queued' ? 'copy_s_queued' : job.kind === 'copy_check' ? 'copy_s_check' : 'copy_s_run')
    : isStopped(v) && v.state !== 'off'
      ? t('copy_s_stopped')
      : v.lost && !troubled && v.state !== 'off'
        ? t('copy_s_lost')
        : unchecked && !troubled
          ? t('copy_s_unchecked')
          : v.state === 'waiting'
            ? t(v.versions_open ? 'copy_s_waiting' : 'copy_s_more', { n: v.versions_open })
            : t(`copy_s_${v.state}`)
  const share = !job ? undefined : job.total ? Math.min(1, job.done / job.total) : null
  const wire: Wire = troubled
    ? 'cut'
    : v.state === 'off' || v.state === 'new'
      ? 'none'
      : v.versions_open
        ? 'open'
        : 'whole'
  return (
    <article aria-labelledby={id} className="rounded-2xl border border-line bg-panel shadow-panel">
      <StageSurface morph={false} className="rounded-t-2xl px-4 pt-6 pb-4 sm:px-7">
        <div className="relative z-2">
          <Way
            from={{ place: 'here', name: t('copy_from'), on: true }}
            to={{ place: kindOf(v), name: v.name, on: !!job || (v.enabled && !troubled && !!v.done_at) }}
            wire={wire}
            share={share}
            busy={!!job}
            mark={troubled ? 'warning' : undefined}
            says={typeof share === 'number' ? percent(share, lang) : undefined}
          />
        </div>
      </StageSurface>
      <div className="flex flex-col gap-5 px-5 py-5 sm:px-7 sm:py-6">
        <header className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <h3 id={id} className="text-lg leading-snug font-semibold break-words">
              {v.name}
            </h3>
            <p role="status" className={cx('mt-0.5 flex items-center gap-1.5', told ? 'font-medium' : 'text-ink-2')}>
              <Mark c={mark} />
              <span className={told ? STATE_COLOR[mark] : undefined}>{state}</span>
            </p>
          </div>
          {admin && (
            <Menu
              trigger={(open, toggle) => (
                <IconButton label={`${t('copy_more')}: ${v.name}`} aria-expanded={open} onClick={toggle}>
                  <Ellipsis size={18} />
                </IconButton>
              )}
            >
              <MenuItem onClick={onEdit}>
                <Pencil size={15} />
                {t('copy_change')}
              </MenuItem>
              <MenuItem onClick={() => flip.mutate(!v.enabled)} disabled={flip.isPending}>
                <Power size={15} />
                {t(v.enabled ? 'copy_turn_off' : 'copy_turn_on')}
              </MenuItem>
              <MenuItem danger onClick={() => setRemoving(true)}>
                <Trash2 size={15} />
                {t('copy_remove')}
              </MenuItem>
            </Menu>
          )}
        </header>
        <Last v={v} />
        {job && <Running job={job} />}
        <Troubles
          v={v}
          running={!!job}
          onEdit={admin ? onEdit : undefined}
          off={
            admin && (
              <Button small busy={flip.isPending} onClick={() => flip.mutate(false)}>
                {t('copy_off_here')}
              </Button>
            )
          }
        />
        <Details v={v} />
        <ErrorNote error={flip.error ?? start.error} />
        {engineer && !job && (
          <div className="flex flex-wrap items-center gap-2">
            {v.enabled ? (
              <>
                <Button busy={start.isPending} onClick={() => start.mutate('start')}>
                  {t(isStopped(v) ? 'copy_go_on' : 'copy_start')}
                </Button>
                {!!v.done_at && (
                  <Button variant="quiet" busy={start.isPending} onClick={() => start.mutate('check')}>
                    {t('copy_check')}
                  </Button>
                )}
              </>
            ) : (
              admin && (
                <Button busy={flip.isPending} onClick={() => flip.mutate(true)}>
                  {t('copy_turn_on')}
                </Button>
              )
            )}
            {ordered?.state === 'done' && <Ended job={ordered} />}
          </div>
        )}
      </div>
      {removing && <Remove v={v} onClose={() => setRemoving(false)} />}
    </article>
  )
}

/** The last good copy, in words that need no table. */
function Last({ v }: { v: CopyTarget }) {
  const { t, ago, when, locale } = useI18n()
  return (
    <div>
      <p className="text-[13px] text-ink-3">{t('copy_last')}</p>
      <p
        className="text-xl leading-snug font-semibold tracking-[-0.01em] tabular-nums [font-stretch:108%]"
        title={v.done_at ? when(v.done_at) : undefined}
      >
        {v.done_at
          ? t('copy_last_is', {
              ago: ago(v.done_at),
              n: v.versions,
              size: fileSize(v.bytes, locale).replace(' ', '\u00a0'),
            })
          : t('copy_last_none')}
      </p>
      {(!!v.done_at || v.files > 0) && (
        <p className="mt-1 text-ink-2">
          {t('copy_proof_new')}{' '}
          {v.checked_at &&
            t(v.oldest_check ? 'copy_proof_old' : 'copy_proof_again', {
              ago: ago(v.checked_at),
              oldest: ago(v.oldest_check ?? v.checked_at),
            })}
        </p>
      )}
    </div>
  )
}

function Running({ job }: { job: Job }) {
  const { t, locale } = useI18n()
  const engineer = useCan('engineer')
  const span = useSpan()
  const stop = useChange(() => api('POST', `/jobs/${job.id}/stop`), 'jobs')
  useEffect(() => {
    const path = seen.get(job.id) ?? []
    if (path.at(-1)?.done !== job.done) seen.set(job.id, follow(path, { at: Date.now(), done: job.done }))
  }, [job.id, job.done])
  const pace = job.total ? paceOf(seen.get(job.id) ?? [], job.total, Date.now()) : undefined
  const name = isStep(job.step) ? t(`copy_step_${job.step}`) : t('copy_s_queued')
  const halting = stop.isPending || stop.isSuccess
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 rounded-xl bg-raised px-4 py-3">
      <div className="min-w-0 flex-1 basis-56">
        <p className="font-medium">{name}</p>
        <p className="text-[13px] text-ink-2 tabular-nums">
          {job.total > 0 &&
            `${fileSize(job.done * MB, locale)} / ${fileSize(job.total * MB, locale)}${pace ? ` · ${t('card_left', { t: span(pace.left) })}` : ''}`}
          {!job.total && t('copy_measuring')}
        </p>
        <span
          className="sr-only"
          role="progressbar"
          aria-label={name}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={job.total ? Math.round((job.done / job.total) * 100) : undefined}
        />
      </div>
      {engineer && (
        <Button small title={t('copy_stop_p')} busy={halting} onClick={() => stop.mutate()}>
          {t(halting ? 'card_stopping' : 'card_stop')}
        </Button>
      )}
      <ErrorNote error={stop.error} />
    </div>
  )
}

/** What a person should know or do. Nothing stands here while all is well. */
function Troubles({
  v,
  running,
  onEdit,
  off,
}: {
  v: CopyTarget
  running: boolean
  onEdit?: () => void
  /** The step out when another computer writes there. */
  off: ReactNode
}) {
  const { t, error, locale, when } = useI18n()
  const troubled = !running && isTroubled(v)
  const help = helpOf(v)
  const checkHelp = helpOf(v, v.check_error_code)
  const notes: ReactNode[] = []
  if (v.lost)
    notes.push(
      <Note key="lost" c="fault" title={t('copy_lost_h', { n: v.lost })}>
        {t('copy_lost_p')}
      </Note>,
    )
  if (troubled)
    notes.push(
      <Note
        key="error"
        c="warning"
        title={v.error_code ? error(new ApiError(409, v.error_code, v.error_text ?? '')) : t('copy_late_p')}
        action={
          v.error_code === 'copy_other_writer'
            ? off
            : onEdit && (
                <Button small onClick={onEdit}>
                  {t('copy_change')}
                </Button>
              )
        }
      >
        {help && <span className="block">{t(help)}</span>}
        {v.wait_until > Date.now() && (
          <span className="block">
            {t('copy_retry', {
              n: v.failures,
              at: new Date(v.wait_until).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' }),
            })}
          </span>
        )}
      </Note>,
    )
  // One that never ends would look healthy for as long as it runs.
  if (running && v.state === 'late') notes.push(<Note key="late" c="warning" title={t('copy_s_late')} />)
  if (!running && isUnchecked(v))
    notes.push(
      <Note
        key="check"
        c="warning"
        title={error(new ApiError(409, v.check_error_code!, v.check_error_text ?? ''))}
        action={v.check_error_code === 'copy_other_writer' && off}
      >
        {checkHelp && <span className="block">{t(checkHelp)}</span>}
        <span className="block">
          {t('copy_check_p')}{' '}
          {v.check_wait_until > Date.now() && t('copy_check_retry', { at: when(v.check_wait_until) })}
        </span>
      </Note>,
    )
  if (v.enabled && isStopped(v) && !running)
    notes.push(<Note key="stopped" title={t('copy_stopped_p', { at: timeOfDay(v.daily_at) })} />)
  if (v.state === 'off')
    notes.push(
      <Note key="off" title={t('copy_off_p')}>
        {t('copy_off_moved')}
      </Note>,
    )
  if (v.same_disk)
    notes.push(
      <Note
        key="same"
        c="warning"
        title={t('copy_same_h')}
        action={
          onEdit &&
          !troubled && (
            <Button small onClick={onEdit}>
              {t('copy_change')}
            </Button>
          )
        }
      >
        {t('copy_same_p')}
      </Note>,
    )
  if (v.damaged)
    notes.push(
      <Note
        key="damaged"
        c={v.repaired < v.damaged ? 'warning' : undefined}
        title={t('copy_damaged', { n: v.damaged, r: v.repaired })}
      >
        {t('copy_damaged_p')}
      </Note>,
    )
  if (isTight(v))
    notes.push(
      <Note key="tight" c="warning" title={t('copy_tight')}>
        {t('copy_help_full')}
      </Note>,
    )
  return notes.length > 0 && <div className="-mb-5 divide-y divide-line border-t border-line">{notes}</div>
}

function Note({
  c,
  title,
  action,
  children,
}: {
  c?: 'warning' | 'fault'
  title: string
  action?: ReactNode
  children?: ReactNode
}) {
  return (
    <div className="flex flex-wrap items-start gap-x-3 gap-y-2 py-3">
      {c && <Mark c={c} size={16} className="mt-0.5" />}
      <div className="min-w-0 flex-1 basis-52">
        <p className="font-medium [overflow-wrap:anywhere]">{title}</p>
        {children && <div className="text-[13px] text-ink-2">{children}</div>}
      </div>
      {action}
    </div>
  )
}

function Details({ v }: { v: CopyTarget }) {
  const { t, locale } = useI18n()
  const taken = [t('copy_w_programs'), v.images && t('copy_w_images'), v.screens && t('copy_w_screens')]
  return (
    <Facts
      className="text-[13px]"
      rows={[
        [
          t('folder'),
          <span key="path" className="font-mono text-[12.5px] [overflow-wrap:anywhere]">
            {v.path}
            {v.username && <span className="block font-sans text-ink-2">{t('copy_as', { who: v.username })}</span>}
          </span>,
        ],
        [t('copy_when'), t('copy_when_is', { at: timeOfDay(v.daily_at) })],
        [
          t('copy_what'),
          <span key="what">
            {taken.filter(Boolean).join(', ')}
            {!v.images && <span className="block text-ink-2">{t('copy_w_no_images')}</span>}
          </span>,
        ],
        [
          t('copy_free'),
          v.free !== null && v.total !== null && (
            <span key="free" className="tabular-nums">
              {t('copy_free_is', { free: fileSize(v.free, locale), total: fileSize(v.total, locale) })}
              {v.same_disk === null && <span className="block text-ink-2">{t('copy_t_apart_unknown')}</span>}
            </span>
          ),
        ],
      ]}
    />
  )
}

/** The answer to a button that was pressed here. */
function Ended({ job }: { job: Job }) {
  const { t } = useI18n()
  const { files = 0, damaged = 0, repaired = 0 } = workOf(job) ?? {}
  return (
    <p role="status" className="flex items-center gap-1.5 text-[13px] text-ink-2">
      <Mark c={damaged > repaired ? 'warning' : 'ok'} />
      {job.kind === 'copy'
        ? t(files ? 'copy_ended' : 'copy_ended_none', { n: files })
        : t(damaged ? 'copy_checked_bad' : 'copy_checked', { n: files, d: damaged, r: repaired })}
    </p>
  )
}

function Remove({ v, onClose }: { v: CopyTarget; onClose: () => void }) {
  const { t, error } = useI18n()
  const remove = useChange(() => api('DELETE', `/copies/${v.id}`), 'copies', 'copied')
  return (
    <Confirm
      title={t('copy_remove')}
      text={t('copy_remove_q', { name: v.name })}
      action={t('remove')}
      busy={remove.isPending}
      error={remove.error ? error(remove.error) : undefined}
      onClose={onClose}
      onConfirm={() => remove.mutate(undefined, { onSuccess: onClose })}
    />
  )
}
