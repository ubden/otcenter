import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { Failed } from '../../ui/Failed'
import { ISLAND } from './island'

/** The plant before its data is here, or when it does not come. */
export function Unready({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useI18n()
  return (
    <div className="relative h-full overflow-hidden">
      <div aria-hidden="true" className="plan-floor absolute inset-0 bg-size-[20px_20px]" />
      {error ? (
        <Failed error={error} onRetry={onRetry} className="relative h-full" />
      ) : (
        <div role="status" aria-label={t('loading')} className="absolute inset-x-4 top-4 flex gap-2 max-md:flex-wrap">
          <Bar className="w-54" />
          <Bar className="w-120 max-md:order-last max-md:w-full" />
          <Bar className="ml-auto w-48 max-md:w-32" />
        </div>
      )}
    </div>
  )
}

const Bar = ({ className }: { className: string }) => (
  <span className={cx(ISLAND, 'block h-11 p-1.5', className)}>
    <span className="skeleton block size-full rounded-[10px]" />
  </span>
)
