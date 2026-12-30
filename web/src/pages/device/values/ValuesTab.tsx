import type { Device, DeviceStatus, Model } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { ErrorNote, Facts, Heading } from '../../../ui/base'
import { shown } from '../../../ui/device'
import { LiveDrawing } from '../../../ui/LiveDrawing'
import { StageSurface } from '../../../ui/stage'
import { useReadings, Values } from './Values'

/** The last words of a sensor, a plug or a relay that speaks when it wants to. */
export function ValuesTab({ device, status, model }: { device: Device; status?: DeviceStatus; model?: Model }) {
  const { t, text, ago, when, locale } = useI18n()
  const { flags, values, own, heard, error } = useReadings(device, status)
  const amount = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 })
  const stale = !!error || shown(device, status) === 'offline'
  const empty = !flags.length && !values.length
  return (
    <div className="flex flex-col gap-10">
      {!!error && <ErrorNote error={error} />}
      <StageSurface morph={false} className="rounded-2xl px-6 py-10 sm:px-10">
        <div className="relative z-2 grid items-center gap-x-14 gap-y-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)]">
          {model && <LiveDrawing model={model} status={status ?? null} fit={{ w: 340, h: 300, max: 4 }} />}
          <div className="min-w-0">
            {empty ? (
              <p className="max-w-md text-ink-2">{t('values_none')}</p>
            ) : (
              <Values flags={flags} values={values} stale={stale} large />
            )}
            <p className="mt-10 border-t border-ink/12 pt-4 text-ink-2">
              {t(heard ? 'values_heard' : 'values_heard_unknown', { t: heard ? ago(heard) : '' })}
              {heard && <span className="ml-2 text-[13px] text-ink-3 tabular-nums">{when(heard)}</span>}
            </p>
          </div>
        </div>
      </StageSurface>
      {own.length > 0 && (
        <section className="max-w-2xl">
          <Heading>{t('values_own')}</Heading>
          <Facts
            rows={own.map((m) => [
              text(m.label),
              <span key={m.id} className="font-medium tabular-nums">{`${amount.format(m.value)} ${m.unit}`}</span>,
            ])}
          />
        </section>
      )}
      <p className="max-w-prose text-[13px] text-ink-2">{t('values_note')}</p>
    </div>
  )
}
