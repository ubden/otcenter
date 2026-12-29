import { ArrowLeft, Pencil, Server, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router'
import { api } from '../../api/client'
import {
  type Entry,
  fullName,
  useCan,
  useChange,
  useDevices,
  useDrivers,
  useLibrary,
  useRetry,
  useStatuses,
} from '../../api/queries'
import type { Device, DeviceStatus } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { fold } from '../../text'
import { Button, Confirm, cx, Empty, Facts, Heading, IconButton, Loading, Tabs } from '../../ui/base'
import { DeviceArt, Mark, type Shown, shown } from '../../ui/device'
import { Failed } from '../../ui/Failed'
import { StageLoading, StageSurface } from '../../ui/stage'
import { Timeline } from '../../ui/Timeline'
import { ModelDetails } from '../Library'
import { CardsTab, useHasCards } from './cards/CardsTab'
import { DeviceForm } from './DeviceForm'
import { DeviceHero } from './DeviceHero'
import { HistoryTab } from './HistoryTab'
import { PinsTab, useReadsPins } from './pins/PinsTab'
import { ResponseChart } from './ResponseChart'
import { hasScreen, ScreenTab } from './ScreenTab'

const TABS = ['status', 'pins', 'screen', 'history', 'cards', 'connection', 'model'] as const
type Tab = (typeof TABS)[number]

export function DevicePage() {
  const { id = '' } = useParams()
  const { t, error: errorText } = useI18n()
  const go = useNavigate()
  const [params, setParams] = useSearchParams()
  const tab = TABS.find((x) => x === params.get('sekme')) ?? 'status'
  const { data: devices, error } = useDevices()
  const retry = useRetry()
  const device = devices?.find((d) => d.id === id)
  const status = useStatuses().get(id)
  const lib = useLibrary()
  const engineer = useCan('engineer')
  const readsPins = useReadsPins(device)
  const hasCards = useHasCards(device, device && lib.byId.get(device.model_id))
  const [editing, setEditing] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const remove = useChange(() => api('DELETE', `/devices/${id}`), 'devices', 'placements')

  if (!devices || !lib.ready) {
    const failed = error ?? lib.error
    if (failed) return <Failed error={failed} onRetry={retry} />
    return (
      <>
        <StageLoading className={tab === 'status' ? 'min-h-[500px]' : 'min-h-52'} />
        <Loading />
      </>
    )
  }
  if (!device) {
    return (
      <Empty title={t('err_not_found')}>
        <Link to="/cihazlar" className="font-medium text-accent hover:underline">
          {t('look_close')}
        </Link>
      </Empty>
    )
  }
  const entry = lib.byId.get(device.model_id)
  // Opened from a link of its own, there is nothing in OTCenter to go back to.
  const back = () => (window.history.state?.idx ? go(-1) : go('/cihazlar'))

  return (
    <>
      <StageSurface>
        <div className="relative z-2 flex flex-col px-5 pt-4 sm:px-8">
          <div className="mb-3 flex items-center gap-1">
            <Button variant="quiet" className="-ml-3" onClick={back}>
              <ArrowLeft size={16} />
              {t('back')}
            </Button>
            {engineer && (
              <span className="ml-auto flex gap-1">
                <Button variant="quiet" onClick={() => setEditing(true)}>
                  <Pencil size={15} />
                  {t('edit')}
                </Button>
                <IconButton label={t('delete_device')} className="size-9" onClick={() => setDeleting(true)}>
                  <Trash2 size={16} />
                </IconButton>
              </span>
            )}
          </div>
          <DeviceHero device={device} status={status} entry={entry} compact={tab !== 'status'} />
          <div className="mt-7 -mx-3.5">
            <Tabs<Tab>
              value={tab}
              onChange={(v) => setParams({ sekme: v }, { replace: true, viewTransition: true })}
              tabs={[
                { value: 'status', label: t('tab_status') },
                ...(readsPins ? [{ value: 'pins' as const, label: t('tab_pins') }] : []),
                ...(hasScreen(entry) ? [{ value: 'screen' as const, label: t('tab_screen') }] : []),
                { value: 'history', label: t('tab_history') },
                ...(hasCards ? [{ value: 'cards' as const, label: t('tab_cards') }] : []),
                { value: 'connection', label: t('tab_connection') },
                { value: 'model', label: t('tab_model') },
              ]}
            />
          </div>
        </div>
      </StageSurface>
      <div role="tabpanel" aria-label={t(`tab_${tab}`)} className="px-5 py-8 sm:px-8">
        {tab === 'status' && <StatusTab device={device} status={status} picked={entry && fullName(entry)} />}
        {tab === 'pins' && <PinsTab key={device.id} device={device} status={status} model={entry?.model} />}
        {tab === 'screen' && <ScreenTab device={device} entry={entry} />}
        {tab === 'history' && <HistoryTab device={device} />}
        {tab === 'cards' && <CardsTab key={device.id} device={device} entry={entry} />}
        {tab === 'connection' && <ConnectionTab device={device} status={status} entry={entry} />}
        {tab === 'model' && entry && (
          <div className="max-w-4xl">
            <ModelDetails entry={entry} />
          </div>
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

/** What an empty list of findings means depends on whether OTCenter could look. */
const NO_FINDINGS = {
  ok: 'findings_none',
  warning: 'findings_none',
  fault: 'findings_none',
  reachable: 'findings_unseen',
  offline: 'findings_silent',
  unknown: 'c_unknown',
  none: 'findings_unwatched',
} as const satisfies Record<Shown, Key>

/** True when the name the device gives for itself does not fit the chosen model. */
function differs(seen: string, picked: string) {
  const plain = (s: string) => fold(s).replace(/[^a-z0-9]/g, '')
  const numbers = seen.match(/\d{3,}/g) ?? []
  return numbers.length > 0 && !numbers.some((x) => plain(picked).includes(x))
}

function StatusTab({ device, status, picked }: { device: Device; status?: DeviceStatus; picked?: string }) {
  const { t, text, duration, locale } = useI18n()
  const amount = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 })
  const c = shown(device, status)
  const id = status?.identity
  const facts = IDENTITY.map((k) => [t(`id_${k}`), id?.[k]] as [string, string | null | undefined]).filter(([, v]) => v)
  return (
    <div className="grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
      <div className="flex min-w-0 flex-col gap-12">
        <section>
          <Heading>{t('findings')}</Heading>
          {status?.diagnostics.length ? (
            <ul className="divide-y divide-line border-y border-line">
              {status.diagnostics.map((d) => (
                <li key={d.code} className="flex items-start gap-3 py-3">
                  <Mark
                    c={d.severity === 'fault' ? 'fault' : d.severity === 'warning' ? 'warning' : 'ok'}
                    size={16}
                    className="mt-0.5"
                  />
                  <span className="flex-1 font-medium">{text(d.text)}</span>
                  <code className="font-mono text-[13px] text-ink-3">{d.code}</code>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-ink-2">{t(NO_FINDINGS[c])}</p>
          )}
        </section>
        <section>
          <Heading>{`${t('response_time')}, ${t('last_24h').toLocaleLowerCase()}`}</Heading>
          <ResponseChart device={device.id} />
        </section>
        <section>
          <Heading>{t('nav_events')}</Heading>
          <Timeline device={device.id} limit={20} />
        </section>
      </div>
      <div className="flex min-w-0 flex-col gap-12">
        <section>
          <Heading>{t('identity')}</Heading>
          {facts.length ? (
            <Facts rows={facts} />
          ) : (
            <p className="text-ink-2">
              {t(status?.last_seen ? 'identity_none' : c === 'none' ? 'findings_unwatched' : 'identity_unseen')}
            </p>
          )}
          {id?.model && picked && differs(id.model, picked) && (
            <p className="mt-4 flex gap-2.5 rounded-xl bg-warn-soft px-4 py-3 text-[13px]">
              <Mark c="warning" className="mt-0.5" />
              {t('model_mismatch', { seen: id.model, picked })}
            </p>
          )}
        </section>
        {!!status?.metrics.length && (
          <section>
            <Heading>{t('metrics')}</Heading>
            <Facts
              rows={status.metrics.map((m) => [
                text(m.label),
                <span key={m.id} className="font-medium tabular-nums">
                  {m.unit === 's' && m.value >= 60 ? duration(m.value * 1000) : `${amount.format(m.value)} ${m.unit}`}
                </span>,
              ])}
            />
          </section>
        )}
      </div>
    </div>
  )
}

function ConnectionTab({ device, status, entry }: { device: Device; status?: DeviceStatus; entry?: Entry }) {
  const { t, text } = useI18n()
  const drivers = useDrivers().data ?? []
  const driver = drivers.find((d) => d.id === device.driver)
  const second = device.program && drivers.find((d) => d.id === device.program?.driver)
  const port = driver?.default_port ? (device.port ?? driver.default_port) : undefined
  const rows: [string, string | undefined][] = [
    [t('protocol'), driver?.name ?? t('no_monitoring')],
    [t('host'), device.host],
    [t('port'), port ? String(port) : undefined],
    ...((driver?.options ?? []).map((o) => [
      text(o.label),
      (device.options as Record<string, string>)[o.key] ?? o.default,
    ]) as [string, string][]),
    [t('device_user'), device.username],
    [t('device_password'), device.has_password ? '••••••••' : undefined],
    [t('poll'), driver && `${device.poll_seconds} ${t('seconds')}`],
    [t('program_way'), second ? `${second.name} :${device.program?.port ?? second.default_port}` : undefined],
    [t('program_user'), device.program?.username],
    [t('note'), device.note],
  ]
  const c = shown(device, status)
  const answers = c !== 'none' && c !== 'offline' && c !== 'unknown'
  return (
    <div className="max-w-4xl">
      <section aria-label={t('path_title')} className="mb-12 flex items-center gap-5 py-4 sm:gap-7">
        <span className="flex shrink-0 flex-col items-center gap-2 text-[13px] font-medium">
          <span className="grid size-16 place-items-center rounded-2xl bg-ink text-panel">
            <Server size={26} strokeWidth={1.6} />
          </span>
          OTCenter
        </span>
        <span className="min-w-0 flex-1 text-center">
          <span className="block font-medium text-balance">
            {driver?.name ?? t('no_monitoring')}
            {port ? <span className="font-mono text-[13px] whitespace-nowrap text-ink-3"> :{port}</span> : null}
          </span>
          <span
            className={cx(
              'relative my-2.5 block h-0.5',
              answers ? 'bg-line-strong' : cx('dashed-line', c === 'offline' ? 'text-offline' : 'text-line-strong'),
            )}
          >
            {answers && (
              <span
                key={status?.checked_at}
                className="pulse absolute top-1/2 size-2.5 -translate-1/2 rounded-full bg-accent opacity-0"
              />
            )}
          </span>
          <span className={cx('block text-[13px]', c === 'offline' ? 'font-medium text-offline' : 'text-ink-2')}>
            {c === 'none'
              ? t('path_none')
              : answers && status?.latency_ms != null
                ? t('path_answers', { ms: Math.max(1, status.latency_ms) })
                : t(c === 'offline' ? 'path_silent' : `c_${c}`)}
          </span>
        </span>
        <span className="flex shrink-0 flex-col items-center gap-2 text-[13px]">
          <span className="grid min-h-16 place-items-center">
            <DeviceArt model={entry?.model} status={status ?? null} fit={{ w: 130, h: 96 }} />
          </span>
          <code className="font-mono">{device.host}</code>
        </span>
      </section>
      <Facts rows={rows} />
      {driver && <p className="mt-4 text-[13px] text-ink-2">{t('read_only_note')}</p>}
    </div>
  )
}
