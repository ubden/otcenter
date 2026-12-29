import type { Entry } from '../../../api/queries'
import type { Job, LoadLook } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { DeviceArt } from '../../../ui/device'
import { type Half, halvesOf } from './state'

/** A program and the version of the history that holds it. */
export interface Named {
  number: number | null | undefined
  name: string
}

/** The stage beside the dialog: the board, and what each half of its memory holds. */
export function BoardStage({
  entry,
  device,
  old,
  next,
  job,
  look,
}: {
  entry: Entry | undefined
  device: string
  old: Named
  next: Named
  job: Job | undefined
  /** The board has just said what it runs. */
  look: LoadLook | undefined
}) {
  const [first, second] = halvesOf(job, look)
  const share = job?.total ? job.done / job.total : 0
  return (
    <div className="flex flex-1 flex-col justify-center gap-7 px-6 py-6 max-md:gap-0 max-md:py-4">
      <div className="flex flex-col items-center gap-4 max-md:hidden">
        <span className="look-device">
          <DeviceArt model={entry?.model} fit={{ w: 300, h: 210 }} />
        </span>
        <p className="font-medium">{device}</p>
      </div>
      <div className="flex flex-col gap-2">
        <MemoryHalf program={old} half={first} />
        <MemoryHalf program={next} half={second} share={share} />
      </div>
    </div>
  )
}

const ACTIVE: Half[] = ['runs', 'trial']

function MemoryHalf({ program, half, share }: { program: Named; half: Half; share?: number }) {
  const { t } = useI18n()
  const active = ACTIVE.includes(half)
  const empty = half === 'free' || half === 'gone' || half === 'dropped' || half === 'unused'
  return (
    <div
      className={cx(
        'relative overflow-hidden rounded-xl border px-3.5 py-2.5 transition-colors duration-300',
        active ? 'border-ink/60 bg-ink/10' : empty ? 'border-dashed border-ink/25' : 'border-ink/25',
      )}
    >
      {half === 'fetching' && (
        <span
          aria-hidden="true"
          className="absolute inset-0 origin-left bg-ink/16 transition-transform duration-700"
          style={{ transform: `scaleX(${share})` }}
        />
      )}
      <div className="relative flex items-center gap-3">
        <span className="w-8 shrink-0 text-lg font-semibold tabular-nums">
          {program.number ? `v${program.number}` : '?'}
        </span>
        <span className="min-w-0 flex-1">
          <span className={cx('block truncate', active ? 'font-medium' : 'text-ink-2')}>{program.name}</span>
          <span className="block text-[13px] text-ink-2">{t(`load_half_${half}`)}</span>
        </span>
        {active && <span aria-hidden="true" className="size-2.5 shrink-0 rounded-full bg-ok" />}
      </div>
    </div>
  )
}
