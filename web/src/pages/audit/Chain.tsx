import { RefreshCw } from 'lucide-react'
import { useAuditCheck } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote } from '../../ui/base'
import { Mark } from '../../ui/device'
import { useMoments } from '../log/time'

/** Whether the record is still what was written, what that means and what it does not. */
export function Chain({ newest, onShow }: { newest: number; onShow: (id: number) => void }) {
  const { t } = useI18n()
  const { on } = useMoments()
  const { data, error, isFetching, refetch, dataUpdatedAt } = useAuditCheck()
  const broken = data?.broken_at ?? null
  return (
    <section
      aria-busy={isFetching}
      className={cx(
        'grid items-center gap-x-10 gap-y-5 border-y py-6 lg:grid-cols-[minmax(0,1fr)_auto]',
        broken === null ? 'border-line' : 'border-fault',
      )}
    >
      {error ? (
        <ErrorNote error={error} onRetry={() => refetch()} />
      ) : (
        <div className="max-w-2xl">
          <h2 className="flex items-center gap-2.5 text-lg font-semibold">
            {data ? (
              <>
                <Mark c={broken === null ? 'ok' : 'fault'} size={18} />
                {broken === null ? t('audit_intact') : t('audit_broken', { id: broken })}
              </>
            ) : (
              t('audit_checking')
            )}
          </h2>
          <p className="mt-1.5 text-ink-2">
            {t(!data ? 'audit_checking_p' : broken === null ? 'audit_intact_p' : 'audit_broken_p')}
          </p>
          <p className="mt-1.5 text-[13px] text-ink-3">{t('audit_limits')}</p>
        </div>
      )}
      <div className="flex flex-col items-start gap-3 lg:items-end">
        <Links newest={newest} broken={broken} checked={!!data && !error} />
        <div className="flex flex-wrap items-center gap-2">
          {!!dataUpdatedAt && !error && (
            <span className="text-[13px] text-ink-3">{t('audit_checked', { when: on(dataUpdatedAt, true) })}</span>
          )}
          <Button small variant="quiet" disabled={isFetching} onClick={() => refetch()}>
            <RefreshCw size={14} className={isFetching ? 'animate-spin' : ''} />
            {t('audit_check')}
          </Button>
          {broken !== null && (
            <Button small onClick={() => onShow(broken)}>
              {t('audit_show', { id: broken })}
            </Button>
          )}
        </div>
      </div>
    </section>
  )
}

const W = 62
const STEP = 50

/** The end of the chain, or the place where it is broken, with the numbers of the records. Dotted until checked. */
function Links({ newest, broken, checked }: { newest: number; broken: number | null; checked: boolean }) {
  const last = broken === null ? newest : Math.min(newest, broken + 1)
  const ids = [3, 2, 1, 0].map((back) => last - back).filter((id) => id > 0)
  /** The chain gives way in front of the record that no longer fits. */
  const gap = (id: number) => (broken !== null && id >= broken ? 20 : 0)
  const x = (i: number, id: number) => 1.5 + i * STEP + gap(id)
  return (
    <svg
      width={ids.length * STEP + W - STEP + 23}
      height="34"
      aria-hidden="true"
      className="max-w-full text-ink-3 tabular-nums"
    >
      {ids.map((id, i) => (
        <g key={id} className={id === broken ? 'text-fault' : undefined}>
          <rect
            x={x(i, id)}
            y="4"
            width={W - 3}
            height="26"
            rx="13"
            fill="none"
            stroke="currentColor"
            strokeWidth={id === broken ? 2.5 : 1.75}
            strokeDasharray={!checked ? '1.5 4' : id === broken ? '7 4' : undefined}
          />
          <text
            x={x(i, id) + (W - 3) / 2}
            y="21"
            textAnchor="middle"
            fontSize="12"
            fontWeight={id === (broken ?? newest) ? 650 : 450}
            fill={id === broken ? 'currentColor' : 'var(--ink-2)'}
          >
            {id}
          </text>
        </g>
      ))}
    </svg>
  )
}
