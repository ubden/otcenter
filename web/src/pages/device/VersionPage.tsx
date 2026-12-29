import { BadgeCheck, Download, FileCode2, Pencil } from 'lucide-react'
import { useMemo, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { api } from '../../api/client'
import {
  useCan,
  useChange,
  useCompared,
  useDevices,
  useFormats,
  useVersion,
  useVersions,
  useVersionText,
} from '../../api/queries'
import type { ChangeKind, Version } from '../../api/types'
import { useI18n } from '../../i18n'
import { matches } from '../../text'
import { Button, cx, Empty, ErrorNote, Field, Input, Modal, Panel, Segmented, Select } from '../../ui/base'
import { TextView } from '../../ui/TextView'
import { fileSize, useAuthor } from './HistoryTab'

const LINK =
  'inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md border border-line-strong bg-panel px-3.5 font-medium whitespace-nowrap hover:bg-raised'

/** A file with its texts, whether it is compared or only shown. */
interface Item {
  path: string
  format: string
  kind?: ChangeKind
  logic?: boolean | null
  protected: boolean
  size: number | null
  oldSize?: number | null
  texts: { path: string; kind?: ChangeKind }[]
}

export function VersionPage() {
  const { id = '', version = '' } = useParams()
  const { t, when } = useI18n()
  const [params, setParams] = useSearchParams()
  const device = useDevices().data?.find((d) => d.id === id)
  const versions = useVersions(id).data
  const { data: detail, error } = useVersion(version)
  const engineer = useCan('engineer')
  const author = useAuthor()
  const [noting, setNoting] = useState(false)
  const v = detail?.version

  const others = useMemo(
    () => versions?.filter((x) => x.stream === v?.stream && x.id !== v?.id) ?? [],
    [versions, v?.stream, v?.id],
  )
  const previous = others.find((x) => v && x.number < v.number)
  const chosen = params.get('eski')
  const older = chosen === 'yok' ? undefined : (others.find((x) => x.id === chosen) ?? previous)
  const compared = useCompared(version, older?.id)

  const items = useMemo<Item[] | undefined>(() => {
    if (older) return compared.data?.map((f) => ({ ...f, size: f.new_size, oldSize: f.old_size, texts: f.texts }))
    return detail?.files.map((f) => ({
      ...f,
      texts: detail.texts.filter((x) => x.file === f.path).map((x) => ({ path: x.path })),
    }))
  }, [older, compared.data, detail])

  const patch = (change: Record<string, string | undefined>) => {
    const next = new URLSearchParams(params)
    for (const [k, value] of Object.entries(change)) value === undefined ? next.delete(k) : next.set(k, value)
    setParams(next, { replace: true })
  }
  const approve = useChange((on: boolean) => api<Version>('PATCH', `/versions/${version}`, { approved: on }), 'version')

  if (error) return <Empty title={t('err_not_found')} />
  if (!detail || !v || !versions) return <p className="p-6 text-ink-3">{t('loading')}</p>

  const file = items?.find((f) => f.path === params.get('dosya')) ?? items?.find((f) => f.texts.length) ?? items?.[0]
  const text = file?.texts.find((x) => x.path === params.get('metin')) ?? file?.texts[0]
  const facts = [v.identity?.order_code, v.identity?.firmware, v.identity?.serial].filter(Boolean)

  return (
    <div className="flex min-h-full flex-col">
      <header className="flex flex-wrap items-start gap-x-6 gap-y-3 border-b border-line bg-panel px-5 py-4">
        <div className="min-w-0 flex-1 basis-80">
          <p className="text-[13px] text-ink-3">
            <Link to={`/cihaz/${id}?sekme=history`} className="hover:underline">
              {device?.name}
            </Link>
          </p>
          <h1 className="flex flex-wrap items-center gap-x-3 text-xl font-semibold tracking-tight">
            {t('version_n', { n: v.number })}
            {v.approved_by && (
              <span className="inline-flex items-center gap-1 text-sm font-medium text-ok">
                <BadgeCheck size={16} />
                {t('approved_by', { who: v.approved_by })}
              </span>
            )}
          </h1>
          <p className="text-ink-2">
            {t(`why_${v.reason}`)} · {when(v.at)} · {author(v)}
          </p>
          {facts.length > 0 && <p className="text-[13px] text-ink-3">{facts.join(' · ')}</p>}
          <p className="mt-1 max-w-prose break-words">
            {v.note}
            {engineer && (
              <Button small variant="quiet" className={v.note ? 'ml-1' : '-ml-2'} onClick={() => setNoting(true)}>
                <Pencil size={13} />
                {t(v.note ? 'edit' : 'add_note')}
              </Button>
            )}
          </p>
        </div>
        {engineer && (
          <div className="flex flex-wrap gap-2">
            <Button busy={approve.isPending} title={t('approve_hint')} onClick={() => approve.mutate(!v.approved_by)}>
              <BadgeCheck size={16} />
              {t(v.approved_by ? 'approve_undo' : 'approve')}
            </Button>
            <a href={`/api/v1/versions/${v.id}/zip`} className={LINK}>
              <Download size={16} />
              {t('download_all')}
            </a>
          </div>
        )}
        {approve.error && <ErrorNote error={approve.error} />}
        {(v.missing.length > 0 || !v.restorable) && <Limits v={v} />}
      </header>

      <div className="flex flex-wrap items-center gap-3 px-5 py-3">
        <div className="flex max-w-full items-center gap-2">
          <span className="text-ink-2">{t('compare_with')}</span>
          <Select
            aria-label={t('compare_with')}
            className="w-72 min-w-0 shrink"
            value={older?.id ?? 'yok'}
            onChange={(e) => patch({ eski: e.target.value, dosya: undefined, metin: undefined })}
          >
            <option value="yok">{t('compare_none')}</option>
            {others.map((x) => (
              <option key={x.id} value={x.id}>
                v{x.number} · {when(x.at)}
              </option>
            ))}
          </Select>
        </div>
        {items && (
          <span className="text-ink-2">
            {older ? t('v_changed_n', { n: items.length }) : t('v_first', { n: items.length })}
          </span>
        )}
      </div>

      <div className="grid flex-1 content-start items-start gap-4 px-5 pb-6 lg:grid-cols-[320px_1fr]">
        {compared.error ? (
          <ErrorNote error={compared.error} />
        ) : !items ? (
          <p className="text-ink-3">{t('loading')}</p>
        ) : !items.length ? (
          <Panel className="lg:col-span-2">
            <Empty title={t('compare_equal')} />
          </Panel>
        ) : (
          <>
            <Tree
              items={items}
              file={file?.path}
              text={text?.path}
              onPick={(dosya, metin) => patch({ dosya, metin })}
            />
            {file && (
              <Content
                key={`${file.path} ${text?.path}`}
                version={v}
                older={older}
                item={file}
                text={text?.path}
                download={engineer && file.kind !== 'removed'}
              />
            )}
          </>
        )}
      </div>
      {noting && <NoteForm v={v} onClose={() => setNoting(false)} />}
    </div>
  )
}

/** What nobody should assume about this version. */
function Limits({ v }: { v: Version }) {
  const { t, text } = useI18n()
  return (
    <div className="w-full rounded-md bg-raised px-3 py-2 text-[13px] text-ink-2">
      {!v.restorable && <p>{t('not_restorable')}</p>}
      {v.missing.length > 0 && (
        <p>
          {t('version_missing')} {v.missing.map((m) => text(m)).join(' ')}
        </p>
      )}
    </div>
  )
}

const KIND: Record<ChangeKind, [string, string]> = {
  added: ['+', 'text-add'],
  removed: ['−', 'text-del'],
  changed: ['~', 'text-ink-2'],
}

const Sign = ({ kind }: { kind?: ChangeKind }) => {
  const { t } = useI18n()
  if (!kind) return null
  return (
    <span
      className={cx('w-3 shrink-0 text-center font-mono font-medium', KIND[kind][1])}
      role="img"
      aria-label={t(`kind_${kind}`)}
      title={t(`kind_${kind}`)}
    >
      {KIND[kind][0]}
    </span>
  )
}

function Tree({
  items,
  file,
  text,
  onPick,
}: {
  items: Item[]
  file?: string
  text?: string
  onPick: (file: string, text?: string) => void
}) {
  const { t } = useI18n()
  const [q, setQ] = useState('')
  const total = items.reduce((n, f) => n + 1 + f.texts.length, 0)
  const list = q
    ? items
        .map((f) => (matches(q, f.path) ? f : { ...f, texts: f.texts.filter((x) => matches(q, x.path)) }))
        .filter((f) => f.texts.length || matches(q, f.path))
    : items
  return (
    <Panel className="lg:sticky lg:top-4">
      {total > 12 && (
        <div className="border-b border-line p-2">
          <Input
            type="search"
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder={t('search')}
            aria-label={t('search')}
          />
        </div>
      )}
      <ul className="max-h-[70dvh] overflow-y-auto py-1 max-lg:max-h-64">
        {list.map((f) => (
          <li key={f.path}>
            <Pick active={f.path === file && !text} kind={f.kind} onClick={() => onPick(f.path)}>
              <span className="font-medium break-all">{f.path}</span>
            </Pick>
            {f.texts.length > 0 && !(f.texts.length === 1 && f.path === f.texts[0]!.path) && (
              <ul>
                {f.texts.map((x) => (
                  <li key={x.path}>
                    <Pick
                      inner
                      active={f.path === file && x.path === text}
                      kind={x.kind}
                      onClick={() => onPick(f.path, x.path)}
                    >
                      <span className="break-all">{x.path}</span>
                    </Pick>
                  </li>
                ))}
              </ul>
            )}
          </li>
        ))}
        {!list.length && <li className="px-3 py-2 text-ink-2">{t('search_empty', { q })}</li>}
      </ul>
    </Panel>
  )
}

function Pick({
  active,
  inner,
  kind,
  onClick,
  children,
}: {
  active: boolean
  inner?: boolean
  kind?: ChangeKind
  onClick: () => void
  children: React.ReactNode
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active || undefined}
      className={cx(
        'flex w-full gap-2 py-1 pr-3 text-left text-[13px]',
        inner ? 'pl-8' : 'pl-3',
        active ? 'bg-accent-soft' : 'hover:bg-raised',
      )}
    >
      <Sign kind={kind} />
      <span className="min-w-0">{children}</span>
    </button>
  )
}

