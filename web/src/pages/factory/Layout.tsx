import {
  Background,
  BackgroundVariant,
  Panel as FlowPanel,
  type Node,
  type NodeProps,
  type OnNodesChange,
  ReactFlow,
  ReactFlowProvider,
  SelectionMode,
  useReactFlow,
  useViewport,
} from '@xyflow/react'
import { ImagePlus, Maximize, Trash2, ZoomIn, ZoomOut } from 'lucide-react'
import { type DragEvent, memo, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate } from 'react-router'
import { api } from '../../api/client'
import {
  type Entry,
  queryClient,
  useCan,
  useChange,
  useDevices,
  useLibrary,
  usePlacements,
  useStatuses,
} from '../../api/queries'
import type { Area, Device, DeviceStatus, Placement } from '../../api/types'
import { useI18n } from '../../i18n'
import { matches } from '../../text'
import { Button, Confirm, cx, ErrorNote, IconButton, Input } from '../../ui/base'
import { DeviceArt, Mark, shown } from '../../ui/device'
import { DeviceForm } from '../device/DeviceForm'
import { within } from './areas'

const DRAG = 'application/x-otcenter'
type Dragged = { device: string } | { model: string }

type DeviceNode = Node<{ device: Device; status: DeviceStatus | undefined; entry: Entry | undefined }, 'device'>
type PlanNode = Node<{ src: string; width: number; height: number }, 'plan'>
type AnyNode = DeviceNode | PlanNode

const DeviceOnPlan = memo(({ data }: NodeProps<DeviceNode>) => {
  const { device, status, entry } = data
  const c = shown(device, status)
  return (
    <div className="relative flex flex-col items-center" title={device.name}>
      <div className="device-frame relative">
        <DeviceArt model={entry?.model} status={status ?? null} />
        {c !== 'ok' && c !== 'reachable' && c !== 'none' && (
          <span
            className="absolute top-0 right-0 origin-top-right"
            style={{ transform: 'translate(35%,-35%) scale(var(--inv,1))' }}
          >
            <span className="grid size-6 place-items-center rounded-full border border-line bg-panel shadow-sm">
              <Mark c={c} size={14} />
            </span>
          </span>
        )}
      </div>
      <span className="device-caption absolute top-full mt-[0.3em] group-data-[far=true]/canvas:hidden max-w-[16em] truncate rounded bg-panel/85 px-[0.4em] font-medium text-ink">
        {device.name}
      </span>
    </div>
  )
})

const PlanImage = memo(({ data }: NodeProps<PlanNode>) => (
  <img
    src={data.src}
    width={data.width}
    height={data.height}
    alt=""
    draggable={false}
    className="pointer-events-none max-w-none opacity-90 dark:opacity-60 dark:hue-rotate-180 dark:invert"
  />
))

/** Room for the captions, which are not part of the size of a drawing. */
const FIT = '48px'

const nodeTypes = { device: DeviceOnPlan, plan: PlanImage }

/** Captions and marks keep a readable size at any zoom. */
function ZoomVariable({ target }: { target: React.RefObject<HTMLDivElement | null> }) {
  const { zoom } = useViewport()
  useEffect(() => {
    const box = target.current
    if (!box) return
    box.style.setProperty('--inv', String(Math.min(8, Math.max(0.7, 1 / zoom))))
    // From far away names would only cover each other; the marks stay.
    box.dataset.far = String(zoom < 0.16)
  }, [zoom, target])
  return null
}

export function Layout(props: { area: Area; areas: Area[] }) {
  return (
    <ReactFlowProvider>
      <Canvas {...props} />
    </ReactFlowProvider>
  )
}

