import { ArrowLeft, Radar } from 'lucide-react'
import { type FormEvent, useId, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { fullName, useAreas, useChange, useDevices, useDrivers, useLibrary } from '../../api/queries'
import type { Address, BrokerSearch, Device, DeviceInput, DriverInfo } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Chip, cx, ErrorNote, Field, Input, Loading, Modal, Select, Tick } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { useToasts } from '../../ui/Toasts'
import { areaOptions } from '../factory/areas'
import { LibraryBrowser } from '../library/Browser'
import { AddressFields, type Reach } from './AddressFields'
import { lenderOf, type Options } from './connection'
import { type Draft, draftsOf, isOpen, withModel } from './many'

/** Finds the devices behind one broker and adds the chosen ones in one go. */
export function AddMany({ onClose }: { onClose: () => void }) {
  const drivers = useDrivers().data
  const { t } = useI18n()
  // All of them reach the broker the same way, and nothing here depends on the board.
  const driver = drivers?.find((d) => d.transport === 'mqtt')
  if (driver) return <Dialog driver={driver} drivers={drivers ?? []} onClose={onClose} />
  return (
    <Modal wide title={t('many_title')} onClose={onClose}>
      <Loading />
    </Modal>
  )
}

function Dialog({ driver, drivers, onClose }: { driver: DriverInfo; drivers: DriverInfo[]; onClose: () => void }) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const lib = useLibrary()
  const devices = useDevices().data ?? []
  const areas = useAreas().data ?? []
  const form = useId()
  const [f, setF] = useState<Reach>({ driver: driver.id, host: '', port: null, options: {}, username: '' })
  const [password, setPassword] = useState('')
  const [chosenArea, setArea] = useState('')
  const [drafts, setDrafts] = useState<Draft[]>()
  const [picking, setPicking] = useState<string>()
  const [done, setDone] = useState(0)
  const area = chosenArea || (areas.find((a) => a.parent_id) ?? areas[0])?.id || ''
  const keeper = lenderOf(f, devices, drivers)

  const search = useChange((address: Address) => api<BrokerSearch>('POST', '/brokers/search', address))
  const look = (e: FormEvent) => {
    e.preventDefault()
    const address = { ...f, password, device_id: keeper?.id ?? null, program: false }
    search.mutate(address, { onSuccess: (r) => setDrafts(draftsOf(r.boards, f.options as Options, lib.entries)) })
  }

  const change = (key: string, c: Partial<Draft>) =>
    setDrafts((all) => all?.map((d) => (d.key === key ? { ...d, ...c } : d)))
  const chosen = drafts?.filter((d) => isOpen(d) && d.on) ?? []
  const unnamed = chosen.filter((d) => !d.modelId || !d.name.trim()).length

  const add = useChange(
    async (wanted: Draft[]) => {
      let failed = 0
      setDone(0)
      for (const d of wanted) {
        try {
          const input: DeviceInput = {
            ...f,
            asset_tag: '',
            note: '',
            poll_seconds: 15,
            program: null,
            ...d.settings,
            area_id: area,
            model_id: d.modelId,
            name: d.name.trim(),
          }
          const id = d.madeAs ?? (await api<Device>('POST', '/devices', input)).id
          change(d.key, { madeAs: id, error: undefined })
          // The account belongs to the broker, not to a device with an address of its own.
          const secret = d.claim.driver && (password ? { password } : keeper && { from: keeper.id })
          if (secret) await api('PUT', `/devices/${id}/password`, secret)
          change(d.key, { addedAs: id })
          setDone((n) => n + 1)
        } catch (error) {
          failed++
          change(d.key, { error })
        }
      }
      return failed
    },
    'devices',
    'status',
  )
  const save = (e: FormEvent) => {
    e.preventDefault()
    add.mutate(chosen, {
      onSuccess: (failed) => {
        if (failed) return
        toast({ title: t('many_done', { n: chosen.length }), text: areas.find((a) => a.id === area)?.name ?? '' })
        onClose()
      },
    })
  }

  if (picking) {
    return (
      <Modal wide title={t('form_pick')} onClose={() => setPicking(undefined)}>
        <LibraryBrowser
          height="72dvh"
          onPick={(e) => {
            setDrafts((all) => all && withModel(all, picking, e.model.id))
            setPicking(undefined)
          }}
        />
      </Modal>
    )
  }

  if (!drafts) {
    const known = knownBrokers(devices, drivers)
    return (
      <Modal
        title={t('many_title')}
        onClose={onClose}
        footer={
          <>
            <Button onClick={onClose}>{t('cancel')}</Button>
            <Button
              type="submit"
              form={form}
              variant="primary"
              busy={search.isPending}
              disabled={!f.host.trim() || !lib.ready}
            >
              {!search.isPending && <Radar size={16} />}
              {t('boards_search')}
            </Button>
          </>
        }
      >
        <form id={form} onSubmit={look} className="flex flex-col gap-4">
          <p className="text-ink-2">{t('many_p')}</p>
          {known.length > 0 && (
            // biome-ignore lint/a11y/useSemanticElements: chips that fill in the fields below
            <div role="group" aria-label={t('many_known')} className="flex flex-wrap gap-1.5">
              {known.map((b) => (
                <Chip key={keyOf(b)} on={keyOf(b) === keyOf(f)} onClick={() => setF({ ...b, driver: driver.id })}>
                  <span className="font-mono text-[13px]">{b.host}</span>
                </Chip>
              ))}
            </div>
          )}
          <AddressFields
            f={f}
            driver={driver}
            keeper={keeper}
            password={password}
            onChange={(c) => setF((old) => ({ ...old, ...c }))}
            onPassword={setPassword}
          />
          <p className="text-[13px] text-ink-2" aria-live="polite">
            {search.isPending && t('boards_listening')}
          </p>
          <ErrorNote error={search.error} />
        </form>
      </Modal>
    )
  }

  const open = drafts.filter(isOpen)
  const failed = drafts.filter((d) => d.error && !d.addedAs).length
  return (
    <Modal
      wide
      title={t('many_title')}
      onClose={onClose}
      footer={
        <>
          <p className="mr-auto text-[13px] text-ink-2" aria-live="polite">
            {add.isPending
              ? t('many_progress', { n: done, all: chosen.length + done })
              : failed
                ? t('many_failed', { n: failed })
                : !open.length
                  ? drafts.length > 0 && t('many_nothing')
                  : unnamed > 0 && t('many_missing', { n: unnamed })}
          </p>
          <Button disabled={add.isPending} onClick={() => setDrafts(undefined)}>
            <ArrowLeft size={16} />
            {t('many_back')}
          </Button>
          <Button
            type="submit"
            form={form}
            variant="primary"
            busy={add.isPending}
            disabled={!chosen.length || unnamed > 0}
          >
            {chosen.length ? t('many_add', { n: chosen.length }) : t('add_device')}
          </Button>
        </>
      }
    >
      <form id={form} onSubmit={save} className="flex flex-col gap-4">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <p>{t(drafts.length ? 'boards_found' : 'boards_none', { n: drafts.length })}</p>
            {search.data?.truncated && (
              <p className="text-[13px] text-ink-2">{t('boards_truncated', { n: drafts.length })}</p>
            )}
            {!!search.data?.closed.length && <p className="text-[13px] text-ink-2">{t('boards_closed')}</p>}
            {open.length > 1 && (
              <Tick
                className="mt-3"
                label={t('many_all')}
                checked={open.every((d) => d.on)}
                onChange={(e) => setDrafts(drafts.map((d) => (isOpen(d) ? { ...d, on: e.target.checked } : d)))}
              />
            )}
          </div>
          {open.length > 0 && (
            <Field label={t('area')} className="w-56">
              <Select value={area} onChange={(e) => setArea(e.target.value)}>
                {areaOptions(areas).map(({ area: a, depth }) => (
                  <option key={a.id} value={a.id}>
                    {'\u2003'.repeat(depth) + a.name}
                  </option>
                ))}
              </Select>
            </Field>
          )}
        </div>
        {drafts.length > 0 && (
          <ul className="border-t border-line">
            {drafts.map((d) => (
              <Found key={d.key} d={d} onChange={(c) => change(d.key, c)} onPick={() => setPicking(d.key)} />
            ))}
          </ul>
        )}
      </form>
    </Modal>
  )
}

