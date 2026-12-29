import { CirclePlay, ExternalLink, Hand, Monitor, Settings2, Stethoscope, X } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { type Entry, useAppState, useCan, useChange, useScreen } from '../../api/queries'
import type {
  Device,
  ScreenAccess,
  ScreenCheck,
  ScreenInput,
  ScreenMethod,
  ScreenSession,
  ScreenSettings,
} from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote, Field, IconButton, Input, Modal, Panel, Select } from '../../ui/base'
import { Mark, type Shown } from '../../ui/device'

export const VNC_PORT = 5900
export const LINK =
  'inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md border border-line-strong bg-panel px-3.5 font-medium whitespace-nowrap hover:bg-raised'

/** Devices with a screen of their own, or for which the library knows a way to look inside. */
export const hasScreen = (entry: Entry | undefined) =>
  !!entry && (entry.family.class === 'hmi' || entry.family.class === 'ipc' || !!entry.family.screen)

const LEVEL: Record<ScreenCheck['finding'], Shown> = {
  ready: 'ok',
  open: 'warning',
  no_address: 'unknown',
  offline: 'offline',
  off: 'warning',
  blocked: 'warning',
  other_port: 'warning',
  silent: 'warning',
  not_vnc: 'warning',
  password_needed: 'warning',
  wrong_password: 'warning',
  encrypted: 'warning',
  refused: 'warning',
}

/** What was found and what to do about it. */
export function Finding({ check, className }: { check: ScreenCheck; className?: string }) {
  const { t, ago } = useI18n()
  return (
    <div className={cx('flex gap-3', className)}>
      <Mark c={LEVEL[check.finding]} size={16} className="mt-1" />
      <div className="min-w-0">
        <p className="font-medium">{t(`sf_${check.finding}`, { port: check.port })}</p>
        {check.finding !== 'ready' && <p className="text-ink-2">{t(`sf_${check.finding}_p`, { port: check.port })}</p>}
        <p className="mt-0.5 text-[13px] text-ink-3" title={check.detail || undefined}>
          {t('checked', { t: ago(check.at) })}
        </p>
      </div>
    </div>
  )
}

/** Steps for the exact family that switch on its VNC server. */
export function Guide({ access }: { access: ScreenAccess }) {
  const { t, text } = useI18n()
  const facts = (['password', 'licence', 'note'] as const).filter((k) => text(access[k]))
  return (
    <div className="flex flex-col gap-5">
      {access.setup.map((way, i) => (
        <section key={text(way.title)}>
          <p className="text-[13px] text-ink-3">
            {access.setup.length > 1 ? `${t('screen_way', { n: i + 1 })} · ` : ''}
            {t(`place_${way.place}`)}
          </p>
          <h3 className="font-semibold">{text(way.title)}</h3>
          <ol className="mt-2 flex flex-col gap-1.5">
            {way.steps.map((step, n) => (
              <li key={step.en} className="flex gap-3">
                <span className="grid size-6 shrink-0 place-items-center rounded-full bg-raised text-[13px] font-medium tabular-nums">
                  {n + 1}
                </span>
                <span className="pt-0.5">{text(step)}</span>
              </li>
            ))}
          </ol>
          <p className="mt-2 text-[13px] text-ink-3">
            {t(way.evidence === 'documented' ? 'screen_steps_documented' : 'screen_steps_unverified')}{' '}
            {way.source && (
              <a href={way.source} target="_blank" rel="noreferrer" className="text-accent hover:underline">
                {t('source')}
              </a>
            )}
          </p>
        </section>
      ))}
      {!access.setup.length && <p className="text-ink-2">{t('screen_steps_none')}</p>}
      {facts.length > 0 && (
        <dl className="flex flex-col gap-2 border-t border-line pt-4">
          {facts.map((k) => (
            <div key={k}>
              <dt className="text-[13px] font-medium text-ink-3">{t(`screen_${k}`)}</dt>
              <dd>{text(access[k])}</dd>
            </div>
          ))}
        </dl>
      )}
    </div>
  )
}

