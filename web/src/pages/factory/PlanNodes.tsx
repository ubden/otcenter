import type { MiniMapNodeProps, Node, NodeProps } from '@xyflow/react'
import { memo } from 'react'
import type { Entry } from '../../api/queries'
import type { Device, DeviceStatus, Model } from '../../api/types'
import { isDrawn, lampsFrom, MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { alarming, DeviceArt, Mark, STATE_COLOR, shown } from '../../ui/device'
import { useFigure } from '../device/values/figure'
import type { Rect } from './plan'
import { useTurn } from './turns'

export type DeviceNode = Node<{ device: Device; status?: DeviceStatus; entry?: Entry }, 'device'>
type ImageNode = Node<{ src: string }, 'plan'>
export type PlanNode = DeviceNode | ImageNode

/** Size of a drawing on the plan. A model the library does not know gets a small square. */
export const sizeOf = (model: Model | undefined) => ({
  w: model ? model.size.width + 2 * MARGIN : 64,
  h: model ? model.size.height + 2 * MARGIN : 64,
})

export const isDevice = (n: PlanNode): n is DeviceNode => n.type === 'device'
export const rectOf = (n: DeviceNode): Rect => ({ x: n.position.x, y: n.position.y, w: n.width ?? 0, h: n.height ?? 0 })
export const stateOf = (n: DeviceNode) => shown(n.data.device, n.data.status)

/**
 * A device at its true size. Its name and its marks keep their size on the screen; from
 * far away a healthy device is only a speck, while a troubled one stays as large as before.
 */
const DeviceOnPlan = memo(({ data: { device, status, entry } }: NodeProps<DeviceNode>) => {
  const { t } = useI18n()
  const c = shown(device, status)
  const alarm = alarming(c)
  const figure = useFigure()(device, status, entry)
  const answered = !alarm && c !== 'none' && c !== 'unknown'
  const drawn = useTurn(() => !entry || isDrawn(entry.model, lampsFrom(status)))
  return (
    <div className="plan-device" data-alarm={alarm}>
      {alarm && <span aria-hidden="true" className={cx('plan-beacon', STATE_COLOR[c])} />}
      <span className="device-frame">{drawn && <DeviceArt model={entry?.model} status={status ?? null} />}</span>
      <span aria-hidden="true" className="plan-speck" />
      {(alarm || c === 'unknown') && (
        <span className="plan-mark">
          <Mark c={c} size={15} />
        </span>
      )}
      <span className="plan-name">
        <span className="block truncate">{device.name}</span>
        {alarm && <span className={cx('block font-semibold', STATE_COLOR[c])}>{t(`c_${c}`)}</span>}
        {answered && figure && <span className="plan-near text-ink-3 tabular-nums">{figure}</span>}
      </span>
    </div>
  )
})

const PlanImage = memo(({ data }: NodeProps<ImageNode>) => (
  <img src={data.src} alt="" draggable={false} className="plan-image pointer-events-none size-full max-w-none" />
))

export const nodeTypes = { device: DeviceOnPlan, plan: PlanImage }

/** `color` is a state for a device and the address of the picture for the plan. */
export function MapNode({ id, x, y, width, height, color, selected }: MiniMapNodeProps) {
  if (id === 'plan')
    return (
      <image href={color} x={x} y={y} width={width} height={height} preserveAspectRatio="none" className="plan-image" />
    )
  return (
    <rect
      x={x}
      y={y}
      width={width}
      height={height}
      vectorEffect="non-scaling-stroke"
      strokeLinejoin="round"
      className={cx('fill-current stroke-current', selected ? 'text-accent' : color)}
      strokeWidth={color === 'text-ink-3' ? 3 : 7}
    />
  )
}
