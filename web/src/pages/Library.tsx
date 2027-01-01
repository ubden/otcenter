import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useLocation, useNavigate } from 'react-router'
import { type Entry, useCan, useDrivers, useLibrary, useRetry } from '../api/queries'
import type { DeviceClass } from '../api/types'
import { hasDetails } from '../drawings'
import { useI18n } from '../i18n'
import { FACES, type Face } from '../technical/types'
import { useAddress, useTypedText } from '../ui/address'
import { Loading } from '../ui/base'
import { Failed } from '../ui/Failed'
import { StageLoading, StageSurface } from '../ui/stage'
import { DeviceForm } from './device/DeviceForm'
import { Relatives } from './library/Browser'
import { Differences, Lineup, MOST } from './library/Compare'
import { Dock } from './library/Dock'
import { KindChips, NothingFound, SearchRow, VendorChips } from './library/Filters'
import { calm, useFlow } from './library/flow'
import { Inspector } from './library/inspect/Inspector'
import { ModelDetails } from './library/ModelDetails'
import { Ruler } from './library/Ruler'
import { Shelves } from './library/Shelves'
import { Showcase } from './library/Showcase'
import { type Filter, NO_FILTER, nearest, type SizeId, sift } from './library/search'
import { Welcome } from './library/Welcome'

export { LibraryBrowser } from './library/Browser'
export { ModelDetails } from './library/ModelDetails'

/** Stands for the page of a device, from which the close look can be opened too. */
const AWAY = 'away'
/** For a link that leads to the close look of a model and, once it is closed, back again. */
export const closeLook = (model: string) => ({
  to: `/kutuphane?model=${encodeURIComponent(model)}&incele=front`,
  state: { opened: AWAY },
})

/** Where the drawing of a model stands before it flows to its new place. */
type Place = 'shelf' | 'stage'

export function LibraryPage() {
  const { ready, error } = useLibrary()
  // Without the drivers a model seems to be able to do less than it can.
  const asking = useDrivers().isPending
  const retry = useRetry()
  if (ready && !asking) return <Showroom />
  return error ? (
    <Failed error={error} onRetry={retry} />
  ) : (
    <>
      <StageLoading className="min-h-[540px]" />
      <Loading />
    </>
  )
}

