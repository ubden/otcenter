import { ArrowRight, ChevronDown } from 'lucide-react'
import { useId, useMemo, useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { queryClient, useChange, useDemo, useDevices, useLibrary, useStatuses } from '../../api/queries'
import type { DemoAction, DemoDevice } from '../../api/types'
import { useI18n } from '../../i18n'
import { useAddress, useTypedText } from '../../ui/address'
import { Button, Chip, Chips, cx, ErrorNote, SearchInput, Select } from '../../ui/base'
import { DeviceArt, Mark, StateLabel, shown, URGENCY } from '../../ui/device'
import { type DemoRow, demoRows, partOf, siftDemo } from './lists'
import { Pager, Ready } from './parts'

const PAGE = 20

export const Demo = () => (
  <Ready query={useDemo()}>{(demo) => (demo.length ? <DemoPlant demo={demo} /> : <Install />)}</Ready>
)

function Install() {
  const { t } = useI18n()
  const install = useChange(() => api('POST', '/demo'), 'demo', 'devices', 'areas')
  return (
    <div className="flex flex-col items-start gap-3">
      <p className="text-ink-2">{t('demo_none')}</p>
      <ErrorNote error={install.error} />
      <Button variant="primary" busy={install.isPending} onClick={() => install.mutate()}>
        {t('demo_install')}
      </Button>
    </div>
  )
}

/** The virtual devices as a list. One of them is opened for what can be done to it. */
function DemoPlant({ demo }: { demo: DemoDevice[] }) {
  const { t, locale } = useI18n()
  const devices = useDevices().data
  const statuses = useStatuses()
  const { byId } = useLibrary()
  const [params, change] = useAddress()
  const [q, setQ] = useTypedText('ara')
  const [open, setOpen] = useState<string>()
  const box = useRef<HTMLUListElement>(null)

  const kind = params.get('tur') ?? ''
  const state = params.get('durum') ?? ''
  const rows = useMemo(
    () =>
      demoRows(
        demo,
        devices ?? [],
        (d) => {
          const status = statuses.get(d.id)
          return { status, state: shown(d, status), kind: byId.get(d.model_id)?.family.class }
        },
        locale,
      ),
    [demo, devices, statuses, byId, locale],
  )
  const found = useMemo(() => siftDemo(rows, { q, kind, state }, open), [rows, q, kind, state, open])
  const part = partOf(found.rows, Number(params.get('sayfa')), PAGE)
  const all = [...found.states.values()].reduce((a, b) => a + b, 0)
  /** Another choice begins at the first page, with nothing opened. */
  const choose = (values: Record<string, string>) => {
    setOpen(undefined)
    change({ sayfa: '', ...values })
  }
  return (
    <div className="max-w-3xl">
      <div className="flex flex-wrap items-center gap-2">
        <SearchInput
          value={q}
          onChange={(v) => {
            setQ(v)
            setOpen(undefined)
            if (params.has('sayfa')) change({ sayfa: '' })
          }}
          placeholder={t('demo_search')}
          className="w-full sm:w-72"
        />
        <Select
          value={kind}
          onChange={(e) => choose({ tur: e.target.value })}
          aria-label={t('kind_of_device')}
          className="max-w-64 max-sm:flex-1"
        >
          <option value="">
            {t('kind_of_device')}: {t('all')}
          </option>
          {[...found.kinds]
            .sort((a, b) => b[1] - a[1])
            .map(
              ([k, n]) =>
                k && (
                  <option key={k} value={k}>
                    {t(`k_${k}`)} ({n})
                  </option>
                ),
            )}
        </Select>
      </div>
      <Chips label={t('condition')} className="mt-3 mb-4">
        <Chip on={!state} count={all} onClick={() => choose({ durum: '' })}>
          {t('all')}
        </Chip>
        {URGENCY.filter((c) => c === state || found.states.has(c)).map((c) => (
          <Chip
            key={c}
            on={c === state}
            count={found.states.get(c) ?? 0}
            onClick={() => choose({ durum: c === state ? '' : c })}
          >
            <Mark c={c} size={12} className={c === state ? 'text-current' : ''} />
            {t(`c_${c}`)}
          </Chip>
        ))}
      </Chips>
      {part.total ? (
        <ul ref={box} tabIndex={-1} className="scroll-mt-4 divide-y divide-line border-y border-line outline-none">
          {part.rows.map((row) => (
            <Row
              key={row.host}
              row={row}
              open={row.host === open}
              onOpen={() => setOpen(row.host === open ? undefined : row.host)}
            />
          ))}
        </ul>
      ) : (
        <div className="flex flex-col items-start gap-3 py-4">
          <p role="status" className="text-ink-2">
            {t('devices_none')}
          </p>
          <Button
            onClick={() => {
              setQ('')
              choose({ ara: '', tur: '', durum: '' })
            }}
          >
            {t('filters_clear')}
          </Button>
        </div>
      )}
      <Pager
        part={part}
        list={box}
        onGo={(page) => {
          setOpen(undefined)
          change({ sayfa: page > 1 ? String(page) : '' })
        }}
      />
    </div>
  )
}

function Row({ row, open, onOpen }: { row: DemoRow; open: boolean; onOpen: () => void }) {
  const { t } = useI18n()
  const id = useId()
  const { byId } = useLibrary()
  const { host, device, status, state } = row
  return (
    <li>
      <button
        type="button"
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        onClick={onOpen}
        className="group flex min-h-14 w-full items-center gap-3.5 py-1.5 text-left transition-colors hover:bg-raised sm:-mx-3 sm:w-[calc(100%+1.5rem)] sm:rounded-xl sm:px-3"
      >
        <span aria-hidden="true" className="grid h-10 w-13 shrink-0 place-items-center">
          {device && (
            <DeviceArt model={byId.get(device.model_id)?.model} status={status ?? null} fit={{ w: 52, h: 40 }} />
          )}
        </span>
        <span className="min-w-0 flex-1">
          <span className={cx('block truncate', device ? 'font-medium' : 'text-ink-2')}>
            {device?.name ?? t('demo_removed')}
          </span>
          <span className="block truncate font-mono text-xs text-ink-3">{host}</span>
        </span>
        {state && <StateLabel c={state} className="shrink-0 text-[13px]" />}
        <ChevronDown
          size={16}
          aria-hidden="true"
          className={cx('shrink-0 text-ink-3 transition-transform duration-200', open && 'rotate-180')}
        />
      </button>
      {open && <Actions id={id} row={row} />}
    </li>
  )
}

function Actions({ id, row: { host, actions, device } }: { id: string; row: DemoRow }) {
  const { t } = useI18n()
  const act = useChange(async (action: DemoAction) => {
    await api('POST', `/demo/${host}`, action)
    // Shows the effect at once instead of at the next round.
    if (device)
      await api('POST', `/devices/${device.id}/check`).catch(() =>
        queryClient.invalidateQueries({ queryKey: ['status'] }),
      )
  })
  return (
    <div id={id} className="dock-in flex flex-col gap-3 pt-1 pb-4 sm:pl-16.5">
      <div className="flex flex-wrap gap-1.5">
        {actions.map((action) => (
          <Button
            key={action}
            small
            busy={act.isPending && act.variables === action}
            onClick={() => act.mutate(action)}
          >
            {t(`d_${action}`)}
          </Button>
        ))}
      </div>
      <ErrorNote error={act.error} />
      {device && (
        <Link
          to={`/cihaz/${device.id}`}
          viewTransition
          className="group inline-flex min-h-8 items-center gap-1 self-start text-[13px] font-medium text-ink-2 hover:text-ink"
        >
          {t('demo_open')}
          <ArrowRight size={14} className="transition-transform group-hover:translate-x-0.5" />
        </Link>
      )}
    </div>
  )
}
