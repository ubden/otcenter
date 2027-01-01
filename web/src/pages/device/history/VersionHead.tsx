import {
  ArrowDown,
  ArrowLeft,
  ArrowLeftRight,
  ArrowUp,
  BadgeCheck,
  ChevronDown,
  Cpu,
  Download,
  History,
  Pencil,
  Upload,
} from 'lucide-react'
import { type ReactNode, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { Link } from 'react-router'
import { ApiError, api } from '../../../api/client'
import { useCopied } from '../../../api/copies'
import { useActiveLoad, useLook, useRunning, useTakesPrograms } from '../../../api/load'
import { type Entry, useBackups, useCan, useChange } from '../../../api/queries'
import type { Device, DeviceStatus, Version } from '../../../api/types'
import { useActiveWriteBack, useGoesBack } from '../../../api/writeback'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, Field, IconButton, Input, Modal, working } from '../../../ui/base'
import { Choice } from '../../../ui/Choice'
import { DeviceArt } from '../../../ui/device'
import { pageOf } from '../../../ui/near'
import { MANY, type Option } from '../../../ui/sought'
import { STAGE_ACTION, StageSurface } from '../../../ui/stage'
import { SecondSign } from '../../copies/SecondSign'
import { LoadDialog } from '../load/LoadDialog'
import { workOf } from '../load/state'
import { useWriteBackDialog } from '../writeback/WriteBackDialog'
import { BAR } from './steps'
import { useAuthor } from './words'

interface HeadProps {
  device: Device | undefined
  entry: Entry | undefined
  status: DeviceStatus | undefined
  v: Version
  /** Name of the opened part, for the line that stays. */
  part?: string
  /** The pair of versions and the way through their changes. */
  children: ReactNode
}

