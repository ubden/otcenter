import { ArrowLeftRight } from 'lucide-react'
import type { ReactNode } from 'react'
import { type Entry, familyName } from '../../api/queries'
import type { ConnectionResult, DeviceStatus } from '../../api/types'
import { useI18n } from '../../i18n'
import { DeviceArt, Mark, useReason } from '../../ui/device'
import { LiveDrawing } from '../../ui/LiveDrawing'
import { STAGE_ACTION } from '../../ui/stage'

/** What the test found, in the shape a drawing needs to light its lamps. */
export const statusOf = (r: ConnectionResult, at: number): DeviceStatus => ({
  device_id: '',
  ...r.health,
  latency_ms: r.latency_ms,
  identity: r.identity,
  error_kind: null,
  error_text: null,
  checked_at: at,
  last_seen: at,
  since: at,
  told: { faults: [], warnings: [], mode: r.health.mode },
})

/** The device beside its form: the chosen model, and what the connection test found on it. */
export function FormStage({
  entry,
  status,
  moving,
  onChange,
  children,
}: {
  entry: Entry | undefined
  /** Null while nothing is known: every lamp stays dark. */
  status: DeviceStatus | null
  moving: boolean
  onChange: () => void
  /** What the test says. */
  children: ReactNode
}) {
  const { t } = useI18n()
  const name = moving ? { viewTransitionName: 'library-model' } : undefined
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4 px-6 py-5 max-md:max-h-[42dvh] max-md:overflow-y-auto">
      <div className="flex items-center gap-4 md:min-h-0 md:flex-1 md:flex-col md:justify-center md:gap-7">
        {entry ? (
          <>
            <span className="md:hidden">
              <DeviceArt model={entry.model} status={status} fit={{ w: 96, h: 84 }} />
            </span>
            <div className="max-md:hidden" style={name}>
              <LiveDrawing model={entry.model} status={status} fit={{ w: 370, h: 300, max: 2.4 }} lampList />
            </div>
          </>
        ) : (
          <DeviceArt model={undefined} />
        )}
        <div className="min-w-0 flex-1 md:flex-none md:text-center">
          <p className="text-xl leading-tight font-semibold">{entry?.model.name ?? '?'}</p>
          <p className="mt-0.5 text-[13px] text-ink-2">
            {entry && [entry.vendor.name, familyName(entry)].filter(Boolean).join(' · ')}
          </p>
          <button type="button" onClick={onChange} className={`${STAGE_ACTION} mt-3`}>
            <ArrowLeftRight size={16} />
            {t('form_change')}
          </button>
        </div>
      </div>
      <div aria-live="polite" className="md:min-h-28">
        {children}
      </div>
    </div>
  )
}

/** The answer of the device in words. */
export function TestResult({ status, driver }: { status: DeviceStatus; driver: string | null }) {
  const { t, text } = useI18n()
  const reason = useReason()
  const id = status.identity
  const reachOnly = driver === 'tcp' || driver === 'ping'
  const said = [id?.vendor, id?.model, id?.order_code, id?.firmware].filter(Boolean).join(' · ')
  return (
    <div className="flex items-start gap-2.5 border-t border-ink/12 pt-4">
      <Mark c={status.condition} className="mt-1" />
      <div className="min-w-0">
        <p className="font-medium">
          {t(driver === 'tcp' ? 'test_port' : driver === 'ping' ? 'test_ping' : 'test_ok')}
          {!reachOnly && status.mode !== 'unknown' && ` · ${t(`m_${status.mode}`)}`}
          <span className="ml-2 font-normal text-ink-3 tabular-nums">{Math.max(1, status.latency_ms ?? 1)} ms</span>
        </p>
        {status.diagnostics.map((d) => (
          <p key={d.code} className="text-[13px] text-ink-2">
            {text(d.text)}
          </p>
        ))}
        {!status.diagnostics.length && reason(status)}
        {said && <p className="text-[13px] break-words text-ink-2">{said}</p>}
      </div>
    </div>
  )
}
