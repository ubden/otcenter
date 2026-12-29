import { MiniMap, useReactFlow } from '@xyflow/react'
import { ArrowRight, Maximize, Minus, Plus, Undo2 } from 'lucide-react'
import { memo, useCallback, useEffect, useRef } from 'react'
import { useI18n } from '../../i18n'
import { Button, cx, IconButton } from '../../ui/base'
import { alarming, Mark, STATE_COLOR } from '../../ui/device'
import { calm, useCamera } from './camera'
import { ISLAND } from './island'
import { type DeviceNode, isDevice, MapNode, type PlanNode, stateOf } from './PlanNodes'
import { roundLength } from './plan'
import { useStable } from './useStable'

/** Zoom with its percent, and a scale as on a map. */
export function ZoomBar({
  tight,
  onZoom,
  onFit,
}: {
  /** The dock is open and needs the room on a smaller screen. */
  tight: boolean
  onZoom: (by: 'in' | 'out') => void
  onFit: () => void
}) {
  const { t, locale } = useI18n()
  const percent = useRef<HTMLSpanElement>(null)
  const scale = useRef<HTMLSpanElement>(null)
  useCamera(
    useCallback(
      ({ zoom }) => {
        if (!percent.current || !scale.current) return
        const number = new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: zoom < 0.1 ? 1 : 0 })
        percent.current.textContent = number.format(zoom)
        const mm = roundLength(zoom, 44)
        scale.current.style.width = `${mm * zoom}px`
        scale.current.dataset.length = mm >= 1000 ? `${mm / 1000} m` : mm >= 10 ? `${mm / 10} cm` : `${mm} mm`
      },
      [locale],
    ),
  )
  return (
    <div
      data-island
      className={cx(ISLAND, 'absolute bottom-4 left-4 z-10 flex items-center p-1', tight && 'max-[1400px]:hidden')}
    >
      <IconButton label={t('zoom_out')} className="max-md:hidden" onClick={() => onZoom('out')}>
        <Minus size={16} />
      </IconButton>
      <span ref={percent} className="w-12 text-center text-[13px] font-medium tabular-nums max-md:hidden" />
      <IconButton label={t('zoom_in')} className="max-md:hidden" onClick={() => onZoom('in')}>
        <Plus size={16} />
      </IconButton>
      <IconButton label={t('zoom_fit')} className="max-md:size-9" onClick={onFit}>
        <Maximize size={15} />
      </IconButton>
      <span className="ml-1 grid h-8 w-29 place-items-center border-l border-line max-xl:hidden">
        <span ref={scale} role="img" aria-label={t('plan_scale')} className="plan-scale" />
      </span>
    </div>
  )
}

const MAP_SIZE = { width: 176, height: 108 }
/** The address of the picture for the plan, a colour for a device. */
const mapColor = (n: PlanNode) => {
  if (!isDevice(n)) return n.data.src
  const c = stateOf(n)
  return alarming(c) ? STATE_COLOR[c] : 'text-ink-3'
}

/** All of the plan in the corner; it can be dragged and clicked. Draws only what has moved. */
export const PlanMap = memo(({ tight }: { tight: boolean }) => {
  const { t } = useI18n()
  const flow = useReactFlow()
  return (
    <MiniMap<PlanNode>
      pannable
      zoomable
      ariaLabel={t('plan_map')}
      onClick={(_, p) => flow.setCenter(p.x, p.y, { zoom: flow.getZoom(), duration: calm(260) })}
      nodeComponent={MapNode}
      nodeColor={mapColor}
      className={cx(ISLAND, 'plan-map', tight ? 'max-xl:hidden' : 'max-md:hidden')}
      style={MAP_SIZE}
    />
  )
})

/** Leads from one device that needs somebody to the next. */
export function Troubles({
  list,
  current,
  onNext,
}: {
  list: { id: string; node: DeviceNode }[]
  current: string | undefined
  onNext: () => void
}) {
  const { t } = useI18n()
  const first = list[0]
  if (!first) return null
  const at = list.findIndex((x) => x.id === current)
  const c = stateOf(first.node)
  return (
    <button
      type="button"
      data-island
      title={t('trouble_next')}
      onClick={onNext}
      className={cx(
        ISLAND,
        'absolute top-18 left-4 z-10 flex h-10 items-center gap-2 pr-3 pl-3.5 font-medium transition-colors hover:bg-panel max-md:top-29',
      )}
    >
      <Mark c={c} size={16} />
      <span className={STATE_COLOR[c]}>
        {t(list.length === 1 ? 'hl_warning_one' : 'hl_warning', { n: list.length })}
      </span>
      {at >= 0 && list.length > 1 && (
        <span className="text-[13px] text-ink-3 tabular-nums">
          {at + 1} / {list.length}
        </span>
      )}
      <ArrowRight size={15} className="text-ink-3" />
    </button>
  )
}

/** Says what was just done, and offers to take it back for a while. */
export function Moved({
  text,
  said,
  onUndo,
  onDone,
}: {
  text: string
  /** A new object per move starts the time again. */
  said: object
  onUndo: () => void
  onDone: () => void
}) {
  const { t } = useI18n()
  const done = useStable(onDone)
  // `said` starts the time again
  useEffect(() => {
    const timer = setTimeout(done, 7000)
    return () => clearTimeout(timer)
  }, [said, done])
  return (
    <div data-island className={cx(ISLAND, 'dock-in flex max-w-full items-center gap-2 py-1 pr-1 pl-3.5 text-[13px]')}>
      <span role="status" className="min-w-0 truncate text-ink-2">
        {text}
      </span>
      <Button small variant="quiet" title="Ctrl+Z" className="text-ink" onClick={onUndo}>
        <Undo2 size={14} />
        {t('undo')}
      </Button>
    </div>
  )
}

/** Several devices are chosen; they are moved and taken off together. */
export function Selected({ n, onTakeOff }: { n: number; onTakeOff?: () => void }) {
  const { t } = useI18n()
  return (
    <div data-island className={cx(ISLAND, 'dock-in flex items-center gap-2 py-1 pr-1 pl-3.5 text-[13px]')}>
      <span role="status" className="font-medium">
        {t('n_selected', { n })}
      </span>
      {onTakeOff && (
        <Button small variant="quiet" onClick={onTakeOff}>
          {t('take_off')}
        </Button>
      )}
    </div>
  )
}
