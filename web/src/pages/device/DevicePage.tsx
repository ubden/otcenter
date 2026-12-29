import { Pencil, RefreshCw, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router'
import { api } from '../../api/client'
import {
  familyName,
  fullName,
  useAreas,
  useCan,
  useChange,
  useDevices,
  useDrivers,
  useEvents,
  useLibrary,
  useStatuses,
} from '../../api/queries'
import type { Device, DeviceStatus } from '../../api/types'
import { useI18n } from '../../i18n'
import { fold } from '../../text'
import { Button, Confirm, Empty, Panel, Tabs } from '../../ui/base'
import { DeviceArt, Mark, StateLabel, shown } from '../../ui/device'
import { EventRow } from '../Events'
import { ModelDetails } from '../Library'
import { DeviceForm } from './DeviceForm'
import { HistoryTab } from './HistoryTab'
import { ResponseChart } from './ResponseChart'
import { hasScreen, ScreenTab } from './ScreenTab'

type Tab = 'status' | 'screen' | 'history' | 'connection' | 'model'

export function DevicePage() {
  const { id = '' } = useParams()
  const { t, ago, error: errorText } = useI18n()
  const go = useNavigate()
  const [params, setParams] = useSearchParams()
  const tab = (params.get('sekme') ?? 'status') as Tab
  const devices = useDevices().data
  const device = devices?.find((d) => d.id === id)
  const status = useStatuses().get(id)
  const lib = useLibrary()
  const areas = useAreas().data ?? []
  const engineer = useCan('engineer')
  const operator = useCan('operator')
  const [editing, setEditing] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const check = useChange(() => api<DeviceStatus>('POST', `/devices/${id}/check`), 'status')
  const remove = useChange(() => api('DELETE', `/devices/${id}`), 'devices', 'placements')

  if (!devices || !lib.ready) return <p className="p-6 text-ink-3">{t('loading')}</p>
  if (!device) {
    return (
      <Empty title={t('err_not_found')}>
        <Link to="/cihazlar" className="text-accent hover:underline">
          {t('nav_devices')}
        </Link>
      </Empty>
    )
  }
  const entry = lib.byId.get(device.model_id)
  const c = shown(device, status)
  const area = areas.find((a) => a.id === device.area_id)

  return (
    <>
      <header className="flex flex-wrap items-center gap-6 border-b border-line bg-panel px-5 pt-5 pb-5">
        <div className="grid h-44 w-56 shrink-0 place-items-center rounded-lg bg-raised p-3 max-sm:w-full">
          <span style={{ viewTransitionName: `device-${device.id}` }}>
            <DeviceArt model={entry?.model} status={status ?? null} fit={{ w: 200, h: 152, max: 1.6 }} />
          </span>
        </div>
        <div className="min-w-60 flex-1">
          <p className="text-[13px] text-ink-3">
            <Link to={`/fabrika?bolum=${device.area_id}`} className="hover:underline">
              {area?.name}
            </Link>
            {device.asset_tag && ` · ${device.asset_tag}`}
          </p>
          <h1 className="text-2xl font-semibold tracking-tight">{device.name}</h1>
          <p className="text-ink-2">
            {entry ? [fullName(entry), familyName(entry)].filter(Boolean).join(' · ') : device.model_id}
          </p>
          <p className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1">
            <StateLabel c={c} className="text-base" />
            {status && status.mode !== 'unknown' && c !== 'offline' && <span>{t(`m_${status.mode}`)}</span>}
            {status?.latency_ms != null && <span className="text-ink-2 tabular-nums">{status.latency_ms} ms</span>}
            {status && <span className="text-ink-3">{t('checked', { t: ago(status.checked_at) })}</span>}
          </p>
          {status?.error_kind && (
            <p className="mt-1 text-[13px] text-ink-2" title={status.error_text ?? undefined}>
              {t(`err_device_${status.error_kind}`)}
              {c === 'offline' && ` ${t('last_seen')}: ${status.last_seen ? ago(status.last_seen) : t('never_seen')}.`}
            </p>
          )}
          {check.error && <p className="mt-1 text-[13px] text-fault">{errorText(check.error)}</p>}
        </div>
        <div className="flex flex-wrap gap-2 self-start">
          {operator && c !== 'none' && (
            <Button busy={check.isPending} onClick={() => check.mutate()}>
              <RefreshCw size={15} className={check.isPending ? 'animate-spin' : ''} />
              {t('check_now')}
            </Button>
          )}
          {engineer && (
            <>
              <Button onClick={() => setEditing(true)}>
                <Pencil size={15} />
                {t('edit')}
              </Button>
              <Button
                variant="quiet"
                aria-label={t('delete_device')}
                title={t('delete_device')}
                onClick={() => setDeleting(true)}
              >
                <Trash2 size={16} />
              </Button>
            </>
          )}
        </div>
      </header>
      <div className="bg-panel px-5">
        <Tabs<Tab>
          value={tab}
          onChange={(v) => setParams({ sekme: v }, { replace: true })}
          tabs={[
            { value: 'status', label: t('tab_status') },
            ...(hasScreen(entry) ? [{ value: 'screen' as const, label: t('tab_screen') }] : []),
            { value: 'history', label: t('tab_history') },
            { value: 'connection', label: t('tab_connection') },
            { value: 'model', label: t('tab_model') },
          ]}
        />
      </div>
      <div className="p-5">
        {tab === 'status' && <StatusTab device={device} status={status} picked={entry && fullName(entry)} />}
        {tab === 'screen' && <ScreenTab device={device} entry={entry} />}
        {tab === 'history' && <HistoryTab device={device} />}
        {tab === 'connection' && <ConnectionTab device={device} />}
        {tab === 'model' && entry && (
          <Panel className="max-w-4xl p-5">
            <ModelDetails entry={entry} />
          </Panel>
        )}
      </div>
      {editing && <DeviceForm device={device} onClose={() => setEditing(false)} />}
      {deleting && (
        <Confirm
          title={t('delete_device')}
          text={t('delete_device_q', { name: device.name })}
          action={t('delete')}
          busy={remove.isPending}
          error={remove.error ? errorText(remove.error) : undefined}
          onClose={() => setDeleting(false)}
          onConfirm={() => remove.mutate(undefined, { onSuccess: () => go('/cihazlar') })}
        />
      )}
    </>
  )
}

const IDENTITY = ['vendor', 'model', 'order_code', 'serial', 'firmware', 'hardware', 'name'] as const

/** True when the name the device gives for itself does not fit the chosen model. */
function differs(seen: string, picked: string) {
  const plain = (s: string) => fold(s).replace(/[^a-z0-9]/g, '')
  const numbers = seen.match(/\d{3,}/g) ?? []
  return numbers.length > 0 && !numbers.some((x) => plain(picked).includes(x))
}

function StatusTab({ device, status, picked }: { device: Device; status?: DeviceStatus; picked?: string }) {
  const { t, text } = useI18n()
  const events = useEvents(device.id, 20).data ?? []
  const id = status?.identity
  const facts = IDENTITY.map((k) => [k, id?.[k]] as const).filter(([, v]) => v)
  return (
    <div className="grid items-start gap-4 xl:grid-cols-[1fr_420px]">
      <div className="flex min-w-0 flex-col gap-4">
        <Panel title={t('findings')}>
          {status?.diagnostics.length ? (
            <ul className="divide-y divide-line">
              {status.diagnostics.map((d) => (
                <li key={d.code} className="flex items-start gap-3 px-4 py-2.5">
                  <Mark
                    c={d.severity === 'fault' ? 'fault' : d.severity === 'warning' ? 'warning' : 'ok'}
                    className="mt-1"
                  />
                  <span className="flex-1">{text(d.text)}</span>
                  <code className="font-mono text-[13px] text-ink-3">{d.code}</code>
                </li>
              ))}
            </ul>
          ) : (
            <p className="px-4 py-4 text-ink-2">{status?.last_seen ? t('findings_none') : t('never_seen')}</p>
          )}
        </Panel>
        <Panel title={`${t('response_time')}, ${t('last_24h').toLocaleLowerCase()}`}>
          <ResponseChart device={device.id} />
        </Panel>
        <Panel title={t('nav_events')}>
          {events.length ? (
            <ul className="divide-y divide-line">
              {events.map((e) => (
                <EventRow key={e.id} e={e} hideDevice />
              ))}
            </ul>
          ) : (
            <p className="px-4 py-4 text-ink-2">{t('events_none')}</p>
          )}
        </Panel>
      </div>
      <div className="flex min-w-0 flex-col gap-4">
        <Panel title={t('identity')}>
          {facts.length ? (
            <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-1.5 px-4 py-3">
              {facts.map(([k, v]) => (
                <div key={k} className="contents">
                  <dt className="text-ink-3">{t(`id_${k}`)}</dt>
                  <dd className="break-words">{v}</dd>
                </div>
              ))}
            </dl>
          ) : (
            <p className="px-4 py-4 text-ink-2">{t('identity_none')}</p>
          )}
          {id?.model && picked && differs(id.model, picked) && (
            <p className="flex gap-2 border-t border-line bg-warn-soft px-4 py-2.5 text-[13px]">
              <Mark c="warning" className="mt-0.5" />
              {t('model_mismatch', { seen: id.model, picked })}
            </p>
          )}
        </Panel>
        {!!status?.metrics.length && (
          <Panel title={t('metrics')}>
            <dl className="grid grid-cols-[1fr_auto] gap-x-6 gap-y-1.5 px-4 py-3">
              {status.metrics.map((m) => (
                <div key={m.id} className="contents">
                  <dt className="text-ink-2">{text(m.label)}</dt>
                  <dd className="text-right tabular-nums">
                    {m.value} {m.unit}
                  </dd>
                </div>
              ))}
            </dl>
          </Panel>
        )}
      </div>
    </div>
  )
}

function ConnectionTab({ device }: { device: Device }) {
  const { t, text } = useI18n()
  const driver = useDrivers().data?.find((d) => d.id === device.driver)
  const rows: [string, string | undefined][] = [
    [t('protocol'), driver?.name ?? t('no_monitoring')],
    [t('host'), device.host],
    [t('port'), driver?.default_port ? String(device.port ?? driver.default_port) : undefined],
    ...((driver?.options ?? []).map((o) => [
      text(o.label),
      (device.options as Record<string, string>)[o.key] ?? o.default,
    ]) as [string, string][]),
    [t('device_user'), device.username],
    [t('device_password'), device.has_password ? '••••••••' : undefined],
    [t('poll'), driver && `${device.poll_seconds} ${t('seconds')}`],
    [t('note'), device.note],
  ]
  return (
    <Panel className="max-w-2xl">
      <dl className="grid grid-cols-[auto_1fr] gap-x-8 gap-y-2 p-4">
        {rows.map(([k, v]) =>
          v ? (
            <div key={k} className="contents">
              <dt className="text-ink-3">{k}</dt>
              <dd>{v}</dd>
            </div>
          ) : null,
        )}
      </dl>
      <p className="border-t border-line px-4 py-2.5 text-[13px] text-ink-2">{t('read_only_note')}</p>
    </Panel>
  )
}