function Canvas({ area, areas }: { area: Area; areas: Area[] }) {
  const { t } = useI18n()
  const go = useNavigate()
  const flow = useReactFlow<AnyNode>()
  const canvas = useRef<HTMLDivElement>(null)
  const engineer = useCan('engineer')
  const devices = useDevices().data
  const placements = usePlacements().data
  const statuses = useStatuses()
  const lib = useLibrary()
  const [adding, setAdding] = useState<{ entry: Entry; at: { x: number; y: number } }>()
  const [nodes, setNodes] = useState<AnyNode[]>([])

  const members = useMemo(() => {
    const ids = within(areas, area.id)
    return (devices ?? []).filter((d) => ids.has(d.area_id))
  }, [areas, area.id, devices])
  const spots = useMemo(
    () => new Map((placements ?? []).filter((p) => p.area_id === area.id).map((p) => [p.device_id, p])),
    [placements, area.id],
  )
  const waiting = members.filter((d) => !spots.has(d.id))

  // The server's state is the truth, except for what is being dragged right now.
  useEffect(() => {
    setNodes((old) => {
      const before = new Map(old.map((n) => [n.id, n]))
      const plan: AnyNode[] =
        area.plan_image && area.plan_width && area.plan_height
          ? [
              {
                id: 'plan',
                type: 'plan',
                position: { x: 0, y: 0 },
                zIndex: -1,
                draggable: false,
                selectable: false,
                focusable: false,
                deletable: false,
                data: { src: `/api/v1/plans/${area.plan_image}`, width: area.plan_width, height: area.plan_height },
              },
            ]
          : []
      return [
        ...plan,
        ...members.flatMap((device): AnyNode[] => {
          const p = spots.get(device.id)
          if (p?.x == null || p.y == null) return []
          const known = before.get(device.id)
          return [
            {
              ...(known as DeviceNode | undefined),
              id: device.id,
              type: 'device',
              ariaLabel: device.name,
              position: known?.dragging ? known.position : { x: p.x, y: p.y },
              data: { device, status: statuses.get(device.id), entry: lib.byId.get(device.model_id) },
            },
          ]
        }),
      ]
    })
  }, [area.plan_image, area.plan_width, area.plan_height, members, spots, statuses, lib])

  const place = useChange((list: Placement[]) => {
    // Shown at once; the server's answer replaces it.
    queryClient.setQueryData<Placement[]>(['placements'], (old = []) => [
      ...old.filter((o) => !list.some((p) => p.area_id === o.area_id && p.device_id === o.device_id)),
      ...list.filter((p) => p.x != null),
    ])
    return api('POST', '/placements', list)
  }, 'placements')
  const put = (id: string, at: { x: number; y: number }): Placement => ({
    area_id: area.id,
    device_id: id,
    x: Math.round(at.x),
    y: Math.round(at.y),
  })
  const center = () => {
    const box = canvas.current!.getBoundingClientRect()
    return flow.screenToFlowPosition({ x: box.left + box.width / 2, y: box.top + box.height / 2 })
  }
  const bring = (what: Dragged, at: { x: number; y: number }) => {
    if ('device' in what) {
      place.mutate([put(what.device, at)])
    } else {
      const entry = lib.byId.get(what.model)
      if (entry) setAdding({ entry, at: { x: Math.round(at.x), y: Math.round(at.y) } })
    }
  }

  /** Lines up all waiting devices in rows below what is already there. */
  const arrange = () => {
    const bottom = Math.max(
      0,
      ...nodes.filter((n) => n.type === 'device').map((n) => n.position.y + (n.measured?.height ?? 200) + 60),
    )
    let x = 80
    let y = nodes.length > 1 ? bottom : 80
    let row = 0
    place.mutate(
      waiting.map((d) => {
        const size = lib.byId.get(d.model_id)?.model.size ?? { width: 100, height: 100 }
        if (x > 1600) {
          x = 80
          y += row + 110
          row = 0
        }
        const p = put(d.id, { x, y })
        x += Math.max(size.width, 160) + 70
        row = Math.max(row, size.height)
        return p
      }),
      { onSuccess: () => setTimeout(() => flow.fitView({ padding: FIT, duration: 250, maxZoom: 1.4 }), 60) },
    )
  }

  const drop = (e: DragEvent) => {
    const raw = e.dataTransfer.getData(DRAG)
    if (!raw) return
    e.preventDefault()
    bring(JSON.parse(raw), flow.screenToFlowPosition({ x: e.clientX, y: e.clientY }))
  }
  const onNodesChange: OnNodesChange<AnyNode> = useCallback((changes) => setNodes((n) => changes.applyTo(n)), [])
  const empty = devices && !nodes.length

  return (
    <div className="flex h-full">
      {engineer && <Shelf waiting={waiting} onBring={(what) => bring(what, center())} onArrange={arrange} />}
      {/* biome-ignore lint/a11y/noStaticElementInteractions: a drop target; the shelf offers the same with the keyboard */}
      <div
        ref={canvas}
        className="group/canvas relative min-w-0 flex-1"
        onDragOver={(e) => e.dataTransfer.types.includes(DRAG) && e.preventDefault()}
        onDrop={drop}
      >
        <ReactFlow<AnyNode>
          nodes={nodes}
          nodeTypes={nodeTypes}
          onNodesChange={onNodesChange}
          onNodeDragStop={(_, __, moved) =>
            place.mutate(moved.filter((n) => n.type === 'device').map((n) => put(n.id, n.position)))
          }
          onNodesDelete={(gone) =>
            place.mutate(gone.map((n) => ({ area_id: area.id, device_id: n.id, x: null, y: null })))
          }
          onNodeDoubleClick={(_, n) => n.type === 'device' && go(`/cihaz/${n.id}`)}
          nodesDraggable={engineer}
          nodesConnectable={false}
          deleteKeyCode={engineer ? ['Delete', 'Backspace'] : null}
          selectionMode={SelectionMode.Partial}
          snapToGrid
          snapGrid={[10, 10]}
          minZoom={0.05}
          maxZoom={4}
          onlyRenderVisibleElements
          fitView
          fitViewOptions={{ padding: FIT, maxZoom: 1.4 }}
        >
          <ZoomVariable target={canvas} />
          <Background variant={BackgroundVariant.Dots} gap={50} size={2} color="var(--line-strong)" />
          <FlowPanel position="bottom-left" className="flex rounded-lg border border-line bg-panel p-0.5 shadow-sm">
            <IconButton label={t('zoom_out')} onClick={() => flow.zoomOut({ duration: 120 })}>
              <ZoomOut size={17} />
            </IconButton>
            <IconButton label={t('zoom_in')} onClick={() => flow.zoomIn({ duration: 120 })}>
              <ZoomIn size={17} />
            </IconButton>
            <IconButton
              label={t('zoom_fit')}
              onClick={() => flow.fitView({ padding: FIT, duration: 200, maxZoom: 1.4 })}
            >
              <Maximize size={16} />
            </IconButton>
          </FlowPanel>
          {engineer && <PlanTools area={area} />}
        </ReactFlow>
        {empty && (
          <div className="pointer-events-none absolute inset-0 grid place-items-center">
            <div className="max-w-sm text-center">
              <p className="font-semibold">{t('layout_empty_h')}</p>
              <p className="mt-1 text-ink-2">{t('layout_empty_p')}</p>
            </div>
          </div>
        )}
        {place.error && (
          <div className="absolute inset-x-0 top-3 mx-auto w-fit">
            <ErrorNote error={place.error} />
          </div>
        )}
      </div>
      {adding && (
        <DeviceForm entry={adding.entry} areaId={area.id} at={adding.at} onClose={() => setAdding(undefined)} />
      )}
    </div>
  )
}

