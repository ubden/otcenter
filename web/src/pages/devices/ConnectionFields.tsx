import { PlugZap } from 'lucide-react'
import { useDevices, useDrivers } from '../../api/queries'
import type { Claim, Device, DeviceInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Field, Input, Select } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { BoardSearch } from './BoardSearch'
import { applies, type Options, withOption } from './connection'
import { Option } from './Option'

/** How OTCenter reaches the device. */
export function ConnectionFields({
  f,
  device,
  keeper,
  password,
  testing,
  onChange,
  onPassword,
  onTest,
  onBoard,
}: {
  f: DeviceInput
  device: Device | undefined
  /** The device whose stored password is used while none is typed. */
  keeper: Device | undefined
  password: string
  testing: boolean
  onChange: (c: Partial<DeviceInput>) => void
  onPassword: (password: string) => void
  onTest: () => void
  /** A board that was found at the broker. */
  onBoard: (settings: Partial<DeviceInput>, claim: Claim) => void
}) {
  const { t, has } = useI18n()
  const drivers = useDrivers().data ?? []
  const driver = drivers.find((d) => d.id === f.driver)
  const options = f.options as Options
  // Many boards share one broker, so there the address alone says nothing.
  const broker = driver?.transport === 'mqtt'
  const portOf = (d: Pick<DeviceInput, 'driver' | 'port'>) =>
    d.port ?? drivers.find((x) => x.id === d.driver)?.default_port
  const twin = useDevices().data?.find(
    (d) =>
      f.host.trim() &&
      d.id !== device?.id &&
      d.host === f.host.trim() &&
      portOf(d) === portOf(f) &&
      (!broker || (d.driver === f.driver && (d.options as Options).device === options.device)),
  )
  const fields = (which: (key: string) => boolean) => {
    const shown = driver?.options.filter((o) => which(o.key) && applies(o, driver.options, options)) ?? []
    return (
      shown.length > 0 && (
        <div className="grid items-start gap-4 sm:grid-cols-2">
          {shown.map((o) => (
            <Option
              key={o.key}
              spec={o}
              options={options}
              onChange={(v) => onChange({ options: withOption(driver?.options ?? [], options, o.key, v) })}
            />
          ))}
        </div>
      )
    )
  }
  const ofWay = (key: string) => !broker || key.startsWith('tls')
  const loginHint = `login_hint_${driver?.id}`
  return (
    <>
      <Field label={t('protocol')} hint={t('read_only_note')}>
        <Select
          value={f.driver ?? ''}
          onChange={(e) => onChange({ driver: e.target.value || null, options: {}, port: null })}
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
          <div className="grid items-start gap-4 sm:grid-cols-[1fr_110px]">
            <Field
              label={t(broker ? 'broker_host' : 'host')}
              hint={twin ? t('host_used', { name: twin.name }) : broker && t('broker_host_hint')}
            >
              <Input
                value={f.host}
                onChange={(e) => onChange({ host: e.target.value })}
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
                  // An encrypted connection to a broker has another standard port.
                  placeholder={broker && options.tls === 'on' ? '8883' : String(driver.default_port)}
                  onChange={(e) => onChange({ port: e.target.value ? Number(e.target.value) : null })}
                />
              </Field>
            )}
          </div>
          {fields(ofWay)}
          {driver.needs_credentials && (
            <div className="grid items-start gap-4 sm:grid-cols-2">
              <Field
                label={t(broker ? 'broker_user' : 'device_user')}
                hint={broker ? t('broker_user_hint') : undefined}
              >
                <Input value={f.username} onChange={(e) => onChange({ username: e.target.value })} autoComplete="off" />
              </Field>
              <Field
                label={t(broker ? 'broker_password' : 'device_password')}
                hint={
                  !keeper
                    ? has(loginHint) && t(loginHint)
                    : keeper.id === device?.id
                      ? t('password_kept')
                      : t('password_lent', { name: keeper.name })
                }
              >
                <PasswordInput
                  value={password}
                  onChange={(e) => onPassword(e.target.value)}
                  autoComplete="new-password"
                />
              </Field>
            </div>
          )}
          {broker && (
            <BoardSearch
              // Another address is another search.
              key={JSON.stringify([f.host, f.port, options.tls])}
              address={{
                host: f.host,
                port: f.port,
                options: Object.fromEntries(Object.entries(options).filter(([key]) => ofWay(key))),
                username: f.username,
                password,
                device_id: keeper?.id ?? null,
              }}
              device={options.device ?? ''}
              onPick={onBoard}
            />
          )}
          {broker && fields((key) => !ofWay(key))}
          <div className="flex flex-wrap items-end justify-between gap-4">
            <Field label={`${t('poll')} (${t('seconds')})`} className="w-40">
              <Input
                type="number"
                min={5}
                max={86400}
                value={f.poll_seconds}
                onChange={(e) => onChange({ poll_seconds: Number(e.target.value) })}
              />
            </Field>
            <Button busy={testing} disabled={!f.host.trim()} onClick={onTest}>
              {!testing && <PlugZap size={16} />}
              {t(testing ? 'testing' : 'test_connection')}
            </Button>
          </div>
        </>
      )}
    </>
  )
}