function Content({
  version,
  older,
  item,
  text,
  download,
}: {
  version: Version
  older?: Version
  item: Item
  text?: string
  download: boolean
}) {
  const { t, locale } = useI18n()
  const [full, setFull] = useState(false)
  const formats = useFormats().data
  const verdict =
    item.kind !== 'changed'
      ? item.kind && t(`kind_${item.kind}`)
      : item.logic === true
        ? t('logic_changed')
        : item.logic === false
          ? t('logic_same')
          : t('logic_unknown')
  const sizes = [item.oldSize, item.size]
    .filter((s) => s != null)
    .map((s) => fileSize(s, locale))
    .filter((s, i, all) => all.indexOf(s) === i)
  return (
    <Panel
      className="min-w-0"
      title={<span className="font-normal break-all">{text && text !== item.path ? text : item.path}</span>}
      actions={
        <span className="flex shrink-0 items-center gap-2">
          {text && older && (
            <Segmented
              label={t('diff_range')}
              value={full ? 'full' : 'near'}
              onChange={(x) => setFull(x === 'full')}
              options={[
                { value: 'near', label: t('diff_near') },
                { value: 'full', label: t('diff_full') },
              ]}
            />
          )}
          {download && (
            <a
              href={`/api/v1/versions/${version.id}/file?${new URLSearchParams({ path: item.path })}`}
              className="inline-grid size-8 place-items-center rounded-md text-ink-2 hover:bg-raised hover:text-ink"
              aria-label={t('download_file', { name: item.path })}
              title={t('download_file', { name: item.path })}
            >
              <Download size={16} />
            </a>
          )}
        </span>
      }
    >
      <p className="flex flex-wrap gap-x-4 border-b border-line px-4 py-2 text-[13px] text-ink-2">
        {verdict && <span className="font-medium text-ink">{verdict}</span>}
        {text !== item.path && text && <span className="break-all">{item.path}</span>}
        {item.format !== 'unknown' && <span>{formats?.[item.format] ?? item.format}</span>}
        <span className="tabular-nums">{sizes.join(' → ')}</span>
        {item.protected && <span>{t('partly_protected')}</span>}
      </p>
      {text ? (
        <Shown
          version={version.id}
          older={older?.id}
          file={item.path}
          path={text}
          full={full}
          onExpand={() => setFull(true)}
        />
      ) : (
        <div className="flex flex-col items-center gap-3 px-6 py-10 text-center text-ink-2">
          <FileCode2 size={26} strokeWidth={1.4} />
          <p className="max-w-prose">{t(item.logic === false ? 'text_same' : 'text_none')}</p>
        </div>
      )}
    </Panel>
  )
}

function Shown(props: {
  version: string
  older?: string
  file: string
  path: string
  full: boolean
  onExpand: () => void
}) {
  const { t } = useI18n()
  const { data, error } = useVersionText(props.version, props)
  if (error)
    return (
      <div className="p-4">
        <ErrorNote error={error} />
      </div>
    )
  return data ? <TextView view={data} onExpand={props.onExpand} /> : <p className="p-4 text-ink-3">{t('loading')}</p>
}

function NoteForm({ v, onClose }: { v: Version; onClose: () => void }) {
  const { t } = useI18n()
  const [note, setNote] = useState(v.note)
  const save = useChange(() => api('PATCH', `/versions/${v.id}`, { note }), 'version', 'versions')
  return (
    <Modal
      title={t('note')}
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