function Found({ d, onChange, onPick }: { d: Draft; onChange: (c: Partial<Draft>) => void; onPick: () => void }) {
  const { t } = useI18n()
  const device = useDevices().data?.find((x) => x.id === d.addedAs)
  const entry = useLibrary().byId.get(device?.model_id ?? d.modelId)
  const c = d.claim
  // The maker is often the same word as the kind of board.
  const about = [...new Set([t(`board_${c.kind}`), c.maker, c.model, c.version, c.address])].filter(Boolean).join(' · ')
  const can = isOpen(d)
  return (
    <li className="grid grid-cols-[auto_44px_1fr] items-center gap-x-3 gap-y-2 border-b border-line py-3 sm:grid-cols-[auto_64px_1fr_15rem] sm:gap-x-4">
      <Tick
        label={<span className="sr-only">{d.name}</span>}
        className={cx(!can && 'invisible')}
        checked={can && d.on}
        disabled={!can}
        onChange={(e) => onChange({ on: e.target.checked })}
      />
      <span className="grid h-14 place-items-center overflow-hidden">
        {entry && <DeviceArt model={entry.model} fit={{ w: 64, h: 56, max: 1 }} />}
      </span>
      <div className="min-w-0">
        {can ? (
          <Input value={d.name} onChange={(e) => onChange({ name: e.target.value })} aria-label={t('name')} />
        ) : (
          <p className="truncate font-medium">{d.name}</p>
        )}
        <p className="mt-1 truncate text-[13px] text-ink-3" title={about}>
          {about}
        </p>
        <ErrorNote error={d.error} />
      </div>
      <div className="min-w-0 max-sm:col-start-3">
        {d.addedAs ? (
          <Link to={`/cihaz/${d.addedAs}`} className="text-[13px] text-ink-2 underline underline-offset-3">
            {t('boards_added', { name: device?.name ?? d.name })}
          </Link>
        ) : d.settings ? (
          <Button small onClick={onPick} className="max-w-full" aria-label={`${t('form_pick')}: ${d.name}`}>
            <span className="truncate">{entry ? fullName(entry) : t('many_model')}</span>
          </Button>
        ) : (
          <span className="text-[13px] text-ink-3">{t('boards_unreadable')}</span>
        )}
      </div>
    </li>
  )
}

const keyOf = (b: Pick<Reach, 'host' | 'port' | 'username'>) => `${b.host.trim().toLowerCase()} ${b.port} ${b.username}`

/** The brokers that devices of this plant already use, each once. */
function knownBrokers(devices: Device[], drivers: DriverInfo[]): Reach[] {
  const boards = new Set(drivers.filter((d) => d.transport === 'mqtt').map((d) => d.id))
  const all = devices.filter((d) => boards.has(d.driver ?? ''))
  const way = (d: Device): Reach => ({
    driver: d.driver,
    host: d.host,
    port: d.port,
    username: d.username,
    options: Object.fromEntries(Object.entries(d.options).filter(([key]) => key.startsWith('tls'))),
  })
  return [...new Map(all.map((d) => [keyOf(d), way(d)])).values()]
}