/** What this version is. While the page scrolls, only its last line stays on top. */
export function VersionHead({ device, entry, status, v, part, children }: HeadProps) {
  const { t, when, text, error } = useI18n()
  const engineer = useCan('engineer')
  const author = useAuthor()
  const takes = useTakesPrograms(device)
  const goesBack = useGoesBack(device)
  const onBoard = useRunning(v.device_id, takes).data?.version === v.id
  const running = useBackups().get(v.device_id)?.device_version === v.number || onBoard
  const active = useActiveLoad(v.device_id)
  const look = useLook(v.device_id, v.id, { on: takes && engineer && !active && !onBoard, watch: true }).data
  const mine = active && workOf(active).version === v.id
  const second = useCopied(v.device_id)?.(v.id)
  const returning = useActiveWriteBack(v.device_id)
  const back = useWriteBackDialog(device)
  const [loading, setLoading] = useState(false)
  const [noting, setNoting] = useState(false)
  const box = useRef<HTMLDivElement>(null)
  const story = useRef<HTMLDivElement>(null)
  const [height, setHeight] = useState(0)
  const [stuck, setStuck] = useState(false)
  const approve = useChange(
    (on: boolean) => api<Version>('PATCH', `/versions/${v.id}`, { approved: on }),
    'version',
    'versions',
  )

  useLayoutEffect(() => {
    const el = box.current
    if (!el) return
    const watcher = new ResizeObserver(() => setHeight(el.offsetHeight))
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])
  useEffect(() => {
    if (!story.current) return
    const watcher = new IntersectionObserver(([e]) => setStuck(!e?.isIntersecting), {
      root: pageOf(box.current),
      rootMargin: '-8px 0px 0px',
    })
    watcher.observe(story.current)
    return () => watcher.disconnect()
  }, [])

  const facts = [v.identity?.order_code, v.identity?.firmware, v.identity?.serial].filter(Boolean)
  const doubts = active || onBoard ? [] : (look?.doubts ?? [])
  const limits = [
    ...(v.restorable || takes || goesBack ? [] : [t('not_restorable')]),
    ...doubts.map((d) => error(new ApiError(409, d.code, d.detail))),
    ...v.missing.map((m) => text(m)),
  ]
  return (
    <div ref={box} className="sticky z-20" style={{ top: BAR - height }}>
      <StageSurface>
        <div ref={story} className="relative z-2 px-5 pt-4 pb-6 sm:px-8">
          <div className="mb-3 flex flex-wrap items-center gap-2">
            <Link
              to={`/cihaz/${v.device_id}?sekme=history`}
              viewTransition
              className="-ml-3 inline-flex h-9 items-center gap-1.5 rounded-[10px] px-3.5 font-medium text-ink-2 transition-colors hover:bg-raised hover:text-ink"
            >
              <ArrowLeft size={16} />
              {t('tab_history')}
            </Link>
            {engineer && (
              <span className="ml-auto flex flex-wrap gap-2">
                {device && (mine || (look && !active && !onBoard && !doubts.length)) && (
                  <button type="button" className={STAGE_ACTION} onClick={() => setLoading(true)}>
                    <Upload size={16} />
                    {t(mine ? 'load_open' : 'load_button')}
                  </button>
                )}
                {device && !takes && (
                  <button
                    type="button"
                    className={STAGE_ACTION}
                    onClick={() => back.open({ version: v, job: returning })}
                  >
                    <History size={16} />
                    {t(returning ? 'load_open' : 'wb_button')}
                  </button>
                )}
                <button
                  type="button"
                  className={STAGE_ACTION}
                  title={v.approved_by ? undefined : t('approve_hint')}
                  {...working(approve.isPending, () => approve.mutate(!v.approved_by))}
                >
                  <BadgeCheck size={16} />
                  {t(v.approved_by ? 'approve_undo' : 'approve')}
                </button>
                <a href={`/api/v1/versions/${v.id}/zip`} className={STAGE_ACTION}>
                  <Download size={16} />
                  {t('download_all')}
                </a>
              </span>
            )}
          </div>
          <div className="flex items-start gap-6">
            <span
              className="look-device grid h-24 w-28 shrink-0 place-items-center max-sm:hidden"
              style={{ viewTransitionName: `device-${v.device_id}` }}
            >
              <DeviceArt model={entry?.model} status={status ?? null} fit={{ w: 112, h: 96 }} />
            </span>
            <div className="grid min-w-0 flex-1 gap-x-12 gap-y-4 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
              <div className="min-w-0">
                <p className="truncate text-ink-2">{device?.name}</p>
                <h1 className="flex flex-wrap items-center gap-x-4 gap-y-1 text-[28px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
                  {t('version_n', { n: v.number })}
                  {v.approved_by && (
                    <Badge icon={<BadgeCheck size={16} />} className="text-ok">
                      {t('approved_by', { who: v.approved_by })}
                    </Badge>
                  )}
                  {running && (
                    <Badge icon={<Cpu size={15} />} className="text-ink-2">
                      {t('v_in_device')}
                    </Badge>
                  )}
                </h1>
                <p className="mt-1 text-ink-2">
                  {t(`why_${v.reason}`)} · {when(v.at)} · {author(v)}
                  {second && ' · '}
                  <SecondSign at={second} />
                </p>
                {facts.length > 0 && <p className="mt-0.5 font-mono text-[12.5px] text-ink-3">{facts.join('  ')}</p>}
                {(v.note || engineer) && (
                  <p className="mt-2 max-w-prose break-words">
                    {v.note}
                    {engineer && (
                      <Button
                        small
                        variant="quiet"
                        className={v.note ? 'ml-1' : '-ml-2'}
                        onClick={() => setNoting(true)}
                      >
                        <Pencil size={13} />
                        {t(v.note ? 'edit' : 'add_note')}
                      </Button>
                    )}
                  </p>
                )}
                {approve.error && (
                  <div className="mt-3">
                    <ErrorNote error={approve.error} />
                  </div>
                )}
              </div>
              {limits.length > 0 && (
                <div className="self-end text-[13px] text-ink-2 lg:border-l lg:border-ink/12 lg:pl-6">
                  {v.restorable && <p className="font-medium text-ink">{t('version_missing')}</p>}
                  {doubts.length > 0 && <p className="font-medium text-ink">{t('load_blocked_version')}</p>}
                  <ul className="flex flex-col gap-0.5">
                    {limits.map((x) => (
                      <li key={x}>{x}</li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          </div>
        </div>
        <div className="relative z-2 flex h-15 items-center gap-2 border-t border-ink/10 px-5 sm:px-8">
          <span
            aria-hidden={!stuck}
            className="grid min-w-0 transition-[grid-template-columns,opacity] duration-300 ease-[cubic-bezier(0.2,0.8,0.2,1)] max-lg:hidden"
            style={{ gridTemplateColumns: stuck ? '1fr' : '0fr', opacity: stuck ? 1 : 0 }}
          >
            <span className="min-w-0 overflow-hidden text-[13px] leading-snug whitespace-nowrap">
              <span className="block max-w-56 truncate pr-6 font-semibold">{device?.name}</span>
              <span className="block max-w-56 truncate pr-6 text-ink-2">{part}</span>
            </span>
          </span>
          {children}
        </div>
      </StageSurface>
      {noting && <NoteForm v={v} onClose={() => setNoting(false)} />}
      {back.dialog}
      {loading && device && (
        <LoadDialog device={device} version={v} job={mine ? active : undefined} onClose={() => setLoading(false)} />
      )}
    </div>
  )
}

const Badge = ({ icon, className, children }: { icon: ReactNode; className: string; children: ReactNode }) => (
  <span
    className={cx(
      'inline-flex items-center gap-1.5 text-sm font-medium tracking-normal [font-stretch:100%]',
      className,
    )}
  >
    {icon}
    {children}
  </span>
)

/** The two versions whose difference is shown. The signs return beside every changed line. */
export function Pair({
  v,
  older,
  others,
  onOlder,
  onNewer,
  onSwap,
}: {
  v: Version
  older: Version | undefined
  others: Version[]
  onOlder: (id: string | undefined) => void
  onNewer: (id: string) => void
  onSwap: () => void
}) {
  const { t } = useI18n()
  const all = useMemo(() => [...others, v].sort((a, b) => b.number - a.number), [others, v])
  // One of the lists is shorter by one, and both sides have to work the same way.
  const many = all.length > MANY
  return (
    <span className="flex min-w-0 items-center gap-1">
      <Side
        sign="−"
        v={older}
        label={t('compare_with')}
        list={others}
        many={many}
        none
        onPick={(id) => onOlder(id || undefined)}
      />
      <IconButton label={t('compare_swap')} disabled={!older} className="size-9 rounded-full" onClick={onSwap}>
        <ArrowLeftRight size={16} />
      </IconButton>
      <Side sign={older && '+'} v={v} label={t('compare_shown')} list={all} many={many} onPick={onNewer} />
      {older && older.number > v.number && (
        <span className="ml-2 text-[13px] text-ink-2 max-xl:hidden">{t('compare_back')}</span>
      )}
    </span>
  )
}

/** Makes the entries of the choice. `none` adds one for the contents alone. */
function useOptions(list: Version[], none: boolean | undefined) {
  const { t, when, locale } = useI18n()
  const author = useAuthor()
  return useCallback((): Option[] => {
    // A date is typed in more ways than it is written here.
    const days = (['long', 'numeric', '2-digit'] as const).map(
      (month) => new Intl.DateTimeFormat(locale, { day: 'numeric', month, year: 'numeric' }),
    )
    const iso = new Intl.DateTimeFormat('sv-SE')
    const versions = list.map((x) => ({
      value: x.id,
      label: `v${x.number} · ${when(x.at)}${x.approved_by ? ` · ${t('approved')}` : ''}`,
      names: [String(x.number), `v${x.number}`],
      sub: x.note,
      also: [...[...days, iso].map((d) => d.format(x.at)), author(x), x.approved_by].join(' '),
    }))
    return none ? [{ value: '', label: t('compare_none') }, ...versions] : versions
  }, [list, none, t, when, locale])
}

function Side({
  sign,
  v,
  label,
  list,
  many,
  none,
  onPick,
}: {
  sign: '+' | '−' | undefined
  v: Version | undefined
  label: string
  list: Version[]
  /** Too many for the list of the browser. */
  many: boolean
  none?: boolean
  onPick: (id: string) => void
}) {
  const { t, locale } = useI18n()
  const options = useOptions(list, none)
  return (
    <span
      data-side={none ? 'older' : 'newer'}
      className="relative inline-flex h-10 min-w-0 items-center gap-2 rounded-full bg-ink/10 pr-3 pl-1.5 transition-colors focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-accent hover:bg-ink/16"
    >
      <span
        aria-hidden="true"
        className={cx(
          'grid size-7 shrink-0 place-items-center rounded-full font-mono font-medium',
          !v || !sign ? 'bg-ink/8 text-ink-3' : sign === '+' ? 'bg-add-soft text-add' : 'bg-del-soft text-del',
        )}
      >
        {v ? sign : ''}
      </span>
      <span className="font-semibold whitespace-nowrap tabular-nums">{v ? `v${v.number}` : t('compare_nothing')}</span>
      {v && (
        <span className="truncate text-[13px] text-ink-2 tabular-nums max-md:hidden">
          {new Date(v.at).toLocaleString(locale, {
            day: 'numeric',
            month: 'short',
            hour: '2-digit',
            minute: '2-digit',
          })}
        </span>
      )}
      <ChevronDown size={14} className="shrink-0 text-ink-3" />
      {many ? (
        <Choice
          label={label}
          current={v ? `v${v.number}` : t('compare_none')}
          value={v?.id ?? ''}
          options={options}
          hint={t('choice_version')}
          onPick={onPick}
          className="absolute inset-0 size-full cursor-pointer opacity-0"
        />
      ) : (
        <select
          aria-label={label}
          title={label}
          value={v?.id ?? ''}
          onChange={(e) => onPick(e.target.value)}
          className="absolute inset-0 size-full cursor-pointer opacity-0"
        >
          {options().map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>
      )}
    </span>
  )
}

/** Goes to the change before or after, also with P and N. */
export function Steps({
  at,
  count,
  onStep,
}: {
  at: number | undefined
  /** Unknown until the text is here. */
  count: number | undefined
  onStep: (by: 1 | -1) => void
}) {
  const { t } = useI18n()
  return (
    <span className="ml-auto flex shrink-0 items-center gap-1">
      <span className="mr-1 text-[13px] text-ink-2 tabular-nums max-sm:hidden" role="status">
        {count !== undefined && (at === undefined ? t('changes_n', { n: count }) : `${at + 1} / ${count}`)}
      </span>
      <IconButton
        label={t('change_previous')}
        aria-keyshortcuts="p"
        className="size-9 bg-ink/10"
        onClick={() => onStep(-1)}
      >
        <ArrowUp size={16} />
      </IconButton>
      <IconButton label={t('change_next')} aria-keyshortcuts="n" className="size-9 bg-ink/10" onClick={() => onStep(1)}>
        <ArrowDown size={16} />
      </IconButton>
    </span>
  )
}

function NoteForm({ v, onClose }: { v: Version; onClose: () => void }) {
  const { t } = useI18n()
  const [note, setNote] = useState(v.note)
  const save = useChange(() => api('PATCH', `/versions/${v.id}`, { note }), 'version', 'versions')
  return (
    <Modal
      title={t('version_n', { n: v.number })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="version-note" variant="primary" busy={save.isPending}>
            {t('save')}
          </Button>
        </>
      }
    >
      <form
        id="version-note"
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('note')} hint={t('note_hint')}>
          <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
        </Field>
        <ErrorNote error={save.error} />
      </form>
    </Modal>
  )
}
