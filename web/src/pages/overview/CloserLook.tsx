import { ChevronLeft, ChevronRight, X } from 'lucide-react'
import { useEffect, useRef } from 'react'
import { useI18n } from '../../i18n'
import { Button, IconButton } from '../../ui/base'
import { DeviceHero } from '../device/DeviceHero'
import type { Row } from './Stage'

/** One device brought to the front, with what it says about itself right now. */
export function CloserLook({
  row,
  place,
  tall,
  onStep,
  onClose,
}: {
  row: Row
  place: string
  /** Height of the stage before; the page below must not move. */
  tall: number
  onStep: (by: number) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)

  useEffect(() => box.current?.focus({ preventScroll: true }), [])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (document.querySelector('dialog[open]')) return
      if (e.key === 'Escape') onClose()
      if (e.key === 'ArrowLeft') onStep(-1)
      if (e.key === 'ArrowRight') onStep(1)
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [onStep, onClose])

  return (
    <div
      ref={box}
      tabIndex={-1}
      className="relative z-2 flex flex-col px-5 pt-5 pb-9 outline-none sm:px-8"
      style={{ minHeight: tall }}
    >
      <div className="mb-2 flex items-center gap-1">
        <IconButton label={t('look_previous')} onClick={() => onStep(-1)}>
          <ChevronLeft size={19} />
        </IconButton>
        <span className="min-w-14 text-center text-[13px] text-ink-3 tabular-nums">{place}</span>
        <IconButton label={t('look_next')} onClick={() => onStep(1)}>
          <ChevronRight size={19} />
        </IconButton>
        <Button variant="quiet" className="ml-auto" onClick={onClose}>
          <X size={16} />
          {t('look_close')}
        </Button>
      </div>
      <DeviceHero device={row.d} status={row.s} entry={row.entry} open />
    </div>
  )
}
