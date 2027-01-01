import { KeyRound } from 'lucide-react'
import { type FormEvent, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import { useNavigate } from 'react-router'
import { api } from '../../api/client'
import { type Entry, useAreas, useChange, useDevices, useDrivers, useLibrary, useStatus } from '../../api/queries'
import type { ConnectionResult, Device, DeviceInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field, Input, Modal, Segmented, Select } from '../../ui/base'
import { STAGE_ACTION } from '../../ui/stage'
import { useToasts } from '../../ui/Toasts'
import { ConnectionFields } from '../devices/ConnectionFields'
import {
  lenderOf,
  type Options,
  programLeft,
  settingsOf,
  unconfirmedKey,
  unknownCertificate,
} from '../devices/connection'
import { FormStage, statusOf, TestResult } from '../devices/FormStage'
import { Finder } from '../devices/finder/Finder'
import { type Hit, hintsOf, hitFor, nameOf, settingsOfHit } from '../devices/finder/found'
import { DeviceCertificate, HostKey } from '../devices/HostKey'
import { areaOptions } from '../factory/areas'
import { LibraryBrowser } from '../library/Browser'
import { useFlow } from '../library/flow'
import { recognise } from '../library/search'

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

/** These ask for a password or a key and for no name of a user. */
const NO_USER = ['esphome', 'shelly']

const connectionOf = (d: DeviceInput) => JSON.stringify([d.driver, d.host, d.port, d.options, d.username])

export function DeviceForm({ device, entry, areaId, at, onClose }: Props) {
  const { t } = useI18n()
  const go = useNavigate()
  const toast = useToasts((s) => s.show)
  const lib = useLibrary()
  const areas = useAreas().data ?? []
  const status = useStatus(device?.id)
  const [picking, setPicking] = useState(!device && !entry)
  const [moving, flow] = useFlow<string>()
  const [pickBy, setPickBy] = useState<'library' | 'network'>('library')
  /** Found in the network before anybody knows which model it is. */
  const [nameless, setNameless] = useState<Hit>()
  /** The device that was found asks who is there. */
  const [isLocked, setLocked] = useState(false)
  const form = useRef<HTMLFormElement>(null)
  const [password, setPassword] = useState('')
  const [programPassword, setProgramPassword] = useState('')
  const [f, setF] = useState<DeviceInput>(() =>
    device
      ? { ...device }
      : {
          area_id: areaId ?? '',
          model_id: entry?.model.id ?? '',
          name: '',
          asset_tag: '',
          note: '',
          host: '',
          username: '',
          poll_seconds: 15,
          program: null,
          ...(entry ? settingsOf(entry.family) : { driver: null, options: {}, port: null }),
        },
  )
  const input = { ...f, area_id: f.area_id || (areas.find((a) => a.parent_id) ?? areas[0])?.id || '' }
  const change = (c: Partial<DeviceInput>) =>
    setF((old) => ({ ...old, ...(c.driver !== undefined && { program: programLeft(old.program, c.driver) }), ...c }))
  const picked = lib.byId.get(f.model_id)
  const devices = useDevices().data ?? []
  const drivers = useDrivers().data ?? []
  // Without a typed password the stored one of this device is meant.
  const keeperOf = (c: DeviceInput) => (device?.has_password ? device : lenderOf(c, devices, drivers))
  const keeper = keeperOf(f)

  const test = useChange((c: DeviceInput) =>
    api<ConnectionResult>('POST', '/devices/test', {
      driver: c.driver,
      host: c.host,
      port: c.port,
      options: c.options,
      username: c.username,
      password,
      device_id: keeperOf(c)?.id ?? null,
    }),
  )
  /** What was tested is no longer what stands in the form. */
  const connect = (c: Partial<DeviceInput>) => {
    test.reset()
    setLocked(false)
    change(c)
  }
  /** Goes on with a device from the network: tries it at once, or asks for what it asks for. */
  const reach = (hit: Hit, c: Partial<DeviceInput>) => {
    const next = { ...f, ...c }
    const asks = !!hit.way?.asks_password && !password && !keeperOf(next)
    flushSync(() => {
      connect(c)
      setLocked(asks)
      setPicking(false)
    })
    if (!asks) return test.mutate(next)
    const first = NO_USER.includes(next.driver ?? '') || next.username ? 'password' : 'user'
    form.current?.querySelector<HTMLInputElement>(`[data-login=${first}]`)?.focus()
  }
  const choose = (e: Entry, hit?: Hit) => {
    const usual = settingsOf(e.family)
    const c = { model_id: e.model.id, program: null, ...usual }
    if (hit) {
      const its = hitFor(hit, e)
      return reach(its, { ...c, ...settingsOfHit(its, usual), name: f.name || nameOf(hit) })
    }
    // The same model again keeps the settings that were typed in.
    if (e.model.id !== f.model_id) connect(c)
    setPicking(false)
  }
  // When only the password or the place fails, the device already exists and the next try must not make a second one.
  const made = useRef(device?.id)
  const save = useChange(
    async () => {
      const saved = made.current
        ? await api<Device>('PUT', `/devices/${made.current}`, input)
        : await api<Device>('POST', '/devices', input)
      made.current = saved.id
      const secret = password ? { password } : keeper && keeper.id !== saved.id && { from: keeper.id }
      if (secret) await api('PUT', `/devices/${saved.id}/password`, secret)
      if (input.program && programPassword) {
        await api('PUT', `/devices/${saved.id}/password`, { password: programPassword, program: true })
      }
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
        // From the plan nobody leaves; everywhere else the page of the device is open now.
        toast({ title: d.name, text: t('saved'), to: at && `/cihaz/${d.id}` })
        if (!device && !at) go(`/cihaz/${d.id}`)
      },
    })
  }

  if (picking) {
    return (
      <Modal wide title={t('form_pick')} onClose={() => (f.model_id ? setPicking(false) : onClose())}>
        <div className="flex h-[78dvh] min-h-0 flex-col gap-4">
          <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
            <Segmented
              label={t('form_pick')}
              value={pickBy}
              onChange={(by) => {
                setPickBy(by)
                setNameless(undefined)
              }}
              options={[
                { value: 'library', label: t('pick_library') },
                { value: 'network', label: t('pick_network') },
              ]}
            />
            {nameless && (
              <p role="status" className="text-[13px] text-ink-2">
                {t('seek_kept', { ip: nameless.found.address })}
              </p>
            )}
          </div>
          {pickBy === 'network' ? (
            <div className="min-h-0 flex-1 overflow-y-auto">
              <Finder
                isWhole
                wanted={{}}
                onPick={(hit) => {
                  if (hit.entry) return choose(hit.entry, hit)
                  setNameless(hit)
                  setPickBy('library')
                }}
              />
            </div>
          ) : (
            <div className="min-h-0 flex-1">
              <LibraryBrowser
                height="100%"
                moving={moving}
                first={nameless && hintsOf(nameless)}
                onPick={(e) => flow(e.model.id, () => flushSync(() => choose(e, nameless)))}
              />
            </div>
          )}
        </div>
      </Modal>
    )
  }

  const tested = test.data ? statusOf(test.data, test.submittedAt) : null
  const known = device && connectionOf(device) === connectionOf(f) ? status : null
  const newKey = unconfirmedKey(tested ?? known)
  const certificate = unknownCertificate(test.error)
  const named = recognise(lib.entries, tested?.identity)
  const stationName = !f.name && tested?.identity?.name
  return (
    <Modal
      title={device ? device.name : t('add_device')}
      onClose={onClose}
      aside={
        <FormStage
          entry={picked}
          status={tested ?? known ?? null}
          moving={!!moving && moving === picked?.model.id}
          onChange={() => setPicking(true)}
        >
          {!certificate && <ErrorNote error={test.error} />}
          {certificate ? (
            <DeviceCertificate
              seen={certificate}
              changed={!!(f.options as Options).tls_sha256}
              onAccept={() => {
                const options = { ...f.options, tls_sha256: certificate }
                connect({ options })
                test.mutate({ ...f, options })
              }}
            />
          ) : newKey ? (
            <HostKey
              {...newKey}
              onAccept={() => {
                const options = { ...f.options, host_key: newKey.seen }
                connect({ options })
                test.mutate({ ...f, options })
              }}
            />
          ) : (
            tested && <TestResult status={tested} driver={f.driver} />
          )}
          {named && (
            <div className="mt-2 pl-6 text-[13px]">
              {named.model.id === f.model_id ? (
                <p className="text-ink-2">{t('form_same_model')}</p>
              ) : (
                <>
                  <p>{t('form_recognised', { name: named.model.name })}</p>
                  <button
                    type="button"
                    className={`${STAGE_ACTION} mt-2`}
                    // Only the model: the settings that just worked stay.
                    onClick={() => change({ model_id: named.model.id })}
                  >
                    {t('form_take_model')}
                  </button>
                </>
              )}
            </div>
          )}
          {isLocked && (
            <p role="status" className="flex items-start gap-2.5 border-t border-ink/12 pt-4 text-[13px]">
              <KeyRound size={15} className="mt-0.5 shrink-0" aria-hidden="true" />
              {t('seek_type_password')}
            </p>
          )}
          {!tested && !test.error && !known && !isLocked && f.driver && (
            <p className="text-center text-[13px] text-ink-3 max-md:hidden">{t('form_untested')}</p>
          )}
        </FormStage>
      }
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="device-form" variant="primary" busy={save.isPending}>
            {t(device ? 'save' : 'create_device')}
          </Button>
        </>
      }
    >
      <form ref={form} id="device-form" onSubmit={submit} className="flex flex-col gap-4">
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t('name')} hint={t('form_name_hint')}>
            <Input value={f.name} onChange={(e) => change({ name: e.target.value })} required autoFocus />
          </Field>
          <Field label={t('area')}>
            <Select value={input.area_id} onChange={(e) => change({ area_id: e.target.value })}>
              {areaOptions(areas).map(({ area, depth }) => (
                <option key={area.id} value={area.id}>
                  {'\u2003'.repeat(depth) + area.name}
                </option>
              ))}
            </Select>
          </Field>
          {stationName && (
            <Button
              small
              className="-mt-1 justify-self-start sm:col-span-2"
              onClick={() => change({ name: stationName })}
            >
              {t('form_take_name', { name: stationName })}
            </Button>
          )}
          <Field label={`${t('asset_tag')} (${t('optional')})`}>
            <Input value={f.asset_tag} onChange={(e) => change({ asset_tag: e.target.value })} />
          </Field>
          <Field label={`${t('note')} (${t('optional')})`}>
            <Input value={f.note} onChange={(e) => change({ note: e.target.value })} />
          </Field>
        </div>
        <h3 className="mt-2 border-t border-line pt-5 font-semibold">{t('connection')}</h3>
        <ConnectionFields
          f={f}
          entry={picked}
          device={device}
          keeper={keeper}
          password={password}
          programPassword={programPassword}
          testing={test.isPending}
          // How often to look and where the program comes from say nothing about what was tested.
          onChange={(c) => (['poll_seconds', 'program'].includes(Object.keys(c).join()) ? change(c) : connect(c))}
          onPassword={(p) => {
            test.reset()
            setLocked(false)
            setPassword(p)
          }}
          onProgramPassword={setProgramPassword}
          onTest={() => test.mutate(f)}
          onBoard={(settings, claim) => connect({ ...settings, name: f.name || claim.name || claim.id })}
          onFound={(hit) => reach(hit, { ...settingsOfHit(hit, f), name: f.name || nameOf(hit) })}
        />
        <ErrorNote error={save.error} />
      </form>
    </Modal>
  )
}
