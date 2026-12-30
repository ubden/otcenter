import type { DataFile } from '../../../api/types'
import { cx } from '../../../ui/base'
import { along } from './state'

/** When a file changed, on the same stretch of time as its neighbours. The words stand beside it. */
export function ChangeLine({ file, from, to }: { file: DataFile; from: number; to: number }) {
  const place = (at: number) => `${along(at, from, to) * 100}%`
  const first = file.dates.at(-1) ?? to
  const end = file.gone_at ?? to
  // More of them are kept than the line knows about.
  const cut = file.contents > file.dates.length
  return (
    <span aria-hidden="true" className="relative block h-4">
      <span
        className="absolute top-1/2 h-0.5 -translate-y-1/2 rounded-full bg-line-strong"
        style={{ left: cut ? 0 : place(first), right: `${100 - along(end, from, to) * 100}%` }}
      />
      {/* The newest lies on top. */}
      {file.dates.toReversed().map((at, i, all) => (
        <span
          key={at}
          className={cx(
            'absolute top-1/2 -translate-1/2 rounded-full',
            i === all.length - 1 ? 'size-2.5 bg-ink' : 'size-1.5 bg-ink-3 ring-2 ring-sheet',
          )}
          style={{ left: place(at) }}
        />
      ))}
      {file.gone_at !== null && (
        <span className="absolute top-1/2 h-3 w-0.5 -translate-1/2 bg-ink-3" style={{ left: place(file.gone_at) }} />
      )}
    </span>
  )
}
