import { ArrowLeft, ChevronDown, Download, FileX2 } from 'lucide-react'
import { type ReactNode, useEffect, useMemo, useRef, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { ApiError } from '../../../api/client'
import { useDataFile, useDataText } from '../../../api/data'
import { useCan, useDevices, useLibrary, useRetry, useStatus } from '../../../api/queries'
import type { DataContent, DataFile } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { buttonLook, cx, Empty, ErrorNote, Loading, Segmented } from '../../../ui/base'
import { useAging } from '../../../ui/clock'
import { DeviceArt } from '../../../ui/device'
import { changeStarts } from '../../../ui/diff'
import { Failed } from '../../../ui/Failed'
import { STAGE_ACTION, StageLoading, StageSurface } from '../../../ui/stage'
import { TextView } from '../../../ui/TextView'
import { useMoments } from '../../log/time'
import { useSteps } from '../history/steps'
import { Steps } from '../history/VersionHead'
import { fileSize } from '../history/words'
import { Changes } from './Changes'
import { partsOf, shownPath } from './names'
import { type SheetHandle, SheetView } from './SheetView'
import { hasFormula, nearLines, type Row, sheetOf, shortened, told } from './table'

/** In the address: show the file alone, although there is an older state of it. */
const NOTHING = 'yok'
/** A table this short is shown whole. */
const SHORT = 40

type Range = 'near' | 'full'

/** One recipe or log of a panel: what it held on which day, and what changed in between. */
export function FilePage() {
  const { id = '', file: fileId = '' } = useParams()
  const { t } = useI18n()
  const retry = useRetry()
  const { data, error } = useDataFile(fileId)
  const [params, setParams] = useSearchParams()
  const device = useDevices().data?.find((d) => d.id === id)

  if (!data) {
    if (error instanceof ApiError && error.status === 404)
      return (
        <Empty title={t('data_no_file')}>
          <Link to={`/cihaz/${id}?sekme=data`} className="font-medium text-accent hover:underline">
            {t('tab_data')}
          </Link>
        </Empty>
      )
    if (error) return <Failed error={error} onRetry={retry} />
    return (
      <>
        <StageLoading className="min-h-44" />
        <Loading />
      </>
    )
  }
  const { file, contents } = data
  const at = Math.max(
    0,
    contents.findIndex((c) => String(c.id) === params.get('yeni')),
  )
  const newer = contents[at]
  const chosen = params.get('eski')
  // A log only grows, so nobody asks what is new in it.
  const usual = file.kind === 'recipe' ? contents[at + 1] : undefined
  const older = chosen === NOTHING ? undefined : (contents.find((c) => String(c.id) === chosen && c !== newer) ?? usual)
  const show = (to: DataContent, from?: DataContent | null) => {
    const next = new URLSearchParams({ yeni: String(to.id) })
    if (from !== undefined) next.set('eski', from ? String(from.id) : NOTHING)
    setParams(next, { replace: true })
  }
  return (
    <>
      <Head device={id} name={device?.name} model={device?.model_id} file={file} shown={newer} />
      <div className="px-5 py-8 sm:px-8">
        {!newer ? (
          <p className="max-w-prose text-ink-2">{t('data_let_go_p')}</p>
        ) : (
          <div
            className={cx(
              'grid grid-cols-1 items-start gap-x-12 gap-y-6',
              contents.length > 1 && 'lg:grid-cols-[13rem_minmax(0,1fr)]',
            )}
          >
            {contents.length > 1 && <Dates contents={contents} shown={newer} onPick={show} />}
            <Content
              key={`${newer.id} ${older?.id}`}
              file={file}
              contents={contents}
              newer={newer}
              older={older}
              picker={
                contents.length > 1 && (
                  <Against
                    contents={contents}
                    newer={newer}
                    older={older}
                    onPick={(from) => (from && from.at > newer.at ? show(from, newer) : show(newer, from ?? null))}
                  />
                )
              }
            />
          </div>
        )}
      </div>
    </>
  )
}

function Head({
  device,
  name,
  model,
  file,
  shown,
}: {
  device: string
  name: string | undefined
  model: string | undefined
  file: DataFile
  shown: DataContent | undefined
}) {
  const { t, ago, locale } = useI18n()
  const { on } = useMoments()
  const engineer = useCan('engineer')
  const status = useStatus(device)
  useAging()
  const lib = useLibrary()
  const { name: title, folder } = partsOf(file.path)
  const facts = [
    t(file.kind === 'recipe' ? 'data_recipe' : 'data_log'),
    shown && fileSize(shown.size, locale),
    file.gone_at !== null
      ? t('data_gone_on', { t: on(file.gone_at, true) })
      : t('data_fetched', { t: ago(file.fetched_at) }),
  ].filter(Boolean)
  return (
    <StageSurface>
      <div className="relative z-2 px-5 pt-4 pb-6 sm:px-8">
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <Link
            to={`/cihaz/${device}?sekme=data`}
            viewTransition
            className="-ml-3 inline-flex h-9 items-center gap-1.5 rounded-[10px] px-3.5 font-medium text-ink-2 transition-colors hover:bg-raised hover:text-ink"
          >
            <ArrowLeft size={16} />
            {t('tab_data')}
          </Link>
          {engineer && shown && (
            <a href={`/api/v1/data-contents/${shown.id}/file`} className={cx(STAGE_ACTION, 'ml-auto')}>
              <Download size={16} />
              {t('data_download')}
            </a>
          )}
        </div>
        <div className="flex items-center gap-6">
          <span
            className="look-device grid h-24 w-28 shrink-0 place-items-center max-sm:hidden"
            style={{ viewTransitionName: `device-${device}` }}
          >
            <DeviceArt
              model={model ? lib.byId.get(model)?.model : undefined}
              status={status ?? null}
              fit={{ w: 112, h: 96 }}
            />
          </span>
          <div className="min-w-0">
            <p className="truncate text-ink-2">{name}</p>
            <h1 className="text-[28px] leading-tight font-[620] tracking-[-0.022em] wrap-anywhere [font-stretch:112%]">
              {title}
            </h1>
            <p className="mt-1 text-ink-2">{facts.join(' · ')}</p>
            {folder && <p className="mt-0.5 font-mono text-[12.5px] wrap-anywhere text-ink-3">{folder}</p>}
          </div>
        </div>
      </div>
    </StageSurface>
  )
}

/** Names of the moments; with seconds where two of them fall into one minute. */
function useStamp(contents: DataContent[]) {
  const { on } = useMoments()
  const minute = (c: DataContent) => Math.floor(c.at / 60_000)
  return (c: DataContent, inside = false) => {
    const second = String(new Date(c.at).getSeconds()).padStart(2, '0')
    return on(c.at, inside) + (contents.some((x) => x !== c && minute(x) === minute(c)) ? `:${second}` : '')
  }
}

/** Every day on which the file was another one. */
function Dates({
  contents,
  shown,
  onPick,
}: {
  contents: DataContent[]
  shown: DataContent
  onPick: (to: DataContent) => void
}) {
  const { t } = useI18n()
  const stamp = useStamp(contents)
  return (
    <nav aria-label={t('data_dates')} className="lg:sticky lg:top-6">
      <h2 className="mb-2 font-semibold max-lg:sr-only">{t('data_dates')}</h2>
      <Pick
        className="w-full lg:hidden"
        label={t('data_shown')}
        value={shown.id}
        text={stamp(shown)}
        onPick={(v) => onPick(contents.find((c) => String(c.id) === v)!)}
      >
        {contents.map((c) => (
          <option key={c.id} value={c.id}>
            {stamp(c)}
          </option>
        ))}
      </Pick>
      <ol className="-ml-3 max-h-[70vh] overflow-y-auto p-0.5 max-lg:hidden">
        {contents.map((c, i) => {
          const here = c === shown
          return (
            <li key={c.id} className="relative">
              {i < contents.length - 1 && (
                <span aria-hidden="true" className="absolute top-1/2 left-[15px] h-full w-0.5 bg-line-strong" />
              )}
              <button
                type="button"
                aria-current={here || undefined}
                onClick={() => onPick(c)}
                className={cx(
                  'relative flex w-full items-center gap-3 rounded-[10px] py-2 pr-3 pl-2.5 text-left text-[13px] transition-colors hover:bg-raised',
                  here ? 'font-semibold' : 'text-ink-2',
                )}
              >
                <span
                  aria-hidden="true"
                  className={cx(
                    'size-3 shrink-0 rounded-full border-2',
                    here ? 'border-ink bg-ink' : 'border-ink-3 bg-sheet',
                  )}
                />
                {stamp(c)}
              </button>
            </li>
          )
        })}
      </ol>
    </nav>
  )
}

/** A choice that looks like the words it stands for. */
function Pick({
  label,
  value,
  text,
  onPick,
  className,
  children,
}: {
  label: string
  value: string | number
  text: string
  onPick: (value: string) => void
  className?: string
  children: ReactNode
}) {
  return (
    <span
      className={cx(
        'relative inline-flex h-9 items-center gap-2 rounded-[10px] border border-line bg-panel pr-2.5 pl-3.5 shadow-panel transition-colors focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-accent hover:border-line-strong',
        className,
      )}
    >
      <span className="text-ink-2">{label}</span>
      <span className="min-w-0 truncate font-medium tabular-nums">{text}</span>
      <ChevronDown size={14} aria-hidden="true" className="ml-auto shrink-0 text-ink-3" />
      <select
        aria-label={label}
        value={value}
        onChange={(e) => onPick(e.target.value)}
        className="absolute inset-0 size-full cursor-pointer opacity-0"
      >
        {children}
      </select>
    </span>
  )
}

function Against({
  contents,
  newer,
  older,
  onPick,
}: {
  contents: DataContent[]
  newer: DataContent
  older: DataContent | undefined
  onPick: (from: DataContent | undefined) => void
}) {
  const { t } = useI18n()
  const stamp = useStamp(contents)
  return (
    <Pick
      className="max-sm:w-full"
      label={t('data_against')}
      value={older?.id ?? ''}
      text={older ? stamp(older) : t('compare_nothing')}
      onPick={(v) => onPick(contents.find((c) => String(c.id) === v))}
    >
      <option value="">{t('data_alone')}</option>
      {contents
        .filter((c) => c !== newer)
        .map((c) => (
          <option key={c.id} value={c.id}>
            {stamp(c)}
          </option>
        ))}
    </Pick>
  )
}

function Content({
  file,
  contents,
  newer,
  older,
  picker,
}: {
  file: DataFile
  contents: DataContent[]
  newer: DataContent
  older: DataContent | undefined
  picker: ReactNode
}) {
  const { t, error: errorText } = useI18n()
  const stamp = useStamp(contents)
  const engineer = useCan('engineer')
  const readable = newer.is_text && (!older || older.is_text)
  const all = useDataText(newer.id, older?.id, { on: readable })
  // Of a very long text only the beginning comes; its differences may be further down.
  const isCut = !!all.data?.truncated
  const near = useDataText(newer.id, older?.id, { on: isCut && !!older, near: true })
  const view = isCut && older ? near.data : all.data
  const error = all.error ?? near.error
  const sheet = useMemo(() => (view?.type === 'lines' ? sheetOf(view.rows) : undefined), [view])
  const [as, setAs] = useState<'table' | 'lines'>('table')
  const [wish, setWish] = useState<Range>()
  const isTable = !!sheet && as === 'table'
  const length = view?.rows.length ?? 0
  const range = wish ?? (older && length > SHORT ? 'near' : 'full')
  const rows = useMemo((): Row[] => {
    if (!sheet) return []
    return older && range === 'near' ? shortened(sheet.lines) : sheet.lines
  }, [sheet, older, range])
  const lines = useMemo(() => {
    if (view?.type !== 'lines') return undefined
    return older && range === 'near' ? { ...view, rows: nearLines(view.rows) } : view
  }, [view, older, range])
  /** Whether anything could be left out at all. */
  const shortens = useMemo(
    () =>
      !!older &&
      (isTable ? shortened(sheet.lines) : view?.type === 'lines' ? nearLines(view.rows) : []).some(
        (r) => r.kind === 'gap',
      ),
    [older, isTable, sheet, view],
  )
  const calculates = useMemo(() => view?.type === 'lines' && hasFormula(view.rows), [view])
  const changes = useMemo(() => (older && sheet ? told(sheet) : undefined), [older, sheet])
  const count = useMemo(
    () => (older ? changeStarts(isTable ? rows : (lines?.rows ?? [])).filter((x) => x.start !== undefined).length : 0),
    [older, isTable, rows, lines],
  )

  const table = useRef<SheetHandle>(null)
  const text = useRef<HTMLDivElement>(null)
  const [at, setAt] = useState<number>()
  const steps = useSteps(text, `${range}`, count, () => {})
  const step = (by: 1 | -1) => {
    if (!isTable) return steps.step(by)
    const next = at === undefined ? (by > 0 ? 0 : count - 1) : at + by
    if (next < 0 || next >= count) return
    setAt(next)
    table.current?.go(next)
  }
  useEffect(() => {
    if (!count) return
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector('dialog[open]')) return
      if ((e.target as Element).matches('input, select, textarea')) return
      if (e.key === 'n' || e.key === 'p') step(e.key === 'n' ? 1 : -1)
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  })

  const isSame = !!older && !!view && !count
  const title = older ? t('data_between', { a: stamp(older), b: stamp(newer, true) }) : stamp(newer)
  return (
    <section className="min-w-0" aria-label={title}>
      <header className="mb-5 flex flex-col gap-4">
        <div className="flex flex-wrap items-center gap-x-3 gap-y-3">
          <h2 className="mr-auto text-lg font-semibold">{t(older ? 'data_what_changed' : 'data_what_is_in')}</h2>
          {picker}
        </div>
        {changes && <Changes told={changes} most={6} className="max-w-prose" />}
        {isSame && (
          <p className="max-w-prose text-ink-2">{t(older.sha256 === newer.sha256 ? 'data_same' : 'data_same_seen')}</p>
        )}
        {calculates && engineer && <p className="max-w-prose text-[13px] text-ink-2">{t('data_formula')}</p>}
        {view && (sheet || count > 0) && (
          <div className="flex flex-wrap items-center gap-2">
            {sheet && (
              <Segmented
                label={t('data_view')}
                value={as}
                onChange={setAs}
                options={[
                  { value: 'table', label: t('data_table') },
                  { value: 'lines', label: t('data_lines') },
                ]}
              />
            )}
            {shortens && count > 0 && !isCut && (
              <Segmented
                label={t('diff_range')}
                value={range}
                onChange={(to) => {
                  setWish(to)
                  setAt(undefined)
                }}
                options={[
                  { value: 'near', label: t('diff_near') },
                  { value: 'full', label: t('diff_full') },
                ]}
              />
            )}
            {(count > 1 || length > SHORT) && count > 0 && (
              <Steps at={isTable ? at : steps.at} count={count} onStep={step} />
            )}
          </div>
        )}
        {isCut && <p className="max-w-prose text-[13px] text-ink-2">{t(older ? 'data_cut_two' : 'data_cut')}</p>}
      </header>
      {!readable ? (
        <Unread title={t('data_binary')} text={t(older ? 'data_binary_two' : 'data_binary_p')} engineer={engineer}>
          {[older, newer].map(
            (c) => c && <Load key={c.id} content={c} label={older ? stamp(c) : t('data_download')} />,
          )}
        </Unread>
      ) : error instanceof ApiError && error.code === 'data_too_long' ? (
        <Unread title={errorText(error)} text={t('data_too_long_p')} engineer={engineer}>
          <Load content={newer} label={t('data_download')} />
        </Unread>
      ) : error ? (
        <ErrorNote error={error} onRetry={() => (all.error ? all.refetch() : near.refetch())} />
      ) : !view ? (
        <Loading className="px-0 sm:px-0" />
      ) : isTable ? (
        <SheetView
          ref={table}
          sheet={sheet}
          rows={rows}
          compared={!!older}
          label={shownPath(file.path)}
          at={at}
          onExpand={() => {
            setWish('full')
            setAt(undefined)
          }}
        />
      ) : lines?.rows.length ? (
        <div className="overflow-clip rounded-2xl border border-line bg-panel shadow-panel">
          {steps.at !== undefined && <style>{`[data-change="${steps.at}"]::before { content: '' }`}</style>}
          <TextView ref={text} view={{ ...lines, truncated: false }} onExpand={() => setWish('full')} />
        </div>
      ) : (
        <p className="text-ink-2">{t('data_nothing_in')}</p>
      )}
    </section>
  )
}

function Unread({
  title,
  text,
  engineer,
  children,
}: {
  title: string
  text: string
  engineer: boolean
  children: ReactNode
}) {
  const { t } = useI18n()
  return (
    <div className="flex items-start gap-4 border-y border-line py-8">
      <FileX2 size={22} strokeWidth={1.5} aria-hidden="true" className="shrink-0 text-ink-2" />
      <div className="max-w-prose">
        <p className="font-medium">{title}</p>
        <p className="mt-1 text-ink-2">{engineer ? text : t('data_engineer_loads')}</p>
        {engineer && <div className="mt-4 flex flex-wrap gap-2">{children}</div>}
      </div>
    </div>
  )
}

const Load = ({ content, label }: { content: DataContent; label: string }) => (
  <a href={`/api/v1/data-contents/${content.id}/file`} className={buttonLook()}>
    <Download size={15} />
    {label}
  </a>
)
