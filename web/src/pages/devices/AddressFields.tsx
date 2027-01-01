import { useDevices, useDrivers } from '../../api/queries'
import type { Device, DeviceInput, DriverInfo } from '../../api/types'
import { useI18n } from '../../i18n'
import { Field, Input } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { asksPort, type Options, portOutOf, withPort } from './connection'
import { OptionFields } from './Option'

export type Reach = Pick<DeviceInput, 'driver' | 'host' | 'port' | 'options' | 'username'>

/** Options that belong to the way there. Behind a broker the others name the board. */
export const ofWay = (driver: DriverInfo) => (key: string) => driver.transport !== 'mqtt' || key.startsWith('tls')

/** Address and account of a device, or of the broker it reports to. */
export function AddressFields({
  f,
  driver,
  device,
  keeper,
  password,
  onChange,
  onPassword,
}: {
  f: Reach
  driver: DriverInfo
  device?: Device
  /** The device whose stored password is used while none is typed. */
  keeper: Device | undefined
  password: string
  onChange: (c: Partial<Reach>) => void
  onPassword: (password: string) => void
}) {
  const { t, has } = useI18n()
  const drivers = useDrivers().data ?? []
  const options = f.options as Options
  // Many boards share one broker, so there the address alone says nothing.
  const broker = driver.transport === 'mqtt'
  const portOf = (d: Pick<DeviceInput, 'driver' | 'port' | 'options'>) =>
    d.port ?? (Number((d.options as Options).port) || drivers.find((x) => x.id === d.driver)?.default_port)
  const twin = useDevices().data?.find(
    (d) =>
      f.host.trim() &&
      d.id !== device?.id &&
      d.host === f.host.trim() &&
      portOf(d) === portOf(f) &&
      (!broker || (d.driver === f.driver && (d.options as Options).device === options.device)),
  )
  const loginHint = `login_hint_${driver.id}`
  return (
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
      <OptionFields
        driver={driver}
        options={asksPort(driver) ? withPort(f) : options}
        which={ofWay(driver)}
        onChange={(o) => onChange(asksPort(driver) ? portOutOf(o) : { options: o })}
      />
      {driver.needs_credentials && (
        <div className="grid items-start gap-4 sm:grid-cols-2">
          <Field label={t(broker ? 'broker_user' : 'device_user')} hint={broker ? t('broker_user_hint') : undefined}>
            <Input
              value={f.username}
              onChange={(e) => onChange({ username: e.target.value })}
              autoComplete="off"
              data-login="user"
            />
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
              data-login="password"
            />
          </Field>
        </div>
      )}
    </>
  )
}