function Showroom() {
  const { t } = useI18n()
  const lib = useLibrary()
  const engineer = useCan('engineer')
  const [params, change] = useAddress()
  const navigate = useNavigate()
  /** The page from which the close look was opened. */
  const { opened } = (useLocation().state ?? {}) as { opened?: string }
  const [q, setQ] = useTypedText('ara')
  const [adding, setAdding] = useState<Entry>()
  const [details, setDetails] = useState(false)
  const [scale, setScale] = useState(0.72)
  const [moving, flow] = useFlow<{ id: string; from: Place }>()
  const stage = useRef<HTMLElement>(null)
  const tools = useRef<HTMLDivElement>(null)
  const shelves = useRef<HTMLDivElement>(null)
  const top = useRef<HTMLDivElement>(null)
  const inView = useInView(top)

  const entry = lib.byId.get(params.get('model') ?? '')
  const compared = (params.get('kiyas') ?? '')
    .split(',')
    .flatMap((id) => lib.byId.get(id) ?? [])
    .slice(0, MOST)
  const comparing = compared.length > 0
  /** The side of the device that is looked at closely, on the whole page. */
  const face =
    entry && !comparing && hasDetails(entry.model) ? FACES.find((f) => f === params.get('incele')) : undefined
  const [vendor, kind, size] = [params.get('marka') ?? '', params.get('tur') ?? '', params.get('ekran') ?? '']
  const filter = useMemo<Filter>(
    () => ({ q, vendor, kind: kind as DeviceClass | '', size: size as SizeId | '' }),
    [q, vendor, kind, size],
  )
  const found = useMemo(() => sift(lib.entries, filter), [lib, filter])

  const filterBy = (c: Partial<Filter>) => {
    if (c.q !== undefined) setQ(c.q)
    change({
      ...(c.vendor === undefined ? {} : { marka: c.vendor }),
      ...(c.kind === undefined ? {} : { tur: c.kind }),
      ...(c.size === undefined ? {} : { ekran: c.size }),
      ...(c.q === '' ? { ara: '' } : {}),
    })
    // The first shelf of the new choice, not the middle of it.
    const el = tools.current
    const page = el?.closest('main')
    if (el && page && page.scrollTop > el.offsetTop) page.scrollTop = el.offsetTop
  }

  /** The browser carries the drawing of `id` to its new place once the address has changed. */
  const arrival = useRef<{ model: string; shelvesAt?: number; done: () => void }>(undefined)
  const shown = [params.get('model') ?? '', params.get('kiyas') ?? '', params.get('incele') ?? ''].join('|')
  useLayoutEffect(() => {
    if (arrival.current?.model !== shown) return
    const { shelvesAt, done } = arrival.current
    arrival.current = undefined
    // Before the next picture, but after the drawing on the stage has got the row of its lamps.
    queueMicrotask(() => {
      // The stage grows with what stands on it. A shelf somebody just touched stays where it is.
      const el = shelves.current
      const page = el?.closest('main')
      if (page && shelvesAt !== undefined) page.scrollTop += el!.getBoundingClientRect().top - shelvesAt
      done()
    })
  })
  const glide = (to: { model?: string; kiyas?: string; incele?: Face | '' }, id?: string, from: Place = 'stage') => {
    const now = {
      model: params.get('model') ?? '',
      kiyas: params.get('kiyas') ?? '',
      incele: params.get('incele') ?? '',
    }
    const next = { ...now, ...to }
    const model = `${next.model}|${next.kiyas}|${next.incele}`
    if (model === shown) return
    chosenHere.current = next.model
    // Looking around in the library is one step back in the browser, not fifty. The close look is one of its own.
    const isOpening = !!next.incele && !now.incele
    const options = {
      replace: !!shown.replaceAll('|', '') && !isOpening,
      state: next.incele ? { opened: isOpening ? shown : opened } : undefined,
    }
    flow(
      id ? { id, from } : undefined,
      () =>
        new Promise<void>((done) => {
          const shelvesAt = from === 'shelf' ? shelves.current?.getBoundingClientRect().top : undefined
          arrival.current = { model, shelvesAt, done }
          // It ends where it began, so that one step back in the browser is not the same page again.
          if (now.incele && opened === model) navigate(-1)
          else change(next, options)
        }),
    )
  }

  const raise = () => {
    stage.current?.scrollIntoView({ behavior: calm() ? 'auto' : 'smooth', block: 'start' })
    // The bar with its button goes away as soon as the stage is in view.
    front.current?.focus({ preventScroll: true })
  }
  // A model that was chosen elsewhere, such as in the search, is shown on the stage.
  const chosenHere = useRef('')
  const wanted = params.get('model') ?? ''
  useEffect(() => {
    if (wanted && wanted !== chosenHere.current) stage.current?.closest('main')?.scrollTo({ top: 0 })
    chosenHere.current = wanted
  }, [wanted])

  // One element at a time may carry the name: the shelf until the address has changed, then the stage.
  const arrived = comparing ? compared.some((c) => c.model.id === moving?.id) : entry?.model.id === moving?.id
  const onShelf = moving?.from === 'shelf' && !arrived ? moving.id : undefined
  const onStage = moving?.from === 'stage' || arrived ? moving?.id : undefined

  const pick = (e: Entry, from: Place = 'shelf') => {
    const { id } = e.model
    if (!comparing) return id === entry?.model.id ? raise() : glide({ model: id }, id, from)
    const ids = compared.map((c) => c.model.id)
    if (ids.includes(id)) glide({ kiyas: ids.filter((x) => x !== id).join() })
    else if (ids.length < MOST) glide({ kiyas: [...ids, id].join() }, id, from)
    else setFull(true)
  }
  /** One model more than fit was chosen; said for a moment. */
  const [full, setFull] = useState(false)
  useEffect(() => {
    if (!full) return
    const end = setTimeout(() => setFull(false), 4000)
    return () => clearTimeout(end)
  }, [full])
  // Always the same function, so that a choice does not draw every shelf again.
  const latest = useRef(pick)
  useLayoutEffect(() => {
    latest.current = pick
  })
  const pickFromShelf = useCallback((e: Entry) => latest.current(e), [])
  const compare = () => entry && glide({ kiyas: entry.model.id }, entry.model.id)
  const family = entry?.family.models ?? []
  const at = family.findIndex((m) => m.id === entry?.model.id)
  const toFamily = (id: string) => {
    if (!found.families.some((f) => f[0]?.family.id === id)) filterBy(NO_FILTER)
    requestAnimationFrame(() =>
      requestAnimationFrame(() =>
        document
          .querySelector(`[data-family="${CSS.escape(id)}"]`)
          ?.scrollIntoView({ behavior: calm() ? 'auto' : 'smooth', block: 'start' }),
      ),
    )
  }

  // The button that was used is gone together with what stood on the stage before.
  const front = useRef<HTMLDivElement>(null)
  const scene = face ? 'look' : comparing ? 'comparison' : entry ? 'model' : 'welcome'
  const before = useRef(scene)
  useEffect(() => {
    if (before.current === scene) return
    before.current = scene
    if (document.activeElement === document.body) front.current?.focus({ preventScroll: true })
  }, [scene])

  // What stands under the close look keeps its place meanwhile.
  const left = useRef(0)
  const close = !!face
  useLayoutEffect(() => {
    stage.current?.closest('main')?.scrollTo({ top: close ? 0 : left.current, behavior: 'instant' })
  }, [close])
  const look = () => {
    left.current = stage.current?.closest('main')?.scrollTop ?? 0
    if (entry) glide({ incele: 'front' }, entry.model.id)
  }
  /** There is no other model in the family to go to. */
  const alone = family.length < 2
  const step = (by: number) => glide({ model: family[(at + by + family.length) % family.length]!.id })

  const filters = { filter, onChange: filterBy, found }
  const add = engineer && entry ? () => setAdding(entry) : undefined
  return (
    <>
      {entry && face && (
        <Inspector
          entry={entry}
          face={face}
          place={`${at + 1} / ${family.length}`}
          moving={onStage === entry.model.id}
          onFace={(to) => change({ incele: to }, { replace: true, state: { opened } })}
          onStep={alone ? undefined : step}
          onClose={() => (opened === AWAY ? navigate(-1) : glide({ incele: '' }, entry.model.id))}
        />
      )}
      <div hidden={close}>
        <StageSurface ref={stage} morph={!close}>
          <div ref={top} aria-hidden="true" className="pointer-events-none absolute inset-x-0 top-0 h-110 max-h-full" />
          <div
            ref={front}
            tabIndex={-1}
            className="relative z-2 flex flex-col px-5 pt-7 pb-8 outline-none sm:min-h-[540px] sm:px-8 sm:pt-9"
          >
            {comparing ? (
              <Lineup
                list={compared}
                full={full}
                moving={inView ? onStage : undefined}
                onRemove={pick}
                onOpen={(e) => glide({ model: e.model.id, kiyas: '' }, e.model.id)}
                onClose={() => glide({ kiyas: '' })}
              />
            ) : entry ? (
              <Showcase
                entry={entry}
                place={`${at + 1} / ${family.length}`}
                moving={inView && !close && onStage === entry.model.id}
                details={details}
                onAdd={add}
                onCompare={compare}
                onDetails={() => setDetails(!details)}
                onStep={alone ? undefined : step}
                onLook={hasDetails(entry.model) ? look : undefined}
                onVendor={() => {
                  filterBy({ ...NO_FILTER, vendor: entry.vendor.id })
                  tools.current?.scrollIntoView({ behavior: calm() ? 'auto' : 'smooth' })
                }}
                onFamily={() => toFamily(entry.family.id)}
                onClose={() => glide({ model: '' }, entry.model.id)}
              />
            ) : (
              <Welcome moving={onStage} onPick={(e) => pick(e, 'stage')} />
            )}
          </div>
        </StageSurface>
        {comparing && compared.length > 1 && (
          <div className="px-5 pb-12 sm:px-8">
            <Differences list={compared} />
          </div>
        )}
        {!comparing && entry && details && (
          <div className="px-5 py-10 sm:px-8">
            <ModelDetails entry={entry} />
          </div>
        )}

        <div ref={tools} className="sticky top-0 z-10 border-b border-line bg-sheet px-5 py-3 sm:px-8">
          <SearchRow {...filters} />
        </div>
        {found.total > 0 && (
          <div className="flex flex-col gap-3 px-5 pt-5 pb-10 sm:px-8">
            <VendorChips {...filters} />
            <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-4">
              <KindChips {...filters} />
              <Ruler scale={scale} onChange={setScale} />
            </div>
          </div>
        )}
        <div ref={shelves}>
          <Shelves
            families={found.families}
            scale={scale}
            marked={comparing ? compared.map((e) => e.model.id) : entry ? [entry.model.id] : []}
            many={comparing}
            moving={onShelf}
            codes={/\d/.test(q)}
            onPick={pickFromShelf}
          />
        </div>
        {!found.total && (
          <NothingFound onChange={filterBy}>
            <Relatives entries={nearest(lib.entries, q)} onPick={pick} />
          </NothingFound>
        )}
        <Dock
          list={comparing ? compared : entry ? [entry] : []}
          comparing={comparing}
          full={full}
          open={!inView && (comparing || !!entry)}
          moving={inView ? undefined : onStage}
          onRaise={raise}
          onCompare={compare}
          onAdd={add}
        />
        <p role="status" className="sr-only">
          {full ? t('compare_full') : comparing ? t('compare_n', { n: compared.length }) : entry?.model.name}
        </p>
        {adding && <DeviceForm entry={adding} onClose={() => setAdding(undefined)} />}
      </div>
    </>
  )
}

/** Whether enough of `ref` is in sight to follow what happens there. */
function useInView(ref: React.RefObject<HTMLElement | null>) {
  const [inView, setInView] = useState(true)
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const seen = new IntersectionObserver(([e]) => setInView(!!e?.isIntersecting), {
      root: el.closest('main'),
      rootMargin: '-96px 0px 0px 0px',
    })
    seen.observe(el)
    return () => seen.disconnect()
  }, [ref])
  return inView
}
