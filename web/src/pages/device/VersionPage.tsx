import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router'
import { ApiError } from '../../api/client'
import { useCompared, useDevices, useLibrary, useRetry, useStatus, useVersion, useVersions } from '../../api/queries'
import type { TextView } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Empty, ErrorNote, Loading } from '../../ui/base'
import { changeStarts } from '../../ui/diff'
import { PartTree } from './history/PartTree'
import { PartView, type Range } from './history/PartView'
import { comparedItems, type Leaf, leavesOf, storedItems } from './history/parts'
import { beginOf, useSteps } from './history/steps'
import { Pair, Steps, VersionHead } from './history/VersionHead'

/** In the address: show the version alone, although an older one exists. */
const NOTHING = 'yok'

export function VersionPage() {
  const { id = '', version = '' } = useParams()
  const { t, error: errorText } = useI18n()
  const go = useNavigate()
  const retry = useRetry()
  const [params, setParams] = useSearchParams()
  const device = useDevices().data?.find((d) => d.id === id)
  const status = useStatus(id)
  const lib = useLibrary()
  const { data: versions, error: versionsError } = useVersions(id)
  const { data: detail, error } = useVersion(version)
  const v = detail?.version

  const others = useMemo(
    () => versions?.filter((x) => x.stream === v?.stream && x.id !== v?.id) ?? [],
    [versions, v?.stream, v?.id],
  )
  const chosen = params.get('eski')
  const older =
    chosen === NOTHING
      ? undefined
      : (others.find((x) => x.id === chosen) ?? others.find((x) => v && x.number < v.number))
  const compared = useCompared(version, older?.id)
  const leaves = useMemo(() => {
    const items = older ? compared.data && comparedItems(compared.data) : detail && storedItems(detail)
    return items && leavesOf(items)
  }, [older, compared.data, detail])

  const [file, part] = [params.get('dosya'), params.get('metin')]
  const active = useMemo(() => {
    const wishes: ((l: Leaf) => unknown)[] = [
      (l) => l.item.path === file && l.text === part,
      (l) => l.item.path === file,
      // The program itself says more than the list of its blocks.
      (l) => l.text && l.item.logic && l.item.format !== 'json',
      (l) => l.text,
    ]
    for (const wish of wishes) {
      const at = leaves?.findIndex(wish) ?? -1
      if (at >= 0) return at
    }
    return 0
  }, [leaves, file, part])
  const leaf = leaves?.[active]
  const opened = `${version} ${older?.id} ${leaf?.item.path} ${leaf?.text}`

  const [range, setRange] = useState<Range>('near')
  const content = useRef<HTMLDivElement>(null)
  const [view, setView] = useState<TextView>()
  const count = useMemo(
    () => (view && older ? changeStarts(view.rows).filter((x) => x.start !== undefined).length : 0),
    [view, older],
  )

  const patch = (change: Record<string, string | undefined>) => {
    const next = new URLSearchParams(params)
    for (const [k, value] of Object.entries(change)) value === undefined ? next.delete(k) : next.set(k, value)
    setParams(next, { replace: true })
  }
  const open = (index: number) => patch({ dosya: leaves?.[index]?.item.path, metin: leaves?.[index]?.text })
  /** Shows another pair and stays at the same part. */
  const compare = (newId: string, oldId: string | undefined) => {
    const next = new URLSearchParams(params)
    next.set('eski', oldId ?? NOTHING)
    go(`/cihaz/${id}/surum/${newId}?${next}`, { replace: true })
  }

  /** The page goes away until another version is here, and the keyboard returns to where that one was chosen. */
  const picked = useRef(false)
  useEffect(() => {
    if (!v || !picked.current) return
    picked.current = false
    document.querySelector<HTMLElement>('[data-side=newer] :is(button, select)')?.focus({ preventScroll: true })
  }, [v?.id])

  const place = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => beginOf(place.current), [leaf?.item.path, leaf?.text])

  /** Which change to go to once the next text is here. */
  const arriving = useRef<'first' | 'last'>(undefined)
  const steps = useSteps(content, opened, count, (by) => {
    const next = active + by
    if (!leaves?.[next]) return
    arriving.current = by > 0 ? 'first' : 'last'
    open(next)
  })
  // A new text begins at its first change, or at its last when coming from below
  useEffect(() => {
    if (!arriving.current || !count) return
    steps.go(arriving.current === 'first' ? 0 : count - 1)
    arriving.current = undefined
  }, [view])

  useEffect(() => {
    if (!older) return
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector('dialog[open]')) return
      if ((e.target as Element).matches('input, select, textarea')) return
      if (e.key === 'n' || e.key === 'p') steps.step(e.key === 'n' ? 1 : -1)
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  })

  if (!detail || !v || !versions) {
    const failed = error ?? versionsError
    if (!failed) return <Loading />
    return (
      <Empty title={errorText(failed)}>
        {failed instanceof ApiError && failed.status === 404 ? (
          <Link
            to={device ? `/cihaz/${id}?sekme=history` : '/cihazlar'}
            className="inline-flex h-8 items-center text-accent hover:underline"
          >
            {device ? `${device.name} · ${t('tab_history')}` : t('nav_devices')}
          </Link>
        ) : (
          <Button onClick={retry}>{t('retry')}</Button>
        )}
      </Empty>
    )
  }

  return (
    <>
      <VersionHead
        device={device}
        entry={device && lib.byId.get(device.model_id)}
        status={status}
        v={v}
        part={leaf?.name}
      >
        <Pair
          v={v}
          older={older}
          others={others}
          onOlder={(oldId) => compare(v.id, oldId)}
          onNewer={(newId) => {
            picked.current = true
            compare(newId, newId === older?.id ? v.id : older?.id)
          }}
          onSwap={() => older && compare(older.id, v.id)}
        />
        {steps.at !== undefined && <style>{`[data-change="${steps.at}"]::before { content: '' }`}</style>}
        {older && !!leaves?.length && <Steps at={steps.at} count={view && count} onStep={steps.step} />}
      </VersionHead>
      <div className="grid grid-cols-1 items-start gap-x-8 gap-y-6 px-5 py-6 sm:px-8 lg:grid-cols-[280px_minmax(0,1fr)]">
        {compared.error ? (
          <div className="lg:col-span-2">
            <ErrorNote error={compared.error} onRetry={retry} />
          </div>
        ) : !leaves ? (
          <Loading className="px-0 sm:px-0 lg:col-span-2" />
        ) : !leaf ? (
          <div className="lg:col-span-2">
            <Empty title={t(older ? 'compare_equal' : 'v_no_files')} />
          </div>
        ) : (
          <>
            <PartTree leaves={leaves} active={active} version={v.id} older={older?.id} onPick={open} />
            <div ref={place} className="min-w-0">
              <PartView
                key={opened}
                leaf={leaf}
                version={v.id}
                older={older?.id}
                range={range}
                onRange={setRange}
                content={content}
                onShown={setView}
              />
            </div>
          </>
        )}
      </div>
    </>
  )
}