function PlanTools({ area }: { area: Area }) {
  const { t, error } = useI18n()
  const file = useRef<HTMLInputElement>(null)
  const upload = useChange(async (f: File) => {
    const picture = await createImageBitmap(f)
    // Wide enough for a hall; the slider adjusts it to the size of the devices.
    const width = area.plan_width ?? 4000
    const height = (width * picture.height) / picture.width
    return api<Area>('PUT', `/areas/${area.id}/plan?width=${width}&height=${height}`, f)
  }, 'areas')
  const remove = useChange(() => api('DELETE', `/areas/${area.id}/plan`), 'areas')
  const resize = useChange(
    (width: number) =>
      api('PATCH', `/areas/${area.id}/plan`, { width, height: (width * area.plan_height!) / area.plan_width! }),
    'areas',
  )
  const [removing, setRemoving] = useState(false)
  const [width, setWidth] = useState(area.plan_width ?? 4000)
  useEffect(() => setWidth(area.plan_width ?? 4000), [area.plan_width])
  return (
    <FlowPanel position="top-right" className="flex flex-col items-end gap-2">
      <div className="flex items-center gap-1 rounded-lg border border-line bg-panel p-1 shadow-sm">
        {area.plan_image && (
          <label className="flex items-center gap-2 px-2 text-[13px] text-ink-2">
            <span className="max-sm:hidden">{t('plan_size')}</span>
            <input
              type="range"
              aria-label={t('plan_size')}
              min={500}
              max={20_000}
              step={100}
              value={width}
              onChange={(e) => setWidth(Number(e.target.value))}
              onPointerUp={() => resize.mutate(width)}
              onKeyUp={() => resize.mutate(width)}
              className="w-32 accent-accent"
            />
          </label>
        )}
        <Button
          small
          variant="quiet"
          busy={upload.isPending}
          title={t('plan_hint')}
          onClick={() => file.current?.click()}
        >
          <ImagePlus size={15} />
          <span className={area.plan_image ? 'max-sm:sr-only' : ''}>
            {t(area.plan_image ? 'plan_replace' : 'plan_upload')}
          </span>
        </Button>
        {area.plan_image && (
          <IconButton label={t('plan_remove')} onClick={() => setRemoving(true)}>
            <Trash2 size={15} />
          </IconButton>
        )}
        <input
          ref={file}
          type="file"
          accept="image/png,image/jpeg,image/webp"
          className="hidden"
          onChange={(e) => {
            const f = e.target.files?.[0]
            if (f) upload.mutate(f)
            e.target.value = ''
          }}
        />
      </div>
      <ErrorNote error={upload.error ?? resize.error} />
      {removing && (
        <Confirm
          title={t('plan_remove')}
          text={t('plan_remove_q', { name: area.name })}
          action={t('remove')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => setRemoving(false)}
          onConfirm={() => remove.mutate(undefined, { onSuccess: () => setRemoving(false) })}
        />
      )}
    </FlowPanel>
  )
}

