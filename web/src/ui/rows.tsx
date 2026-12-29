import { ChevronsUpDown } from 'lucide-react'

/** Background of a row, and in `--mark` the colour of its changed words. */
export const TONE = {
  same: 'bg-panel',
  gap: 'bg-panel',
  changed: 'bg-panel',
  added: 'bg-add-soft [--mark:color-mix(in_srgb,var(--add)_30%,transparent)]',
  removed: 'bg-del-soft [--mark:color-mix(in_srgb,var(--del)_28%,transparent)]',
}

/** An unchanged stretch that was left out. */
export function Gap({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="group sticky left-0 flex h-8 w-full items-center gap-2.5 border-y border-line bg-raised px-4 text-left font-sans text-[13px] text-ink-2 hover:text-ink focus-visible:-outline-offset-2"
    >
      <ChevronsUpDown size={14} className="text-ink-3 group-hover:text-ink" />
      {label}
    </button>
  )
}
