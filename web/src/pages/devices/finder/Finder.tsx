import { Check, ChevronDown, KeyRound, Network, Radar, X } from 'lucide-react'
import { type KeyboardEvent, useId, useMemo, useState } from 'react'
import { Link } from 'react-router'
import { type Entry, familyName, useDevices, useDrivers, useLibrary } from '../../../api/queries'
import type { DeviceInput } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, Input } from '../../../ui/base'
import { DeviceArt } from '../../../ui/device'
import { type Hit, hits, nameOf, sorted, type Wanted } from './found'
import { useFinder, useNetworks } from './useFinder'

/** The range that was searched last, so that nobody types it for every device. */
const KEPT = 'otcenter.range'

interface Props {
  /** The model and the protocol that are looked for. Without them everything that answers is shown. */
  wanted: Wanted & Partial<Pick<DeviceInput, 'port' | 'options'>>
  /** The address that stands in the form now. */
  host?: string
  /** The device whose form this is. */
  own?: string
  /** Has a window of its own, so that the list may be as long as it gets. */
  isWhole?: boolean
  onPick: (hit: Hit) => void
}

/** Looks for devices in the network when somebody asks for it, and connects to one with a click. */
export function Finder({ wanted, host, own, isWhole, onPick }: Props) {
  const { t } = useI18n()
  const id = useId()
  const lib = useLibrary()
  const drivers = useDrivers().data ?? []
  const networks = useNetworks().data ?? []
  const finder = useFinder()
  const [typed, setTyped] = useState(() => localStorage.getItem(KEPT) ?? undefined)
  /** Somebody wants to see whatever there is, not only what speaks the chosen protocol. */
  const [all, setAll] = useState(false)
  const [more, setMore] = useState(false)
  const range = typed ?? networks[0]?.range ?? ''
  const { entry, driver, port, options } = wanted
  const protocol = drivers.find((d) => d.id === driver)
  const isBehindBroker = protocol?.transport === 'mqtt'
  const isReachedOnly = !protocol || protocol.id === 'ping' || protocol.id === 'tcp'
  const list = useMemo(
    () => sorted(hits(finder.found, { entry, driver, isBehindBroker }, lib.entries), { entry, driver }, all),
    [finder.found, entry, driver, isBehindBroker, lib.entries, all],
  )
  const busy = finder.state === 'running'
  const count = list.first.length + list.others.length

  const start = (everything: boolean) => {
    if (!range.trim()) return
    localStorage.setItem(KEPT, range.trim())
    setAll(everything)
    setMore(false)
    finder.start({
      range: range.trim(),
      ...(!everything && driver && { driver, port: port ?? undefined, options }),
    })
  }
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'Enter') return
    // The field stands inside the form of the device, which would be saved.
    e.preventDefault()
    if (!busy) start(all)
  }
  const rows = (some: Hit[]) =>
    some.map((h) => (
      <Row key={h.found.address} hit={h} wanted={entry} isChosen={h.found.address === host} own={own} onPick={onPick} />
    ))

  return (
    <section
      aria-label={t('seek')}
      className="flex flex-col gap-3 rounded-xl border border-line bg-raised/40 p-3.5"
      aria-busy={busy}
    >
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <label htmlFor={`${id}-range`} className="min-w-0 flex-1 basis-52 text-[13px] text-ink-2">
          {entry && protocol && !isReachedOnly
            ? t('seek_hint_model', { protocol: protocol.name })
            : entry
              ? t('seek_hint_reach')
              : t('seek_hint')}
        </label>
        <div className="flex items-center gap-2 max-sm:w-full">
          <Input
            id={`${id}-range`}
            value={range}
            onChange={(e) => setTyped(e.target.value)}
            onKeyDown={onKey}
            list={`${id}-networks`}
            aria-label={t('seek_range')}
            title={t('seek_range_hint')}
            placeholder="192.168.0.0/24"
            className="w-44 font-mono max-sm:min-w-0 max-sm:flex-1"
            spellCheck={false}
            autoComplete="off"
          />
          <datalist id={`${id}-networks`}>
            {networks.map((n) => (
              <option key={n.range} value={n.range}>
                {n.address ? t('seek_own', { ip: n.address }) : t('seek_demo')}
              </option>
            ))}
          </datalist>
          {busy ? (
            <Button onClick={finder.stop}>
              <X size={15} />
              {t('seek_stop')}
            </Button>
          ) : (
            <Button variant={entry ? 'plain' : 'primary'} disabled={!range.trim()} onClick={() => start(false)}>
              <Radar size={15} />
              {t(finder.state === 'idle' ? 'seek_start' : 'seek_again')}
            </Button>
          )}
        </div>
      </div>
      {busy && (
        <div
          role="progressbar"
          aria-label={t('seek_running')}
          aria-valuemin={0}
          aria-valuemax={finder.total || 1}
          aria-valuenow={finder.done}
          className="h-1 overflow-hidden rounded-full bg-line"
        >
          <span
            className="block h-full rounded-full bg-ink-2 transition-[width] duration-300 motion-reduce:transition-none"
            style={{ width: `${finder.total ? Math.max(2, (finder.done / finder.total) * 100) : 2}%` }}
          />
        </div>
      )}
      <p role="status" className={cx('text-[13px] text-ink-2', finder.state === 'idle' && 'sr-only')}>
        {busy
          ? t('seek_progress', { done: finder.done, total: finder.total || '…', n: count })
          : finder.state !== 'idle' &&
            !finder.error &&
            (count ? t(finder.state === 'done' ? 'seek_done' : 'seek_stopped', { n: count, total: finder.done }) : '')}
      </p>
      <ErrorNote error={finder.error} />
      {finder.state === 'done' && !finder.error && !list.first.length && (
        <div className="text-[13px] text-ink-2">
          <p className="font-medium text-ink">
            {all || !protocol ? t('seek_none') : t('seek_none_protocol', { protocol: protocol.name })}
          </p>
          <ul className="mt-1.5 list-disc pl-4.5">
            {(
              [
                'seek_why_net',
                'seek_why_wall',
                'seek_why_off',
                ...(all || !protocol ? [] : ['seek_why_open' as const]),
              ] as const
            ).map((key) => (
              <li key={key}>{t(key)}</li>
            ))}
          </ul>
        </div>
      )}
      {count > 0 && (
        <ul className={cx('-mx-1.5 flex flex-col', !isWhole && 'max-h-96 overflow-y-auto')}>
          {rows(list.first)}
          {list.others.length > 0 && (
            <li className="px-1.5 pt-1">
              <button
                type="button"
                aria-expanded={more}
                onClick={() => setMore(!more)}
                className="inline-flex items-center gap-1.5 text-[13px] text-ink-2 hover:text-ink"
              >
                <ChevronDown size={14} className={cx('transition-transform', more && 'rotate-180')} />
                {t('seek_others', { n: list.others.length })}
              </button>
            </li>
          )}
          {more && rows(list.others)}
        </ul>
      )}
      {!busy &&
        finder.state !== 'idle' &&
        !all &&
        protocol &&
        !isReachedOnly &&
        !list.first.some((h) => h.fit === 'model') && (
          <Button small className="self-start" onClick={() => start(true)}>
            {t('seek_everything')}
          </Button>
        )}
    </section>
  )
}