export function ScreenTab({ device, entry }: { device: Device; entry: Entry | undefined }) {
  const { t, text } = useI18n()
  const { data, error } = useScreen(device.id)
  const operator = useCan('operator')
  const engineer = useCan('engineer')
  const me = useAppState().data?.user?.username
  const [editing, setEditing] = useState(false)
  const check = useChange(() => api<ScreenCheck>('POST', `/devices/${device.id}/screen/check`), 'screen')
  const stop = useChange((seat: string) => api('DELETE', `/devices/${device.id}/screen/seats/${seat}`), 'screen')
  const move = useChange(
    (port: number) =>
      api('PUT', `/devices/${device.id}/screen`, { ...inputOf(data?.settings), port } satisfies ScreenInput),
    'screen',
  )
  if (!data) return <ErrorNote error={error} />
  const s = data.settings
  const access = entry?.family.screen
  const host = s.host || device.host
  const vnc = s.method === 'vnc'
  const page = s.url || (host && `http://${host}/`)
  const other = data.check?.finding === 'other_port' ? data.check.port : undefined
  return (
    <div className="grid items-start gap-4 xl:grid-cols-[1fr_400px]">
      <div className="flex min-w-0 flex-col gap-4">
        <Panel
          title={t('tab_screen')}
          actions={
            engineer && (
              <Button small onClick={() => setEditing(true)}>
                <Settings2 size={14} />
                {t('screen_settings')}
              </Button>
            )
          }
        >
          <div className="flex flex-col gap-4 p-4">
            {vnc && (
              <>
                <div className="flex flex-wrap items-center gap-2">
                  <Link to={`/cihaz/${device.id}/ekran`} className={LINK}>
                    <Monitor size={16} />
                    {t('screen_watch')}
                  </Link>
                  {operator && (
                    <Link to={`/cihaz/${device.id}/ekran?kontrol=1`} className={LINK}>
                      <Hand size={16} />
                      {t('screen_control')}
                    </Link>
                  )}
                  {operator && (
                    <Button variant="quiet" busy={check.isPending} onClick={() => check.mutate()}>
                      <Stethoscope size={16} />
                      {t(check.isPending ? 'screen_checking' : 'screen_check')}
                    </Button>
                  )}
                </div>
                <p className="text-[13px] text-ink-2">
                  <span className="font-mono">
                    {host || t('screen_no_host')}:{s.port ?? VNC_PORT}
                  </span>
                  {` · ${t('screen_seats_n', { n: s.seats })} · `}
                  {t(s.has_view_password || s.has_control_password ? 'screen_has_password' : 'screen_no_password')}
                </p>
                <ErrorNote error={check.error ?? move.error} />
                {data.check ? (
                  <Finding check={data.check} className="rounded-md bg-raised px-3 py-2.5" />
                ) : (
                  <p className="text-ink-2">{t('screen_never_checked')}</p>
                )}
                {other && engineer && (
                  <Button className="self-start" busy={move.isPending} onClick={() => move.mutate(other)}>
                    {t('screen_use_port', { port: other })}
                  </Button>
                )}
              </>
            )}
            {s.method === 'web' && (
              <>
                <p className="text-ink-2">{t('screen_web_p')}</p>
                {page && (
                  <a href={page} target="_blank" rel="noreferrer" className={cx(LINK, 'self-start')}>
                    <ExternalLink size={16} />
                    {t('screen_open_page')}
                  </a>
                )}
              </>
            )}
            {s.method === 'vendor_tool' && <p className="text-ink-2">{t('screen_vendor_p')}</p>}
            {s.method === 'none' && <p className="text-ink-2">{t('screen_none_p')}</p>}
          </div>
        </Panel>
        {access && (access.setup.length > 0 || access.method === 'vnc' || text(access.note)) && (
          <Panel title={t(access.method === 'web' ? 'screen_guide_web' : 'screen_guide')}>
            <div className="p-4">
              <Guide access={access} />
            </div>
          </Panel>
        )}
      </div>
      <div className="flex min-w-0 flex-col gap-4">
        {data.seats.length > 0 && (
          <Panel title={t('screen_now')}>
            <ul className="divide-y divide-line">
              {data.seats.map((x) => (
                <li key={x.id} className="flex items-center gap-3 py-2 pr-2 pl-4">
                  <span className="flex-1">
                    <span className="font-medium">{x.user}</span>
                    <span className="block text-[13px] text-ink-2">
                      {t(x.active ? (x.control ? 'screen_controls' : 'screen_watches') : 'screen_waits')}
                    </span>
                  </span>
                  {(engineer || x.user === me) && (
                    <IconButton label={t('screen_end')} onClick={() => stop.mutate(x.id)}>
                      <X size={16} />
                    </IconButton>
                  )}
                </li>
              ))}
            </ul>
            <ErrorNote error={stop.error} />
          </Panel>
        )}
        <Sessions device={device} list={data.sessions} />
      </div>
      {editing && <SettingsForm device={device} own={data.own} settings={s} onClose={() => setEditing(false)} />}
    </div>
  )
}

function Sessions({ device, list }: { device: Device; list: ScreenSession[] }) {
  const { t, when, duration } = useI18n()
  const engineer = useCan('engineer')
  return (
    <Panel title={t('screen_sessions')}>
      {list.length ? (
        <ul className="divide-y divide-line">
          {list.map((s) => (
            <li key={s.id} className="flex items-start gap-3 py-2 pr-2 pl-4">
              <span className="min-w-0 flex-1">
                <span className="block">
                  <span className="font-medium">{s.user}</span>
                  <span className="text-ink-2">{` · ${t(s.control ? 'screen_control_short' : 'screen_watch_short')}`}</span>
                </span>
                {s.reason && <span className="block break-words text-ink-2">{s.reason}</span>}
                <span className="block text-[13px] text-ink-3">
                  {when(s.started_at)}
                  {s.ended_at && ` · ${duration(s.ended_at - s.started_at)}`}
                  {s.ending && s.ending !== 'left' && s.ending !== 'panel' && ` · ${t(`se_${s.ending}`)}`}
                </span>
              </span>
              {engineer && s.recording != null && (
                <Link
                  to={`/cihaz/${device.id}/kayit/${s.id}`}
                  title={t('screen_play')}
                  aria-label={t('screen_play')}
                  className="grid size-8 shrink-0 place-items-center rounded-md text-ink-2 hover:bg-raised hover:text-ink"
                >
                  <CirclePlay size={18} />
                </Link>
              )}
            </li>
          ))}
        </ul>
      ) : (
        <p className="px-4 py-4 text-ink-2">{t('screen_sessions_none')}</p>
      )}
    </Panel>
  )
}

