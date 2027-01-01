import { ArrowRight, PlugZap, Plus } from 'lucide-react'
import { type Entry, useDrivers } from '../../api/queries'
import { MAKER_PROGRAM, protocols } from '../../api/tools'
import type { Claim, Device, DeviceInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Field, Input, Select } from '../../ui/base'
import { AddressFields, ofWay } from './AddressFields'
import { BoardSearch } from './BoardSearch'
import { inDevice, type Options, otherWays, programWay, readsProgram } from './connection'
import { Finder } from './finder/Finder'
import type { Hit } from './finder/found'
import { OptionFields } from './Option'
import { ProgramFields } from './ProgramFields'
import { ToolFields } from './ToolFields'

/** How OTCenter reaches the device. */
export function ConnectionFields({
  f,
  entry,
  device,
  keeper,
  password,
  programPassword,
  testing,
  onChange,
  onPassword,
  onProgramPassword,
  onTest,
  onBoard,
  onFound,
}: {
  f: DeviceInput
  /** What the library knows about the device. */
  entry: Entry | undefined
  device: Device | undefined
  /** The device whose stored password is used while none is typed. */
  keeper: Device | undefined
  password: string
  /** For the second way, where only the program comes from. */
  programPassword: string
  testing: boolean
  onChange: (c: Partial<DeviceInput>) => void
  onPassword: (password: string) => void
  onProgramPassword: (password: string) => void
  onTest: () => void
  /** A board that was found at the broker. */
  onBoard: (settings: Partial<DeviceInput>, claim: Claim) => void
  /** A device that was found in the network. */
  onFound: (hit: Hit) => void
}) {
  const family = entry?.family
  const { t, text } = useI18n()
  const drivers = useDrivers().data ?? []
  const driver = drivers.find((d) => d.id === f.driver)
  const options = f.options as Options
  const broker = driver?.transport === 'mqtt'
  const needed = family && driver && inDevice(family, driver, f.port)
  const ways = (family ? otherWays(family, f.driver) : []).flatMap((way) => {
    const other = drivers.find((d) => d.id === way.settings.driver)
    if (!other || other.id === f.program?.driver) return []
    // What hands out the program is no replacement for what shows the state.
    return [{ ...way, name: other.name, beside: !!driver && readsProgram(other) && !readsProgram(driver) }]
  })
  return (
    <>
      <Field label={t('protocol')} hint={t('read_only_note')}>
        <Select
          value={f.driver ?? ''}
          onChange={(e) => onChange({ driver: e.target.value || null, options: {}, port: null })}
        >
          <option value="">{t('no_monitoring')}</option>
          {protocols(drivers).map((d) => (
            <option key={d.id} value={d.id}>
              {d.name}
              {d.id === family?.driver && ` (${t('recommended')})`}
            </option>
          ))}
        </Select>
      </Field>
      {needed && (
        <p className="-mt-1 text-[13px] text-ink-2">
          <span className="font-medium text-ink">{t('in_device', { protocol: needed.name })}</span> {text(needed.note)}
        </p>
      )}
      {ways.length > 0 && (
        <ul className="-mt-1 flex flex-col gap-2 text-[13px]" aria-label={t('other_ways')}>
          {ways.map(({ settings, when, name, beside }) => (
            <li
              key={settings.driver}
              className="flex flex-wrap items-center gap-x-4 gap-y-2 border-l-2 border-line pl-3"
            >
              <p className="min-w-52 flex-1">
                <span className="font-medium">{name}</span>
                <span className="block text-ink-2">{when ? text(when) : t('usual_way')}</span>
              </p>
              {beside ? (
                <Button small onClick={() => onChange({ program: programWay(settings) })}>
                  <Plus size={14} />
                  {t('add_way')}
                </Button>
              ) : (
                <Button small onClick={() => onChange(settings)}>
                  {t('take_way')}
                  <ArrowRight size={14} />
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
      <Finder
        // Another protocol is another search.
        key={f.driver}
        wanted={{ entry, driver: f.driver, port: f.port, options: f.options }}
        host={f.host.trim()}
        own={device?.id}
        onPick={onFound}
      />
      {driver && (
        <>
          <AddressFields
            f={f}
            driver={driver}
            device={device}
            keeper={keeper}
            password={password}
            onChange={onChange}
            onPassword={onPassword}
          />
          {broker && (
            <BoardSearch
              // Another address is another search.
              key={JSON.stringify([f.host, f.port, options.tls])}
              address={{
                host: f.host,
                port: f.port,
                options: Object.fromEntries(Object.entries(options).filter(([key]) => ofWay(driver)(key))),
                username: f.username,
                password,
                device_id: keeper?.id ?? null,
                program: false,
              }}
              device={options.device ?? ''}
              onPick={onBoard}
            />
          )}
          {broker && (
            <OptionFields
              driver={driver}
              options={options}
              which={(key) => !ofWay(driver)(key)}
              onChange={(o) => onChange({ options: o })}
            />
          )}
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
          {f.program?.driver === MAKER_PROGRAM ? (
            <ToolFields
              way={f.program}
              password={programPassword}
              onChange={(program) => onChange({ program })}
              onPassword={onProgramPassword}
            />
          ) : (
            !f.program &&
            !broker &&
            !readsProgram(driver) && (
              <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-l-2 border-line pl-3 text-[13px]">
                <p className="min-w-52 flex-1">
                  <span className="font-medium">{t('tool_way')}</span>
                  <span className="block text-ink-2">{t('tool_offer_p')}</span>
                </p>
                <Button
                  small
                  onClick={() => onChange({ program: programWay({ driver: MAKER_PROGRAM, options: {}, port: null }) })}
                >
                  <Plus size={14} />
                  {t('add_way')}
                </Button>
              </div>
            )
          )}
          {f.program && f.program.driver !== MAKER_PROGRAM && (
            <ProgramFields
              // Another address is another device to try.
              key={f.host}
              way={f.program}
              host={f.host}
              deviceId={device?.id}
              password={programPassword}
              onChange={(program) => onChange({ program })}
              onPassword={onProgramPassword}
            />
          )}
        </>
      )}
    </>
  )
}