function Row({
  hit,
  wanted,
  isChosen,
  own,
  onPick,
}: {
  hit: Hit
  wanted: Entry | undefined
  isChosen: boolean
  own: string | undefined
  onPick: (hit: Hit) => void
}) {
  const { t } = useI18n()
  const drivers = useDrivers().data ?? []
  const devices = useDevices().data ?? []
  const { found: d, entry, way, fit } = hit
  const id = way?.identity
  const name =
    entry?.model.name ?? id?.model ?? id?.name ?? (d.maker && t('seek_of', { maker: d.maker })) ?? t('seek_unnamed')
  const known = d.known.filter((x) => x !== own).flatMap((x) => devices.find((o) => o.id === x) ?? [])
  const about = [
    entry ? `${entry.vendor.name} ${familyName(entry)}` : id?.vendor,
    id?.order_code,
    id?.firmware,
    id?.name !== name && id?.name,
    way && way.driver !== 'ping' && drivers.find((x) => x.id === way.driver)?.name,
    // The maker of the card says something new only while the device itself is silent.
    d.maker && !id?.vendor && !entry && name !== t('seek_of', { maker: d.maker }) && t('seek_of', { maker: d.maker }),
    d.ports.includes(5900) && t('seek_screen'),
    d.ports.includes(1883) && t('seek_broker'),
    d.mac,
  ]
    .filter(Boolean)
    .join(' · ')
  return (
    <li className="flex items-center gap-3 rounded-lg px-1.5 py-2">
      <span className="grid size-11 shrink-0 place-items-center" aria-hidden="true">
        {entry ? (
          <DeviceArt model={entry.model} fit={{ w: 44, h: 44 }} />
        ) : (
          <Network size={20} strokeWidth={1.5} className="text-ink-3" />
        )}
      </span>
      <div className="min-w-0 flex-1">
        <p className="flex flex-wrap items-baseline gap-x-2.5">
          <span className="min-w-0 truncate font-medium">{name}</span>
          <span className="font-mono text-[13px] text-ink-2">{d.address}</span>
          {fit === 'model' && <span className="text-[13px] font-medium text-ok">{t('seek_fit_model')}</span>}
          {wanted && fit === 'other' && entry && <span className="text-[13px] text-ink-3">{t('seek_fit_other')}</span>}
          {d.is_this_computer && <span className="text-[13px] text-ink-3">{t('network_here')}</span>}
          {known[0] && (
            <Link
              to={`/cihaz/${known[0].id}`}
              className="max-w-64 truncate text-[13px] text-ink-2 underline underline-offset-3"
            >
              {t('boards_added', { name: known[0].name })}
            </Link>
          )}
        </p>
        <p className="truncate text-[13px] text-ink-3" title={about}>
          {about}
        </p>
      </div>
      {isChosen ? (
        <span className="inline-flex h-8 shrink-0 items-center gap-1.5 text-[13px] font-medium">
          <Check size={15} aria-hidden="true" />
          {t('boards_chosen')}
        </span>
      ) : (
        <Button
          small
          className="shrink-0"
          onClick={() => onPick(hit)}
          aria-label={[t('seek_connect'), name, d.address, nameOf(hit) !== name && nameOf(hit)]
            .filter(Boolean)
            .join(' ')}
          title={way?.asks_password ? t('seek_locked') : undefined}
        >
          {way?.asks_password && <KeyRound size={14} />}
          {t('seek_connect')}
        </Button>
      )}
    </li>
  )
}