/** The stored settings as input; passwords stay as they are. */
const inputOf = (s: ScreenSettings | undefined): ScreenInput => ({
  method: s?.method ?? 'vnc',
  host: s?.host ?? '',
  port: s?.port ?? null,
  url: s?.url ?? '',
  seats: s?.seats ?? 1,
  view_password: null,
  control_password: null,
})

function SettingsForm({
  device,
  settings,
  own,
  onClose,
}: {
  device: Device
  settings: ScreenSettings
  own: boolean
  onClose: () => void
}) {
  const { t } = useI18n()
  const [f, setF] = useState(() => inputOf(settings))
  const change = (part: Partial<ScreenInput>) => setF((old) => ({ ...old, ...part }))
  const save = useChange(() => api('PUT', `/devices/${device.id}/screen`, f), 'screen')
  const reset = useChange(() => api('DELETE', `/devices/${device.id}/screen`), 'screen')
  const password = (field: 'view_password' | 'control_password', stored: boolean) => {
    const typed = f[field]
    return (
      <Field
        label={t(`screen_${field}`)}
        hint={
          typed && typed.length > 8 ? (
            <span className="text-warn">{t('screen_password_long')}</span>
          ) : stored && typed === null ? (
            <>
              {t('password_kept')}{' '}
              <button type="button" className="text-accent hover:underline" onClick={() => change({ [field]: '' })}>
                {t('screen_password_forget')}
              </button>
            </>
          ) : stored && typed === '' ? (
            t('screen_password_removed')
          ) : (
            t(`screen_${field}_hint`)
          )
        }
      >
        <Input
          type="password"
          autoComplete="new-password"
          value={typed ?? ''}
          placeholder={stored && typed === null ? '••••••••' : ''}
          onChange={(e) => change({ [field]: e.target.value || null })}
        />
      </Field>
    )
  }
  return (
    <Modal
      title={t('screen_settings')}
      onClose={onClose}
      footer={
        <>
          {own && (
            <Button
              variant="quiet"
              className="mr-auto"
              busy={reset.isPending}
              onClick={() => reset.mutate(undefined, { onSuccess: onClose })}
            >
              {t('screen_reset')}
            </Button>
          )}
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="screen-settings" variant="primary" busy={save.isPending}>
            {t('save')}
          </Button>
        </>
      }
    >
      <form
        id="screen-settings"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('screen_method')}>
          <Select value={f.method} onChange={(e) => change({ method: e.target.value as ScreenMethod })}>
            <option value="vnc">{t('sm_vnc')}</option>
            <option value="web">{t('sm_web')}</option>
            {f.method === 'vendor_tool' && <option value="vendor_tool">{t('sm_vendor_tool')}</option>}
            <option value="none">{t('sm_none')}</option>
          </Select>
        </Field>
        {f.method === 'web' && (
          <Field label={t('screen_url')} hint={t('screen_url_hint')}>
            <Input
              type="url"
              value={f.url}
              onChange={(e) => change({ url: e.target.value })}
              placeholder={device.host ? `http://${device.host}/` : 'http://192.168.0.10/'}
              className="font-mono"
            />
          </Field>
        )}
        {f.method === 'vnc' && (
          <>
            <div className="grid gap-4 sm:grid-cols-[1fr_110px]">
              <Field label={t('host')} hint={device.host ? t('screen_host_hint') : undefined}>
                <Input
                  value={f.host}
                  onChange={(e) => change({ host: e.target.value })}
                  placeholder={device.host || '192.168.0.10'}
                  className="font-mono"
                  spellCheck={false}
                />
              </Field>
              <Field label={t('port')}>
                <Input
                  type="number"
                  min={1}
                  max={65535}
                  value={f.port ?? ''}
                  placeholder={String(VNC_PORT)}
                  onChange={(e) => change({ port: e.target.value ? Number(e.target.value) : null })}
                />
              </Field>
            </div>
            {password('view_password', settings.has_view_password)}
            {password('control_password', settings.has_control_password)}
            <Field label={t('screen_seats')} hint={t('screen_seats_hint')} className="max-w-64">
              <Input
                type="number"
                min={1}
                max={32}
                required
                value={f.seats || ''}
                onChange={(e) => change({ seats: Number(e.target.value) })}
              />
            </Field>
          </>
        )}
        <ErrorNote error={save.error ?? reset.error} />
      </form>
    </Modal>
  )
}
