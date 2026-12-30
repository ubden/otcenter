import {
  type NodeChangeset,
  ReactFlow,
  ReactFlowProvider,
  SelectionMode,
  useReactFlow,
  ViewportPortal,
} from '@xyflow/react'
import { type DragEvent, useEffect, useRef, useState } from 'react'
import { useNavigate, useSearchParams } from 'react-router'
import { type Entry, useCan, useLibrary } from '../../api/queries'
import type { Area, Placement } from '../../api/types'
import { useI18n } from '../../i18n'
import { ErrorNote } from '../../ui/base'
import { DeviceForm } from '../device/DeviceForm'
import { Carry, type Load } from './Carry'
import { lastView, usePlanCamera, WAY } from './camera'
import { Dock, type Shelf } from './Dock'
import { Invitation } from './Invitation'
import { isDevice, nodeTypes, type PlanNode, sizeOf } from './PlanNodes'
import { usePlacing } from './placing'
import { boundsOf, type Direction, distance, type Guide, lineUp, neighbour, type Rect, snap } from './plan'
import { SideView } from './SideView'
import { Moved, PlanMap, Selected, Troubles, ZoomBar } from './tools'
import { usePlanNodes } from './useNodes'
import { usePlanKeys } from './usePlanKeys'
import { useStable } from './useStable'

/** Pixels at which a line of another device pulls. */
const REACH = 5
/** Only this many of the nearest devices pull; on a full plan something would always line up. */
const NEAREST = 8
/** One step with an arrow key, in millimetres. */
const STEP = 10
/** Devices in trouble: with more of them their glows get small. */
const MANY_TROUBLES = 12

interface Props {
  area: Area
  areas: Area[]
  /** Width of the plan image, in millimetres; while its size is being set not yet that of the area. */
  planWidth: number | null
  onPlanFile: (f: File) => void
}

export function Layout(props: Props) {
  return (
    <ReactFlowProvider>
      <Canvas {...props} />
    </ReactFlowProvider>
  )
}

