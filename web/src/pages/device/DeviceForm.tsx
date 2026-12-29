import { type FormEvent, useState } from 'react'
import { useNavigate } from 'react-router'
import { api } from '../../api/client'
import { type Entry, useAreas, useChange, useDrivers, useLibrary } from '../../api/queries'
import type { ConnectionResult, Device, DeviceInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field, Input, Modal, Select } from '../../ui/base'
import { DeviceArt, Mark } from '../../ui/device'
import { useToasts } from '../../ui/Toasts'
import { areaOptions } from '../factory/areas'
import { LibraryBrowser } from '../Library'

interface Props {
  /** Editing an existing device. */
  device?: Device
  /** Starting from a model of the library. */
  entry?: Entry
  areaId?: string
  /** Where to put the new device on the drawing of `areaId`. */
  at?: { x: number; y: number }
  onClose: () => void
}

/** Connection settings the library suggests for a model. */
function suggest(e: Entry) {
  const { port, ...options } = e.family.driver_options as Record<string, string>
  return { driver: e.family.driver, options, port: port ? Number(port) : null }
}

export function DeviceForm({ device, entry, areaId, at, onClose }: Props) {
  const { t, text } = useI18n()
  const go = useNavigate()
  const toast = useToasts((s) => s.show)
  const lib = useLibrary()
  const areas = useAreas().data ?? []
  const drivers = useDrivers().data ?? []
  const [picking, setPicking] = useState(!device && !entry)
  const [password, setPassword] = useState('')
  const firstArea = areaId ?? areas.find((a) => a.parent_id)?.id ?? areas[0]?.id ?? ''
  const [f, setF] = useState<DeviceInput>(() =>
    device
      ? { ...device }
      : {
          area_id: firstArea,
          model_id: entry?.model.id ?? '',
          name: '',
          asset_tag: '',
          note: '',
          host: '',
          username: '',
          poll_seconds: 15,
          ...(entry ? suggest(entry) : { driver: null, options: {}, port: null }),
        },
  )
  const change = (c: Partial<DeviceInput>) => setF({ ...f, ...c })
  const picked = lib.byId.get(f.model_id)
  const driver = drivers.find((d) => d.id === f.driver)

  const test = useChange(() =>
    api<ConnectionResult>('POST', '/devices/test', {
      driver: f.driver,
      host: f.host,
      port: f.port,
      options: f.options,
      username: f.username,
      password,
    }),
  )
  const save = useChange(
    async () => {
      const saved = device
        ? await api<Device>('PUT', `/devices/${device.id}`, f)
        : await api<Device>('POST', '/devices', f)
      if (password) await api('PUT', `/devices/${saved.id}/password`, { password })
      if (at && areaId) await api('POST', '/placements', [{ area_id: areaId, device_id: saved.id, ...at }])
      return saved
    },
    'devices',
    'placements',
    'status',
  )
  const submit = (e: FormEvent) => {
    e.preventDefault()
    save.mutate(undefined, {
      onSuccess: (d) => {
        onClose()
        toast({ title: d.name, text: t('saved'), to: `/cihaz/${d.id}` })
        if (!device && !at) go(`/cihaz/${d.id}`)
      },
    })
  }

  if (picking) {
    return (
      <Modal wide title={t('form_pick')} onClose={() => (f.model_id ? setPicking(false) : onClose())}>
        <LibraryBrowser
          height="70vh"
          onPick={(e) => {
            change({ model_id: e.model.id, ...suggest(e) })
            setPicking(false)
          }}
        />
      </Modal>
    )
  }

  const seen = test.data?.identity
  const reachOnly = f.driver === 'tcp' || f.driver === 'ping'
  return (
    <Modal
      wide
      title={device ? device.name : t('add_device')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="device-form" variant="primary" busy={save.isPending}>
            {t(device ? 'save' : 'create_device')}
          </Button>
        </>
      }
    >
      <form id="device-form" onSubmit={submit} className="grid gap-8 md:grid-cols-[260px_1fr]">
        <div className="flex flex-col items-center gap-3 self-start rounded-lg bg-raised p-4">
          <DeviceArt model={picked?.model} status={test.data ? undefined : null} fit={{ w: 225, h: 300, max: 2 }} />
          <p className="text-center font-medium">
            {picked?.vendor.name} {picked?.model.name}
          </p>
          <Button small onClick={() => setPicking(true)}>
            {t('form_change')}
          </Button>
        </div>
        <div className="flex flex-col gap-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <Field label={t('name')} hint={t('form_name_hint')}>
              <Input value={f.name} onChange={(e) => change({ name: e.target.value })} required autoFocus />
            </Field>
            <Field label={t('area')}>
              <Select value={f.area_id} onChange={(e) => change({ area_id: e.target.value })}>
                {areaOptions(areas).map(({ area, depth }) => (
                  <option key={area.id} value={area.id}>
                    {'\u2003'.repeat(depth) + area.name}
                  </option>
                ))}
              </Select>
            </Field>
            <Field label={`${t('asset_tag')} (${t('optional')})`}>
              <Input value={f.asset_tag} onChange={(e) => change({ asset_tag: e.target.value })} />
            </Field>
            <Field label={`${t('note')} (${t('optional')})`}>
              <Input value={f.note} onChange={(e) => change({ note: e.target.value })} />
            </Field>
          </div>

          <h3 className="mt-2 border-t border-line pt-4 font-semibold">{t('connection')}</h3>
          <Field label={t('protocol')} hint={t('read_only_note')}>
            <Select
              value={f.driver ?? ''}
              onChange={(e) => change({ driver: e.target.value || null, options: {}, port: null })}
            >
              <option value="">{t('no_monitoring')}</option>
              {drivers.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </Select>
          </Field>
          {driver && (
            <>
              <div className="grid gap-4 sm:grid-cols-[1fr_110px]">
                <Field label={t('host')}>
                  <Input
                    value={f.host}
                    onChange={(e) => change({ host: e.target.value })}
                    placeholder="192.168.0.10"
                    className="font-mono"
                    spellCheck={false}
                  />
                </Field>
                {driver.default_port > 0 && (
                  <Field label={t('port')}>
                    <Input
                      type="number"
                      min={1}
                      max={65535}
                      value={f.port ?? ''}
                      placeholder={String(driver.default_port)}
                      onChange={(e) => change({ port: e.target.value ? Number(e.target.value) : null })}
                    />
                  </Field>
                )}
              </div>
              <OptionFields
                driver={driver}
                values={f.options as Record<string, string>}
                onChange={(options) => change({ options })}
              />
              {driver.needs_credentials && (
                <div className="grid gap-4 sm:grid-cols-2">
                  <Field label={t('device_user')}>
                    <Input
                      value={f.username}
                      onChange={(e) => change({ username: e.target.value })}
                      autoComplete="off"
                    />
                  </Field>
                  <Field label={t('device_password')} hint={device?.has_password ? t('password_kept') : undefined}>
                    <Input
                      type="password"
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                      autoComplete="new-password"
                    />
                  </Field>
                </div>
              )}
              <Field label={`${t('poll')} (${t('seconds')})`} className="max-w-48">
                <Input
                  type="number"
                  min={5}
                  max={86400}
                  value={f.poll_seconds}
                  onChange={(e) => change({ poll_seconds: Number(e.target.value) })}
                />
              </Field>
              <div className="flex flex-col gap-2">
                <Button className="self-start" busy={test.isPending} disabled={!f.host} onClick={() => test.mutate()}>
                  {t(test.isPending ? 'testing' : 'test_connection')}
                </Button>
                <div aria-live="polite">
                  <ErrorNote error={test.error} />
                  {test.data && (
                    <div className="flex items-start gap-2 rounded-md bg-raised px-3 py-2">
                      <Mark c={test.data.health.condition} className="mt-1" />
                      <p>
                        {t(f.driver === 'tcp' ? 'test_port' : f.driver === 'ping' ? 'test_ping' : 'test_ok')} (
                        {test.data.latency_ms} ms)
                        {!reachOnly && test.data.health.mode !== 'unknown' && `, ${t(`m_${test.data.health.mode}`)}`}
                        {test.data.health.diagnostics.map((d) => (
                          <span key={d.code} className="block text-[13px] text-ink-2">
                            {text(d.text)}
                          </span>
                        ))}
                        {seen && (
                          <span className="block text-[13px] text-ink-2">
                            {[seen.vendor, seen.model, seen.order_code, seen.firmware].filter(Boolean).join(' · ')}
                          </span>
                        )}
                      </p>
                    </div>
                  )}
                </div>
              </div>
            </>
          )}
          <ErrorNote error={save.error} />
        </div>
      </form>
    </Modal>
  )
}

function OptionFields({
  driver,
  values,
  onChange,
}: {
  driver: {
    options: { key: string; label: { tr: string; en: string }; default: string; help: { tr: string; en: string } }[]
  }
  values: Record<string, string>
  onChange: (v: Record<string, string>) => void
}) {
  const { text } = useI18n()
  if (!driver.options.length) return null
  return (
    <div className="grid gap-4 sm:grid-cols-2">
      {driver.options.map((o) => (
        <Field key={o.key} label={text(o.label)} hint={text(o.help)}>
          <Input
            value={values[o.key] ?? ''}
            placeholder={o.default}
            onChange={(e) => onChange({ ...values, [o.key]: e.target.value })}
          />
        </Field>
      ))}
    </div>
  )
}
