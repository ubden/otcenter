import { ArrowLeft, Maximize2, Pencil, Server, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router'
import { api } from '../../api/client'
import {
  type Entry,
  fullName,
  useBackupList,
  useCan,
  useChange,
  useDevices,
  useDrivers,
  useLibrary,
  useRetry,
  useStatus,
} from '../../api/queries'
import { useTools } from '../../api/tools'
import type { Device, DeviceStatus, Diagnostic } from '../../api/types'
import { hasDetails } from '../../drawings'
import { type Key, useI18n } from '../../i18n'
import { fold } from '../../text'
import { Button, buttonLook, Confirm, cx, Empty, Facts, Heading, IconButton, Loading, Tabs } from '../../ui/base'
import { useAging } from '../../ui/clock'
import { DeviceArt, Mark, type Shown, shown } from '../../ui/device'
import { Failed } from '../../ui/Failed'
import { StageLoading, StageSurface } from '../../ui/stage'
import { Timeline } from '../../ui/Timeline'
import { asksPort, type Options, withPort } from '../devices/connection'
import { closeLook, ModelDetails } from '../Library'
import { CardsTab, useHasCards } from './cards/CardsTab'
import { DeviceForm } from './DeviceForm'
import { DeviceHero } from './DeviceHero'
import { DataTab, useOffersData } from './data/DataTab'
import { HistoryTab } from './HistoryTab'
import { backupOf } from './history/way'
import { PinsTab, useReadsPins } from './pins/PinsTab'
import { ResponseChart } from './ResponseChart'
import { hasScreen, ScreenTab } from './ScreenTab'
import { isReporter } from './values/readings'
import { ValuesTab } from './values/ValuesTab'

const TABS = ['status', 'pins', 'screen', 'history', 'data', 'cards', 'connection', 'model'] as const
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
  const status = useStatus(id)
  useAging()
  const lib = useLibrary()
  const engineer = useCan('engineer')
  const backups = useBackupList().data
  const readsPins = useReadsPins(device)
  const hasCards = useHasCards(device, device && lib.byId.get(device.model_id))
  const offersData = useOffersData(device, device && lib.byId.get(device.model_id))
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
  const reporter = isReporter(entry, device.driver)
  // A sensor has no program; only what somebody stored for it gets a tab.
  const saved = !!backupOf(backups?.find((b) => b.device_id === id)).at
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
                ...(readsPins ? [{ value: 'pins' as const, label: t(reporter ? 'tab_values' : 'tab_pins') }] : []),
                ...(hasScreen(entry) ? [{ value: 'screen' as const, label: t('tab_screen') }] : []),
                ...(!reporter || saved || tab === 'history'
                  ? [{ value: 'history' as const, label: t('tab_history') }]
                  : []),
                ...(offersData || tab === 'data' ? [{ value: 'data' as const, label: t('tab_data') }] : []),
                ...(hasCards ? [{ value: 'cards' as const, label: t('tab_cards') }] : []),
                { value: 'connection', label: t('tab_connection') },
                { value: 'model', label: t('tab_model') },
              ]}
            />
          </div>
        </div>
      </StageSurface>
      <div
        role="tabpanel"
        aria-label={t(tab === 'pins' && reporter ? 'tab_values' : `tab_${tab}`)}
        className="px-5 py-8 sm:px-8"
      >
        {tab === 'status' && (
          <StatusTab device={device} status={status} picked={entry && fullName(entry)} reporter={reporter} />
        )}
        {tab === 'pins' &&
          (reporter ? (
            <ValuesTab device={device} status={status} model={entry?.model} />
          ) : (
            <PinsTab key={device.id} device={device} status={status} model={entry?.model} />
          ))}
        {tab === 'screen' && <ScreenTab device={device} entry={entry} />}
        {tab === 'history' && <HistoryTab device={device} />}
        {tab === 'data' && <DataTab key={device.id} device={device} entry={entry} />}
        {tab === 'cards' && <CardsTab key={device.id} device={device} entry={entry} />}
        {tab === 'connection' && <ConnectionTab device={device} status={status} entry={entry} reporter={reporter} />}
        {tab === 'model' && entry && (
          <div className="max-w-4xl">
            {hasDetails(entry.model) && (
              <div className="mb-9 flex flex-wrap items-center justify-between gap-x-8 gap-y-3 rounded-2xl bg-raised px-5 py-4">
                <p className="max-w-prose text-ink-2">{t('insp_from_device')}</p>
                <Link {...closeLook(entry.model.id)} className={buttonLook()}>
                  <Maximize2 size={15} />
                  {t('insp_open')}
                </Link>
              </div>
            )}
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
  told: 'c_unknown',
  unknown: 'c_unknown',
  none: 'findings_unwatched',
} as const satisfies Record<Shown, Key>

/** True when the name the device gives for itself does not fit the chosen model. */
function differs(seen: string, picked: string) {
  const plain = (s: string) => fold(s).replace(/[^a-z0-9]/g, '')
  const numbers = seen.match(/\d{3,}/g) ?? []
  return numbers.length > 0 && !numbers.some((x) => plain(picked).includes(x))
}

function Finding({
  code,
  severity,
  text,
  since,
}: Pick<Diagnostic, 'code' | 'severity'> & { text: string; since?: string }) {
  return (
    <li className="flex items-start gap-3 py-3">
      <Mark c={severity === 'info' ? 'ok' : severity} size={16} className={cx('mt-0.5', since && 'opacity-60')} />
      <span className="min-w-0 flex-1 font-medium">
        {text}
        {since && <span className="ml-2 text-[13px] font-normal text-ink-3">{since}</span>}
      </span>
      <code className="font-mono text-[13px] break-all text-ink-3">{code}</code>
    </li>
  )
}

function StatusTab({
  device,
  status,
  picked,
  reporter,
}: {
  device: Device
  status?: DeviceStatus
  picked?: string
  /** Something else answers for the device, so the time it takes says nothing about it. */
  reporter: boolean
}) {
  const { t, text, duration, ago, locale } = useI18n()
  const amount = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 })
  const c = shown(device, status)
  const id = status?.identity
  const found = status?.diagnostics ?? []
  /** Told once, and not among what is found now: the device is silent, or could not look for it. */
  const known = [
    ...(status?.told.faults ?? []).map((s) => ({ ...s, severity: 'fault' as const })),
    ...(status?.told.warnings ?? []).map((s) => ({ ...s, severity: 'warning' as const })),
  ].filter((s) => c !== 'none' && !found.some((d) => d.code === s.code))
  const facts = IDENTITY.map((k) => [t(`id_${k}`), id?.[k]] as [string, string | null | undefined]).filter(([, v]) => v)
  return (
    <div className="grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
      <div className="flex min-w-0 flex-col gap-12">
        <section>
          <Heading>{t('findings')}</Heading>
          {found.length ? (
            <ul className="divide-y divide-line border-y border-line">
              {found.map((d, i) => (
                <Finding key={`${d.code} ${i}`} code={d.code} severity={d.severity} text={text(d.text)} />
              ))}
            </ul>
          ) : (
            // Trouble that nobody could look for this time is not "no trouble".
            (!known.length || c === 'offline') && <p className="text-ink-2">{t(NO_FINDINGS[c])}</p>
          )}
          {known.length > 0 && (
            <>
              <p className="mt-5 mb-2 text-[13px] text-ink-2">{t('findings_known')}</p>
              <ul className="divide-y divide-line border-y border-line">
                {known.map((d) => (
                  <Finding
                    key={`${d.severity} ${d.code}`}
                    code={d.code}
                    severity={d.severity}
                    text={text(d.text)}
                    since={ago(d.since)}
                  />
                ))}
              </ul>
            </>
          )}
        </section>
        {!reporter && (
          <section>
            <Heading>{`${t('response_time')}, ${t('last_24h').toLocaleLowerCase()}`}</Heading>
            <ResponseChart device={device.id} />
          </section>
        )}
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

/** At a broker the server listens all the time and looks at least this often. */
const LONGEST_AT_A_BROKER = 300

function ConnectionTab({
  device,
  status,
  entry,
  reporter,
}: {
  device: Device
  status?: DeviceStatus
  entry?: Entry
  reporter: boolean
}) {
  const { t, text } = useI18n()
  const drivers = useDrivers().data ?? []
  const driver = drivers.find((d) => d.id === device.driver)
  const second = device.program && drivers.find((d) => d.id === device.program?.driver)
  const tools = useTools(device)
  const every = driver?.transport === 'mqtt' ? Math.min(device.poll_seconds, LONGEST_AT_A_BROKER) : device.poll_seconds
  const options = driver && asksPort(driver) ? withPort(device) : (device.options as Options)
  const usual = driver?.default_port ? String(device.port ?? driver.default_port) : undefined
  const port = usual ?? options.port
  const rows: [string, string | undefined][] = [
    [t('protocol'), driver?.name ?? t('no_monitoring')],
    [t('host'), device.host],
    [t('port'), usual],
    ...((driver?.options ?? []).map((o) => [text(o.label), options[o.key] ?? o.default]) as [string, string][]),
    [t('device_user'), device.username],
    [t('device_password'), device.has_password ? '••••••••' : undefined],
    [t('poll'), driver && `${every} ${t('seconds')}`],
    [
      t('program_way'),
      tools ?? (second ? `${second.name} :${device.program?.port ?? second.default_port}` : undefined),
    ],
    [t('program_user'), device.program?.username],
    [t('note'), device.note],
  ]
  const c = shown(device, status)
  const answers = c === 'reachable' || c === 'ok' || c === 'warning' || c === 'fault'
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
              : answers && !reporter && status?.latency_ms != null
                ? t('path_answers', { ms: Math.max(1, status.latency_ms) })
                : t(c === 'offline' ? 'path_silent' : c === 'told' ? 'c_unknown' : `c_${c}`)}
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
