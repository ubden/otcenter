import { useI18n } from '../../i18n'

/** Says how large the drawings on the shelves are, and changes it. */
export function Ruler({ scale, onChange }: { scale: number; onChange: (scale: number) => void }) {
  const { t } = useI18n()
  return (
    <div className="flex items-end gap-5 text-[13px] text-ink-3 max-sm:hidden">
      <span className="flex flex-col items-center gap-0.5">
        10 cm
        <span
          className="h-2 border-x border-b border-ink-3 bg-[repeating-linear-gradient(90deg,transparent_0_calc(10%-1px),var(--line-strong)_calc(10%-1px)_10%)]"
          style={{ width: 100 * scale }}
        />
      </span>
      <input
        type="range"
        min={0.4}
        max={1.4}
        step={0.04}
        value={scale}
        aria-label={t('drawing_size')}
        aria-valuetext={`10 cm = ${Math.round(100 * scale)} px`}
        onChange={(e) => onChange(Number(e.target.value))}
        className="h-8 w-32 accent-ink"
      />
    </div>
  )
}
