import type { ReactNode } from 'react'
import { familyName } from '../../api/queries'
import { isProgram, MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import type { Row as Device } from '../../pages/devices/rows'
import { cx } from '../base'
import { DeviceArt, Mark, STATE_COLOR, StateLabel, URGENCY, useReason } from '../device'
import { StageSurface } from '../stage'
import { type Found, type Result, useDeviceCommands } from './useResults'

const ROOM = { w: 292, h: 226 }

/** The chosen result on a stage, with what one wants to know before opening it. */
export function Preview({ result, onRun }: { result: Result | undefined; onRun: (r: Found) => void }) {
  return (
    <StageSurface morph={false} className="w-85 shrink-0 max-lg:hidden">
      {result && (
        <div key={result.id} className="stage-in relative z-2 flex h-full flex-col">
          <Picture result={result} />
          <div className="flex min-h-0 flex-1 flex-col px-6 pb-6">
            <p className="text-[19px] leading-snug font-semibold tracking-[-0.01em] [overflow-wrap:anywhere]">
              {result.device?.d.name ?? result.title}
            </p>
            <About result={result} />
            {result.device && <Commands device={result.device} onRun={onRun} />}
          </div>
        </div>
      )}
    </StageSurface>
  )
}

function Picture({ result: { device, entry, area, icon: Icon } }: { result: Result }) {
  const model = (device?.entry ?? entry)?.model
  if (area?.devices.length) return <AreaRail devices={area.devices} />
  return (
    <div className="relative grid h-70 shrink-0 place-items-center">
      <span aria-hidden="true" className="din-rail absolute inset-x-0 h-4" />
      {model ? (
        <span className="stage-device relative">
          <DeviceArt model={model} status={device ? (device.s ?? null) : undefined} fit={{ ...ROOM, max: 1.6 }} />
        </span>
      ) : (
        Icon && (
          <span className="relative grid size-20 place-items-center rounded-full bg-ink text-panel">
            <Icon size={30} strokeWidth={1.6} />
          </span>
        )
      )}
    </div>
  )
}

/** The first devices of an area side by side, as large as the narrow stage allows. */
function AreaRail({ devices }: { devices: Device[] }) {
  const models = devices.flatMap((r) => (r.entry ? [{ r, size: r.entry.model.size }] : [])).slice(0, 4)
  const wide = models.reduce((sum, x) => sum + x.size.width + 2 * MARGIN, 0)
  const tall = Math.max(...models.map((x) => x.size.height + 2 * MARGIN))
  const scale = Math.min(1.6, (ROOM.w - (models.length - 1) * 12) / wide, ROOM.h / tall)
  return (
    <div className="relative flex h-70 shrink-0 items-center justify-center gap-3">
      <span aria-hidden="true" className="din-rail absolute inset-x-0 h-4" />
      {models.map(({ r }) => (
        <span key={r.d.id} className="stage-device relative">
          <DeviceArt model={r.entry?.model} status={r.s ?? null} scale={scale} />
        </span>
      ))}
    </div>
  )
}

function About({ result: { device, area, entry, sub } }: { result: Result }) {
  const { t, ago } = useI18n()
  const reason = useReason()
  if (device) {
    const why = reason(device.s)
    return (
      <>
        <StateLabel c={device.c} className="mt-1.5" />
        {why && <p className={cx('mt-1 line-clamp-2 text-[13px]', STATE_COLOR[device.c])}>{why}</p>}
        <Lines>
          <Line label={t('area')}>{device.area}</Line>
          {device.address && (
            <Line label={t('address')}>
              <span className="font-mono text-xs">{device.address}</span>
            </Line>
          )}
          {device.backupAt !== undefined && (
            <Line label={t('last_backup')}>{device.backupAt ? ago(device.backupAt) : t('backup_state_none')}</Line>
          )}
        </Lines>
      </>
    )
  }
  if (area)
    return (
      <ul className="mt-3 flex flex-col gap-1.5 text-[13px] text-ink-2">
        {URGENCY.map((c) => ({ c, n: area.devices.filter((r) => r.c === c).length }))
          .filter((x) => x.n)
          .map(({ c, n }) => (
            <li key={c} className="flex items-center gap-2">
              <Mark c={c} />
              <span className="tabular-nums">{n}</span>
              {t(`c_${c}`)}
            </li>
          ))}
        {!area.devices.length && <li>{t('overview_n_devices', { n: 0 })}</li>}
      </ul>
    )
  if (entry) {
    const { size, order_code } = entry.model
    return (
      <>
        <p className="mt-1 text-[13px] text-ink-2">{familyName(entry)}</p>
        <Lines>
          {order_code && (
            <Line label={t('id_order_code')}>
              <span className="font-mono text-xs">{order_code}</span>
            </Line>
          )}
          {!isProgram(entry.model) && (
            <Line label={t('dims')}>
              {[size.width, size.height, size.depth].filter(Boolean).join(' × ')} mm
              {!size.confirmed && ` (${t('dims_guess')})`}
            </Line>
          )}
        </Lines>
      </>
    )
  }
  return sub ? <p className="mt-1.5 text-[13px] text-ink-2">{sub}</p> : null
}

const Lines = ({ children }: { children: ReactNode }) => (
  <dl className="mt-4 flex flex-col gap-2 border-t border-ink/12 pt-4 text-[13px]">{children}</dl>
)

function Line({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex justify-between gap-4">
      <dt className="shrink-0 text-ink-3">{label}</dt>
      <dd className="min-w-0 truncate text-right text-ink-2">{children}</dd>
    </div>
  )
}

function Commands({ device, onRun }: { device: Device; onRun: (r: Found) => void }) {
  const list = useDeviceCommands()(device)
  return (
    <div className="mt-auto flex flex-wrap gap-1.5 pt-4">
      {list.map((x) => (
        <button
          key={x.id}
          type="button"
          onClick={() => onRun(x)}
          className="inline-flex h-8 items-center gap-1.5 rounded-full bg-ink/10 px-3 text-[13px] font-medium transition-colors hover:bg-ink/18"
        >
          {x.icon && <x.icon size={14} />}
          {x.title.split(':')[0]}
        </button>
      ))}
    </div>
  )
}
