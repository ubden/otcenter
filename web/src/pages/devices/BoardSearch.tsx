import { Check, Radar } from 'lucide-react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { useChange, useDevices } from '../../api/queries'
import type { Address, BrokerSearch, Claim, DeviceInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote } from '../../ui/base'
import { settingsFor } from './connection'

/** Listens at the broker and shows the boards that announce themselves there. */
export function BoardSearch({
  address,
  device,
  onPick,
}: {
  address: Address
  /** Name of the board that stands in the form now. */
  device: string
  onPick: (settings: Partial<DeviceInput>, claim: Claim) => void
}) {
  const { t } = useI18n()
  const devices = useDevices().data ?? []
  const search = useChange(() => api<BrokerSearch>('POST', '/brokers/search', address))
  const found = search.data
  return (
    <div className="flex flex-col gap-3 rounded-xl border border-line bg-raised/40 p-3.5">
      <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <p className="min-w-0 flex-1 basis-52 text-[13px] text-ink-2" aria-live="polite">
          {search.isPending
            ? t('boards_listening')
            : found
              ? t(found.boards.length ? 'boards_found' : 'boards_none', { n: found.boards.length })
              : t('boards_hint')}
        </p>
        <Button small busy={search.isPending} disabled={!address.host.trim()} onClick={() => search.mutate()}>
          <Radar size={15} className={cx(search.isPending && 'animate-spin motion-reduce:animate-none')} />
          {t(found ? 'boards_again' : 'boards_search')}
        </Button>
      </div>
      <ErrorNote error={search.error} />
      {!!found?.boards.length && (
        <ul className="-mx-1.5 flex max-h-72 flex-col overflow-y-auto">
          {found.boards.map(({ claim: c, device_id }) => {
            const settings = settingsFor(c, address.options)
            const added = devices.find((d) => d.id === device_id)
            const chosen = !!device && c.options.device === device
            const about = [t(`board_${c.kind}`), c.model, c.version, c.address].filter(Boolean).join(' · ')
            return (
              <li key={`${c.kind} ${c.id}`} className="flex items-center gap-3 rounded-lg px-1.5 py-2">
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">{c.name || c.id}</p>
                  <p className="truncate text-[13px] text-ink-3" title={about}>
                    {about}
                  </p>
                </div>
                {added ? (
                  <Link
                    to={`/cihaz/${added.id}`}
                    className="shrink-0 text-[13px] text-ink-2 underline underline-offset-3"
                  >
                    {t('boards_added', { name: added.name })}
                  </Link>
                ) : chosen ? (
                  <span className="inline-flex h-8 shrink-0 items-center gap-1.5 text-[13px] font-medium">
                    <Check size={15} aria-hidden="true" />
                    {t('boards_chosen')}
                  </span>
                ) : settings ? (
                  <Button
                    small
                    onClick={() => onPick(settings, c)}
                    aria-label={`${t('boards_take')}: ${c.name || c.id}`}
                  >
                    {t('boards_take')}
                  </Button>
                ) : (
                  <span className="shrink-0 text-[13px] text-ink-3">{t('boards_unreadable')}</span>
                )}
              </li>
            )
          })}
        </ul>
      )}
      {found?.truncated && (
        <p className="text-[13px] text-ink-2">{t('boards_truncated', { n: found.boards.length })}</p>
      )}
      {!!found?.closed.length && <p className="text-[13px] text-ink-2">{t('boards_closed')}</p>}
    </div>
  )
}