function Canvas({ area, areas, planWidth, onPlanFile }: Props) {
  const { t } = useI18n()
  const go = useNavigate()
  const flow = useReactFlow<PlanNode>()
  const canvas = useRef<HTMLDivElement>(null)
  const engineer = useCan('engineer')
  const lib = useLibrary()
  const [params, setParams] = useSearchParams()
  const { placements, put, step: stepBy, undo, said, forget, error } = usePlacing()
  const plan = usePlanNodes({ area, areas, placements, width: planWidth, wanted: params.get('cihaz') ?? undefined })
  const { nodes, placed, chosen, troubled, waiting, choose } = plan
  const camera = usePlanCamera(canvas, area.id, () => plan.declutter(flow.getZoom()))
  const [load, setLoad] = useState<Load>()
  const [adding, setAdding] = useState<{ entry: Entry; at: { x: number; y: number } }>()
  const [guides, setGuides] = useState<Guide[]>([])
  const [shelf, setShelf] = useState<Shelf>()

  const lone = chosen.length === 1 ? chosen[0] : undefined
  const id = lone?.id
  const aside = !!lone && !load
  const dockOpen = !!shelf || !!load

  // --- What the camera looks at ---

  const all = () =>
    boundsOf(nodes.map((n) => ({ x: n.position.x, y: n.position.y, w: n.width ?? 0, h: n.height ?? 0 })))
  const looked = useRef(!!lastView(area.id))
  const hasImage = nodes[0]?.id === 'plan'
  const hadImage = useRef(hasImage)
  const address = useRef(params)
  address.current = params

  // The address names the chosen device, so that the way back leads here again.
  useEffect(() => {
    if (!nodes.length) return
    const { cihaz, ...others } = Object.fromEntries(address.current)
    if (id !== cihaz) setParams(id ? { ...others, cihaz: id } : others, { replace: true })
    if (lone && looked.current) camera.reveal(lone.rect)
  }, [id, !nodes.length])

  // The first look at an area shows all of it, or the device somebody asked for. A new plan image is shown whole.
  useEffect(() => {
    if (!nodes.length) return
    let gone = false
    // A moment later, because React Flow makes its camera anew when React runs effects twice.
    queueMicrotask(() => {
      if (gone) return
      if (!looked.current && lone) camera.reveal(lone.rect, true)
      else if (!looked.current) camera.fit(all(), false, 0)
      else if (hasImage && !hadImage.current) camera.fit(all(), aside, 420)
      looked.current = true
      hadImage.current = hasImage
    })
    return () => {
      gone = true
    }
  }, [!nodes.length, hasImage])

  // Names have to give way again when devices come, go, move or get into trouble, and when
  // the library says how large they really are
  const trouble = troubled.map((x) => x.id).join()
  useEffect(() => plan.declutter(flow.getZoom()), [placed.length, plan.ready, said, trouble])

  // --- Choosing ---

  const open = (device: string) => {
    // The side view carries its drawing over by itself; one on the plan has to be named.
    const art = canvas.current?.querySelector<HTMLElement>(`[data-id="${device}"] .device-frame`)
    if (device !== id && art) art.style.viewTransitionName = `device-${device}`
    go(`/cihaz/${device}`, { viewTransition: true })
  }
  /** For what had the focus and is gone: to a device on the plan, or to the page. */
  const focus = (device?: string) => {
    const node = canvas.current?.querySelector<HTMLElement>(`[data-id="${device}"]`)
    ;(node ?? canvas.current?.closest('main'))?.focus({ preventScroll: true })
  }
  const leave = () => {
    if (document.activeElement?.closest('[data-side]')) focus(id)
    choose([])
  }
  const step = (to: Direction | 1 | -1) => {
    if (!id) return
    const next =
      typeof to === 'string'
        ? neighbour(placed, id, to)
        : placed[(placed.findIndex((x) => x.id === id) + to + placed.length) % placed.length]
    if (next) choose([next.id])
  }
  const nextTrouble = () => {
    const next = troubled[(troubled.findIndex((x) => x.id === id) + 1) % troubled.length]
    if (!next) return
    choose([next.id])
    camera.reveal(next.rect, true)
  }

  // --- Placing ---

  const spot = (device: string, x: number, y: number): Placement => ({
    area_id: area.id,
    device_id: device,
    x: Math.round(x),
    y: Math.round(y),
  })
  const about = (what: 'moved' | 'placed' | 'taken', list: { device: { name: string } }[]) =>
    list.length === 1 ? t(`${what}_one`, { name: list[0]!.device.name }) : t(`${what}_n`, { n: list.length })
  const takeOff = () =>
    put(
      chosen.map((x) => ({ area_id: area.id, device_id: x.id, x: null, y: null })),
      about(
        'taken',
        chosen.map((x) => x.node.data),
      ),
    )
  const nudge = (to: Direction) =>
    stepBy(
      chosen.map(({ id, rect }) => spot(id, rect.x, rect.y)),
      WAY[to][0] * STEP,
      WAY[to][1] * STEP,
      about(
        'moved',
        chosen.map((x) => x.node.data),
      ),
    )
  const arrange = () => {
    const sizes = waiting.map((d) => sizeOf(lib.byId.get(d.model_id)?.model))
    const taken = placed.map((x) => x.rect)
    const at = lineUp(sizes, taken)
    put(
      waiting.map((d, i) => spot(d.id, at[i]!.x, at[i]!.y)),
      about(
        'placed',
        waiting.map((device) => ({ device })),
      ),
    )
    const now = [...(nodes.length ? [all()] : []), ...at.map((p, i) => ({ ...p, ...sizes[i]! }))]
    camera.fit(boundsOf(now), false, 480)
    looked.current = true
  }
  const land = (at: { x: number; y: number } | undefined) => {
    setLoad(undefined)
    setGuides([])
    // A moment later the device stands on the plan.
    if (load?.how === 'keys' && !(at && load.entry && !load.device)) setTimeout(focus, 60, load.device?.id)
    if (!load || !at) return
    looked.current = true
    if (load.device) put([spot(load.device.id, at.x, at.y)], about('placed', [{ device: load.device }]))
    else if (load.entry) setAdding({ entry: load.entry, at: { x: Math.round(at.x), y: Math.round(at.y) } })
  }

  /** Lines up a moved rectangle with the nearest devices in view that do not move. */
  const align = (moved: Rect, moving = new Set<string>()) => {
    const box = canvas.current!
    const { x, y, zoom } = flow.getViewport()
    const [left, top] = [-x / zoom, -y / zoom]
    const [right, bottom] = [left + box.clientWidth / zoom, top + box.clientHeight / zoom]
    const others = placed
      .filter((o) => !moving.has(o.id))
      .map((o) => o.rect)
      .filter((r) => r.x < right && r.x + r.w > left && r.y < bottom && r.y + r.h > top)
      .sort((a, b) => distance(a, moved) - distance(b, moved))
      .slice(0, NEAREST)
    const found = snap(moved, others, REACH / zoom)
    setGuides((old) => (JSON.stringify(old) === JSON.stringify(found.guides) ? old : found.guides))
    return found
  }
  const onNodesChange = useStable((changes: NodeChangeset<PlanNode>) => {
    const moves = changes.getByType('position').flatMap((m) => {
      const node = placed.find((x) => x.id === m.id)
      return node && m.position ? [{ m, node, to: m.position }] : []
    })
    if (moves.length) {
      const { dx, dy } = align(
        boundsOf(moves.map(({ node, to }) => ({ ...node.rect, ...to }))),
        new Set(moves.map(({ m }) => m.id)),
      )
      for (const { m, to } of moves) m.position = { x: to.x + dx, y: to.y + dy }
      if (moves.every(({ m }) => !m.dragging)) {
        setGuides([])
        put(
          moves.map(({ m }) => spot(m.id, m.position!.x, m.position!.y)),
          about(
            'moved',
            moves.map(({ node }) => node.node.data),
          ),
        )
      }
    }
    plan.apply(changes)
  })
  const onNodeDoubleClick = useStable((_: unknown, n: PlanNode) => {
    if (isDevice(n)) open(n.id)
  })

  usePlanKeys(canvas, {
    blocked: !!load,
    undo: engineer ? undo : undefined,
    leave,
    // Several devices have no side view, so there the plain keys move them.
    move: engineer && chosen.length ? nudge : undefined,
    moveFirst: chosen.length > 1,
    step: id ? step : camera.pan,
    zoom: camera.zoom,
    fit: () => nodes.length && camera.fit(all(), aside),
    open: (focused) => (focused ?? id) && open((focused ?? id)!),
    choose: (focused) => choose([focused]),
    takeOff: engineer && chosen.length ? takeOff : undefined,
  })

  const dropFile = (e: DragEvent) => {
    const file = e.dataTransfer.files[0]
    if (!file || !engineer) return
    // Otherwise the browser leaves the page and opens the file.
    e.preventDefault()
    onPlanFile(file)
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: pictures can be dropped here; the button for the plan does the same
    <div
      ref={canvas}
      className="plan-canvas relative h-full overflow-hidden"
      data-loaded={!!load}
      data-many={troubled.length > MANY_TROUBLES}
      onDragOver={(e) => engineer && e.dataTransfer.types.includes('Files') && e.preventDefault()}
      onDrop={dropFile}
    >
      <div aria-hidden="true" className="plan-floor absolute inset-0" />
      <ReactFlow<PlanNode>
        nodes={nodes}
        nodeTypes={nodeTypes}
        onNodesChange={onNodesChange}
        onNodeDoubleClick={onNodeDoubleClick}
        nodesDraggable={engineer && !load && !plan.touch}
        nodesConnectable={false}
        selectNodesOnDrag={false}
        nodeDragThreshold={4}
        disableKeyboardA11y
        deleteKeyCode={null}
        panActivationKeyCode={null}
        selectionMode={SelectionMode.Partial}
        minZoom={0.01}
        maxZoom={4}
        zoomOnDoubleClick={false}
        onlyRenderVisibleElements
        defaultViewport={lastView(area.id)}
      >
        <ViewportPortal>
          {guides.map((g) => (
            <span
              key={`${g.axis}${g.at}`}
              aria-hidden="true"
              className="plan-guide"
              style={
                g.axis === 'x'
                  ? { left: g.at, top: g.from, height: g.to - g.from, width: 'calc(1px * var(--inv))' }
                  : { top: g.at, left: g.from, width: g.to - g.from, height: 'calc(1px * var(--inv))' }
              }
            />
          ))}
        </ViewportPortal>
        {nodes.length > 0 && <PlanMap tight={dockOpen} />}
      </ReactFlow>

      {plan.ready && !nodes.length && !load && (
        <Invitation
          area={area.id}
          waiting={waiting.length}
          onArrange={arrange}
          onPlanFile={onPlanFile}
          onLibrary={() => setShelf('library')}
        />
      )}
      <Troubles list={troubled} current={id} onNext={nextTrouble} />
      <ZoomBar tight={dockOpen} onZoom={camera.zoom} onFit={() => nodes.length && camera.fit(all(), aside)} />
      {error && (
        <div className="absolute inset-x-0 top-20 z-20 mx-auto w-fit max-w-[90%]">
          <ErrorNote error={error} />
        </div>
      )}

      <div className="pointer-events-none absolute inset-x-0 bottom-4 z-10 flex flex-col items-center gap-2 px-4 max-md:items-end">
        {said && !load && <Moved text={said.text} said={said} onUndo={undo} onDone={forget} />}
        {chosen.length > 1 && <Selected n={chosen.length} onTakeOff={engineer ? takeOff : undefined} />}
        {engineer && plan.ready && (
          <Dock waiting={waiting} load={load} shelf={shelf} onShelf={setShelf} onLoad={setLoad} onArrange={arrange} />
        )}
      </div>
      <p role="status" className="sr-only">
        {lone?.node.ariaLabel}
      </p>
      <SideView
        device={aside ? lone.node.data : undefined}
        place={`${placed.findIndex((x) => x.id === id) + 1} / ${placed.length}`}
        onStep={step}
        onClose={leave}
        onTakeOff={
          engineer
            ? () => {
                takeOff()
                focus()
              }
            : undefined
        }
      />
      {load && <Carry canvas={canvas} load={load} align={align} onDone={land} />}
      {adding && (
        <DeviceForm entry={adding.entry} areaId={area.id} at={adding.at} onClose={() => setAdding(undefined)} />
      )}
    </div>
  )
}
