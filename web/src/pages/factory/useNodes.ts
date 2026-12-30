import type { NodeChangeset } from '@xyflow/react'
import { useCallback, useEffect, useMemo, useState } from 'react'
import { plans } from '../../api/plans'
import { useCan, useDevices, useLibrary, useStatuses } from '../../api/queries'
import type { Area, Placement } from '../../api/types'
import { useI18n } from '../../i18n'
import { alarming, shown, URGENCY } from '../../ui/device'
import { within } from './areas'
import { FAR } from './camera'
import { type DeviceNode, isDevice, type PlanNode, rectOf, sizeOf, stateOf } from './PlanNodes'
import { crowded, inReadingOrder } from './plan'
import { useStable } from './useStable'

/** A finger that pans the plan must not move devices; there a device has to be chosen first. */
const TOUCH = matchMedia('(pointer: coarse)').matches

/** Everything that stands on the plan of an area, and what still waits for a place. */
export function usePlanNodes({
  area,
  areas,
  placements,
  width,
  wanted,
}: {
  area: Area
  areas: Area[]
  placements: Placement[] | undefined
  /** Width of the plan image, in millimetres. */
  width: number | null
  /** The device that is chosen from the start. */
  wanted?: string
}) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const devices = useDevices().data
  const statuses = useStatuses()
  const lib = useLibrary()

  const members = useMemo(() => {
    const ids = within(areas, area.id)
    return (devices ?? []).filter((d) => ids.has(d.area_id))
  }, [areas, area.id, devices])
  const spots = useMemo(
    () => new Map((placements ?? []).filter((p) => p.area_id === area.id).map((p) => [p.device_id, p])),
    [placements, area.id],
  )

  // The server's state is the truth, except for what is being dragged right now.
  const build = (old: PlanNode[]): PlanNode[] => {
    const before = new Map(old.map((n) => [n.id, n]))
    const out: PlanNode[] = []
    if (area.plan_image && width && area.plan_width && area.plan_height) {
      const size = { width, height: (width * area.plan_height) / area.plan_width }
      out.push({
        id: 'plan',
        type: 'plan',
        position: { x: 0, y: 0 },
        ...size,
        measured: size,
        handles: [],
        zIndex: -1,
        draggable: false,
        selectable: false,
        focusable: false,
        data: { src: plans.url(area.plan_image) },
      })
    }
    for (const device of members) {
      const p = spots.get(device.id)
      if (p?.x == null || p.y == null) continue
      const known = before.get(device.id) as DeviceNode | undefined
      const data = { device, status: statuses.get(device.id), entry: lib.byId.get(device.model_id) }
      const stays = known && (known.dragging || (known.position.x === p.x && known.position.y === p.y))
      const unchanged =
        known?.data.device === device && known.data.status === data.status && known.data.entry === data.entry
      // Keeps the node, so that one new answer draws one device.
      if (stays && unchanged) {
        out.push(known)
        continue
      }
      const { w, h } = sizeOf(data.entry?.model)
      const selected = known ? known.selected : device.id === wanted
      const c = shown(device, data.status)
      out.push({
        ...known,
        id: device.id,
        type: 'device',
        ariaLabel: `${device.name}, ${t(`c_${c}`)}`,
        // Neighbours must not cover the name and the state of a device in trouble.
        zIndex: alarming(c) ? 2 : 0,
        position: stays ? known.position : { x: p.x, y: p.y },
        width: w,
        height: h,
        measured: { width: w, height: h },
        handles: [],
        selected,
        ...(TOUCH && { draggable: engineer && !!selected }),
        data,
      })
    }
    return out
  }
  const [nodes, setNodes] = useState<PlanNode[]>(() => build([]))
  // These are what `build` reads
  useEffect(() => setNodes(build), [area, width, members, spots, statuses, lib, engineer])

  const placed = useMemo(
    () => inReadingOrder(nodes.filter(isDevice).map((n) => ({ id: n.id, rect: rectOf(n), node: n }))),
    [nodes],
  )

  const update = useCallback(
    (change: (all: PlanNode[]) => PlanNode[]) =>
      setNodes((all) => {
        const next = change(all)
        if (!TOUCH || !engineer) return next
        return next.map((n) => (isDevice(n) && n.draggable !== !!n.selected ? { ...n, draggable: !!n.selected } : n))
      }),
    [engineer],
  )
  const choose = useCallback(
    (ids: string[]) =>
      update((all) =>
        all.map((n) => (!!n.selected === ids.includes(n.id) ? n : { ...n, selected: ids.includes(n.id) })),
      ),
    [update],
  )

  /** Hides names that would cover a more important one. */
  const declutter = useStable((zoom: number) => {
    setNodes((all) => {
      const list = all.filter(isDevice).map((n) => {
        const c = stateOf(n)
        return {
          id: n.id,
          rect: rectOf(n),
          name: n.data.device.name,
          state: alarming(c) ? t(`c_${c}`) : undefined,
          rank: URGENCY.indexOf(c),
        }
      })
      const hidden = crowded(
        list.sort((a, b) => a.rank - b.rank),
        zoom,
        zoom < FAR,
      )
      const next = all.map((n) => {
        const className = hidden.has(n.id) ? 'crowded' : undefined
        return n.className === className ? n : { ...n, className }
      })
      return next.some((n, i) => n !== all[i]) ? next : all
    })
  })

  return {
    ready: !!devices && !!placements && lib.ready,
    nodes,
    /** The devices on the plan, in reading order. */
    placed,
    chosen: placed.filter((x) => x.node.selected),
    troubled: placed
      .filter((x) => alarming(stateOf(x.node)))
      .sort((a, b) => URGENCY.indexOf(stateOf(a.node)) - URGENCY.indexOf(stateOf(b.node))),
    waiting: members.filter((d) => !spots.has(d.id)),
    apply: useCallback((changes: NodeChangeset<PlanNode>) => update((all) => changes.applyTo(all)), [update]),
    choose,
    declutter,
    touch: TOUCH,
  }
}
