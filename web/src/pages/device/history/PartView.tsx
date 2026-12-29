import { Download, FileX2 } from 'lucide-react'
import { type ReactNode, type RefObject, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useCan, useFormats, useVersionText } from '../../../api/queries'
import type { RungRow, TextView as View } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, ErrorNote, Loading, Segmented } from '../../../ui/base'
import { pageOf } from '../../../ui/near'
import { TextView } from '../../../ui/TextView'
import { ChangeMap } from './ChangeMap'
import type { Leaf } from './parts'
import { TagFinder } from './TagFinder'
import { fileSize } from './words'

export type Range = 'near' | 'full'

interface PartProps {
  leaf: Leaf
  version: string
  older?: string
  range: Range
  onRange: (range: Range) => void
  content: RefObject<HTMLDivElement | null>
  /** Tells what is on the page and can be stepped through. */
  onShown: (view: View | undefined) => void
}

/** One part of a version: what happened to it, and its text or its rungs. */
export function PartView(props: PartProps) {
  const { t } = useI18n()
  const { leaf, version, onShown } = props
  useEffect(() => {
    if (!leaf.text) onShown(undefined)
  }, [leaf.text, onShown])
  if (leaf.text) return <TextPart {...props} text={leaf.text} />
  return (
    <section className="min-w-0">
      <PartHead leaf={leaf} version={version} />
      <div className="flex items-start gap-4 border-y border-line py-8 text-ink-2">
        <FileX2 size={22} strokeWidth={1.5} className="shrink-0" />
        <p className="max-w-prose">{t(leaf.item.logic === false ? 'text_same' : 'text_none')}</p>
      </div>
    </section>
  )
}

function TextPart({ leaf, text, version, older, range, onRange, content, onShown }: PartProps & { text: string }) {
  const { t } = useI18n()
  const { item } = leaf
  const [tag, setTag] = useState<string>()
  const { data, error, refetch } = useVersionText(version, {
    file: item.path,
    path: text,
    older,
    full: range === 'full',
  })
  // The short form stays until the whole text is here, so that the page keeps its place.
  const last = useRef<View>(undefined)
  if (data) last.current = data
  const view = data ?? last.current
  /** The change that was on the screen when more or less of the text was asked for. */
  const anchor = useRef<{ change: string | undefined; top: number }>(undefined)
  const all = () => [...(content.current?.querySelectorAll<HTMLElement>('[data-change]') ?? [])]

  useLayoutEffect(() => {
    const kept = anchor.current
    const el = kept && all().find((x) => x.dataset.change === kept.change)
    if (!el || !data) return
    pageOf(el)?.scrollBy({ top: el.getBoundingClientRect().top - kept.top, behavior: 'instant' })
    anchor.current = undefined
  }, [data])
  useEffect(() => onShown(view), [view, onShown])

  const show = (to: Range, change?: number) => {
    const marks = all()
    const near =
      (change === undefined ? marks.find((x) => x.getBoundingClientRect().bottom > 0) : marks[change]) ?? marks.at(-1)
    if (near) anchor.current = { change: near.dataset.change, top: near.getBoundingClientRect().top }
    onRange(to)
  }
  const drawn = useMemo(() => [view, tag], [view, tag])

  return (
    <section className="min-w-0">
      <PartHead leaf={leaf} version={version}>
        {view?.type === 'ladder' && (
          <TagFinder rows={view.rows as RungRow[]} tag={tag} onTag={setTag} content={content} />
        )}
        {older && (
          <Segmented
            label={t('diff_range')}
            value={range}
            onChange={(to) => show(to)}
            options={[
              { value: 'near', label: t('diff_near') },
              { value: 'full', label: t('diff_full') },
            ]}
          />
        )}
      </PartHead>
      {error ? (
        <ErrorNote error={error} onRetry={() => refetch()} />
      ) : !view ? (
        <Loading className="px-0 sm:px-0" />
      ) : (
        <div className="flex overflow-clip rounded-2xl border border-line bg-panel shadow-panel">
          <div className="min-w-0 flex-1">
            <TextView
              ref={content}
              view={view}
              onExpand={(before) => show('full', before)}
              logix={item.format === 'l5x' || item.format === 'l5k'}
              tag={tag}
              onTag={setTag}
            />
          </div>
          {(older || tag) && <ChangeMap content={content} of={drawn} />}
        </div>
      )}
    </section>
  )
}

/** Name of the part, what is known about its change, and the tools for it. */
function PartHead({ leaf, version, children }: { leaf: Leaf; version: string; children?: ReactNode }) {
  const { t, locale } = useI18n()
  const { item, folder, name } = leaf
  const engineer = useCan('engineer')
  const formats = useFormats().data
  const verdict =
    item.kind !== 'changed'
      ? item.kind && t(`kind_${item.kind}`)
      : item.logic === true
        ? t('logic_changed')
        : item.logic === false
          ? t('logic_same')
          : t('logic_unknown')
  const sizes = [item.oldSize, item.size].filter((s) => s != null).map((s) => fileSize(s, locale))
  const facts = [
    item.texts.length > 1 ? item.path : '',
    item.format === 'unknown' ? '' : (formats?.[item.format] ?? item.format),
    [...new Set(sizes)].join(' → '),
    item.protected ? t('partly_protected') : '',
  ].filter(Boolean)
  return (
    <header className="mb-3 flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
      <div className="min-w-0">
        <h2 className="text-lg font-semibold wrap-anywhere">
          {folder && <span className="font-normal text-ink-3">{folder.replaceAll('/', ' / ')} / </span>}
          {name}
        </h2>
        <p className="flex flex-wrap gap-x-4 text-[13px] text-ink-2">
          {verdict && <span className={cx('font-medium', item.logic && 'text-ink')}>{verdict}</span>}
          {facts.map((x) => (
            <span key={x} className="wrap-anywhere tabular-nums">
              {x}
            </span>
          ))}
        </p>
      </div>
      <div className="flex max-w-full flex-wrap items-center gap-2">
        {children}
        {engineer && item.kind !== 'removed' && (
          <a
            href={`/api/v1/versions/${version}/file?${new URLSearchParams({ path: item.path })}`}
            className="inline-grid size-9 place-items-center rounded-[10px] text-ink-2 transition-colors hover:bg-ink/6 hover:text-ink"
            aria-label={t('download_file', { name: item.path })}
            title={t('download_file', { name: item.path })}
          >
            <Download size={16} />
          </a>
        )}
      </div>
    </header>
  )
}