/** Side list with everything that can be put on the drawing. */
function Shelf({
  waiting,
  onBring,
  onArrange,
}: {
  waiting: Device[]
  onBring: (what: Dragged) => void
  onArrange: () => void
}) {
  const { t } = useI18n()
  const lib = useLibrary()
  const [q, setQ] = useState('')
  const [open, setOpen] = useState<string>()
  const start = (what: Dragged) => (e: DragEvent) => {
    e.dataTransfer.setData(DRAG, JSON.stringify(what))
    e.dataTransfer.effectAllowed = 'move'
  }
  const found = q
    ? lib.entries.filter((e) => matches(q, e.vendor.name, e.family.name, e.model.name, e.model.order_code)).slice(0, 60)
    : []
  const tile = (e: Entry) => (
    <button
      key={e.model.id}
      type="button"
      draggable
      onDragStart={start({ model: e.model.id })}
      onClick={() => onBring({ model: e.model.id })}
      className="flex cursor-grab flex-col items-center justify-end gap-1 rounded-md p-1.5 hover:bg-raised active:cursor-grabbing"
    >
      <DeviceArt model={e.model} fit={{ w: 92, h: 78, max: 0.6 }} />
      <span className="line-clamp-2 w-full text-center text-xs leading-tight">{e.model.name}</span>
    </button>
  )
  return (
    <aside className="flex w-60 shrink-0 flex-col border-r border-line bg-panel max-lg:hidden">
      <section className="border-b border-line p-3">
        <div className="flex items-center justify-between">
          <h2 className="font-semibold">
            {t('not_placed')} {waiting.length > 0 && <span className="text-ink-3 tabular-nums">{waiting.length}</span>}
          </h2>
          {waiting.length > 1 && (
            <Button small variant="quiet" onClick={onArrange}>
              {t('place_all')}
            </Button>
          )}
        </div>
        {waiting.length ? (
          <ul className="mt-1.5 max-h-56 overflow-y-auto">
            {waiting.map((d) => (
              <li key={d.id}>
                <button
                  type="button"
                  draggable
                  onDragStart={start({ device: d.id })}
                  onClick={() => onBring({ device: d.id })}
                  className="flex w-full cursor-grab items-center gap-2 rounded-md px-1.5 py-1 text-left hover:bg-raised"
                >
                  <span className="grid h-8 w-10 place-items-center">
                    <DeviceArt model={lib.byId.get(d.model_id)?.model} fit={{ w: 40, h: 32 }} />
                  </span>
                  <span className="truncate">{d.name}</span>
                </button>
              </li>
            ))}
          </ul>
        ) : (
          <p className="mt-1 text-[13px] text-ink-3">{t('not_placed_empty')}</p>
        )}
      </section>
      <section className="flex min-h-0 flex-1 flex-col gap-2 p-3">
        <h2 className="font-semibold">{t('nav_library')}</h2>
        <Input
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={t('lib_search')}
          aria-label={t('lib_search')}
          className="h-8 text-[13px]"
        />
        <p className="text-xs text-ink-3">{t('drag_hint')}</p>
        <div className="min-h-0 flex-1 overflow-y-auto">
          {q ? (
            <div className="grid grid-cols-2 gap-1">{found.map(tile)}</div>
          ) : (
            lib.vendors.map((v) => (
              <div key={v.vendor.id}>
                <button
                  type="button"
                  aria-expanded={open === v.vendor.id}
                  onClick={() => setOpen(open === v.vendor.id ? undefined : v.vendor.id)}
                  className={cx(
                    'flex w-full items-center justify-between rounded-md px-1.5 py-1.5 text-left font-medium hover:bg-raised',
                    open === v.vendor.id && 'sticky top-0 z-10 bg-panel',
                  )}
                >
                  {v.vendor.name}
                  <span className="text-[13px] font-normal text-ink-3 tabular-nums">
                    {v.families.reduce((n, f) => n + f.models.length, 0)}
                  </span>
                </button>
                {open === v.vendor.id &&
                  v.families.map((f) => (
                    <div key={f.id} className="mb-2">
                      <p className="px-1.5 text-xs text-ink-3">{f.name}</p>
                      <div className="grid grid-cols-2 gap-1">
                        {f.models.map((model) => tile({ vendor: v.vendor, family: f, model }))}
                      </div>
                    </div>
                  ))}
              </div>
            ))
          )}
        </div>
      </section>
    </aside>
  )
}
