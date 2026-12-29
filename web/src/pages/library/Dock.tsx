import { ArrowUp, Columns2, Plus } from 'lucide-react'
import type { Entry } from '../../api/queries'
import { MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { STAGE_ACTION, STAGE_PRIMARY } from '../../ui/stage'
import { MOST } from './Compare'
import { useFacts } from './facts'

/** While the stage is out of sight, the chosen models stay at hand at the bottom of the page. */
export function Dock({
  list,
  comparing,
  full,
  open,
  moving,
  onRaise,
  onCompare,
  onAdd,
}: {
  list: Entry[]
  comparing: boolean
  /** Somebody chose one more than fit. */
  full: boolean
  open: boolean
  moving?: string
  onRaise: () => void
  onCompare: () => void
  onAdd?: () => void
}) {
  const { t } = useI18n()
  const facts = useFacts()
  const tallest = Math.max(1, ...list.map((e) => e.model.size.height + 2 * MARGIN))
  const widest = Math.max(1, ...list.map((e) => e.model.size.width + 2 * MARGIN))
  const scale = Math.min(0.6, 52 / tallest, (comparing ? 74 : 92) / widest)
  const one = list[0]
  const known = one && facts(one)
  return (
    <div
      inert={!open}
      data-theme="dark"
      className={cx(
        'stage pointer-events-auto sticky bottom-3 z-10 mx-3 flex items-center gap-3 rounded-2xl py-2.5 pr-3 pl-4 shadow-pop transition-[transform,opacity] duration-300 ease-[cubic-bezier(0.2,0.8,0.2,1)] sm:mx-6 sm:gap-5',
        !open && 'translate-y-[calc(100%+20px)] opacity-0',
      )}
    >
      <span className={cx('flex h-14 shrink-0 items-center gap-3', full && 'max-sm:hidden')}>
        {list.map((e) => (
          <span key={e.model.id} style={moving === e.model.id ? { viewTransitionName: 'library-model' } : undefined}>
            <DeviceArt model={e.model} scale={scale} />
          </span>
        ))}
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate font-semibold">
          {comparing ? (
            <>
              <span className="sm:hidden" aria-hidden="true">
                {list.length} / {MOST}
              </span>
              <span className="max-sm:sr-only">{t('compare_n', { n: list.length })}</span>
            </>
          ) : (
            one?.model.name
          )}
        </span>
        <span className={cx('block text-[13px] text-ink-2', full ? 'leading-snug' : 'truncate')}>
          {comparing
            ? full
              ? t('compare_full')
              : list.map((e) => e.model.name).join(', ')
            : known && [one.vendor.name, known.dims, known.screen, known.io].filter(Boolean).join(' · ')}
        </span>
      </span>
      {!comparing && (
        <button type="button" className={cx(STAGE_ACTION, 'max-lg:hidden')} onClick={onCompare}>
          <Columns2 size={16} />
          {t('compare')}
        </button>
      )}
      {!comparing && onAdd && (
        <button type="button" className={cx(STAGE_ACTION, 'max-lg:hidden')} onClick={onAdd}>
          <Plus size={16} />
          {t('lib_add')}
        </button>
      )}
      <button
        type="button"
        className={cx(STAGE_PRIMARY, 'max-sm:w-10 max-sm:justify-center max-sm:px-0')}
        onClick={onRaise}
      >
        <ArrowUp size={16} />
        <span className="max-sm:sr-only">{t(comparing ? 'compare_raise' : 'lib_raise')}</span>
      </button>
    </div>
  )
}
