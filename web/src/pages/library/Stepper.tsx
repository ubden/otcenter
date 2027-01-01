import { ChevronLeft, ChevronRight } from 'lucide-react'
import { useI18n } from '../../i18n'
import { IconButton } from '../../ui/base'

/** Leads to the other models of the family; a family of one has nowhere to go. */
export function Stepper({ place, onStep }: { place: string; onStep?: (by: number) => void }) {
  const { t } = useI18n()
  if (!onStep) return null
  return (
    <>
      <IconButton label={t('lib_previous')} onClick={() => onStep(-1)}>
        <ChevronLeft size={18} />
      </IconButton>
      <span className="min-w-12 text-center text-[13px] text-ink-3 tabular-nums">{place}</span>
      <IconButton label={t('lib_next')} onClick={() => onStep(1)}>
        <ChevronRight size={18} />
      </IconButton>
    </>
  )
}
