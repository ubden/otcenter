import { Plus } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { useBridges, useChange, useNetwork, useWatches } from '../../api/queries'
import type { Bridge, NewBridge, Purpose } from '../../api/types'
import { useI18n } from '../../i18n'
import { useTypedText } from '../../ui/address'
import { Button, Confirm, CopyButton, cx, ErrorNote, Field, Input, Modal, SearchInput, Segmented } from '../../ui/base'
import { Mark } from '../../ui/device'
import { StageSurface } from '../../ui/stage'
import { Way } from '../copies/Way'
import { MANY, partOf, siftBridges } from './lists'
import { isSilent } from './now'
import { addressOf } from './pages'
import { Pager, Ready, Typed } from './parts'

const PAGE = 25

export function Bridges() {
  const query = useBridges()
  const { refetch } = query
  // A bridge reports all the time. An old answer would call it silent, or here when it is not.
  useEffect(() => {
    const timer = setInterval(refetch, 60_000)
    return () => clearInterval(timer)
  }, [refetch])
  return <Ready query={query}>{(list) => <BridgeList list={list} at={query.dataUpdatedAt} />}</Ready>
}

/** `at` is when the server gave the list. */
function BridgeList({ list, at }: { list: Bridge[]; at: number }) {
  const { t, error } = useI18n()
  const [q, setQ] = useTypedText('ara')
  const [page, setPage] = useState(1)
  const [adding, setAdding] = useState(false)
  const [removing, setRemoving] = useState<Bridge>()
  const box = useRef<HTMLUListElement>(null)
  const remove = useChange((id: string) => api('DELETE', `/bridges/${id}`), 'bridges', 'watches')
  const found = siftBridges(list, q)
  const part = partOf(found, page, PAGE)
  const add = <AddButton first={!list.length} onAdd={() => setAdding(true)} />
  return (
    <div className="max-w-3xl">
      {list.length ? (
        <>
          <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
            {(list.length >= MANY || q) && (
              <SearchInput
                value={q}
                onChange={(v) => {
                  setQ(v)
                  setPage(1)
                }}
                placeholder={t('bridge_search')}
                className="w-full sm:w-72"
              />
            )}
            {add}
          </div>
          {found.length ? (
            <ul ref={box} tabIndex={-1} className="scroll-mt-4 divide-y divide-line border-y border-line outline-none">
              {part.rows.map((b) => (
                <Row key={b.id} bridge={b} at={at} onRemove={() => setRemoving(b)} />
              ))}
            </ul>
          ) : (
            <p role="status" className="py-6 text-ink-2">
              {t('search_empty', { q })}
            </p>
          )}
          <Pager part={part} list={box} onGo={setPage} />
        </>
      ) : (
        <div className="overflow-hidden rounded-2xl border border-line bg-panel shadow-panel">
          <StageSurface morph={false} className="px-4 pt-6 pb-4 sm:px-7">
            <div className="relative z-2">
              <Way
                from={{ place: 'computer', name: t('bridge_from'), on: false }}
                to={{ place: 'here', name: 'OTCenter', on: true }}
                wire="none"
              />
            </div>
          </StageSurface>
          <div className="flex flex-col items-start gap-4 px-5 py-5 sm:px-7 sm:py-6">
            <h2 className="text-lg font-semibold">{t('bridge_none_h')}</h2>
            {add}
          </div>
        </div>
      )}
      {adding && (
        <Typed id="kopruler">
          <AddBridge onClose={() => setAdding(false)} />
        </Typed>
      )}
      {removing && (
        <Confirm
          title={t('bridge_remove')}
          text={t('bridge_remove_q', { name: removing.name })}
          action={t('remove')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => {
            remove.reset()
            setRemoving(undefined)
          }}
          onConfirm={() => remove.mutate(removing.id, { onSuccess: () => setRemoving(undefined) })}
        />
      )}
    </div>
  )
}

/** A bridge can only reach OTCenter over the network, so without that there is nothing to add yet. */
function AddButton({ first, onAdd }: { first: boolean; onAdd: () => void }) {
  const { t } = useI18n()
  const open = useNetwork().data?.running
  if (open === false)
    return (
      <p className="text-ink-2">
        {t('bridge_needs_network')}{' '}
        <Link to={addressOf('ag')} viewTransition className="font-medium text-accent hover:underline">
          {t('set_network')}
        </Link>
      </p>
    )
  return (
    <Button variant={first ? 'primary' : 'plain'} disabled={!open} onClick={onAdd} className="sm:ml-auto">
      <Plus size={16} />
      {t('bridge_add')}
    </Button>
  )
}

function Row({ bridge: b, at, onRemove }: { bridge: Bridge; at: number; onRemove: () => void }) {
  const { t, ago } = useI18n()
  const [telling, setTelling] = useState(false)
  const folders = useWatches().data?.filter((w) => w.bridge_id === b.id)
  const silent = isSilent(b, at)
  return (
    <li className="flex items-start gap-3 py-3">
      <Mark c={silent ? 'warning' : b.last_seen ? 'ok' : 'unknown'} className="mt-1" />
      <div className="min-w-0 flex-1">
        <p className="font-medium break-words">{b.name}</p>
        <p className={cx('text-[13px]', silent ? 'text-warn' : 'text-ink-2')}>
          {b.last_seen
            ? [b.host, t('bridge_seen', { t: ago(b.last_seen, at) })].filter(Boolean).join(' · ')
            : t('bridge_never')}
        </p>
        {!!folders?.length && (
          <p className="mt-0.5 font-mono text-xs break-all text-ink-3">{folders.map((w) => w.path).join(', ')}</p>
        )}
        {b.tools.length > 0 && (
          <ul className="mt-1.5 flex flex-wrap gap-1.5" aria-label={t('bridge_tools')}>
            {b.tools.map((x) => (
              <li key={x.name} className="rounded-md bg-raised px-2 py-0.5 text-[13px]">
                {x.name} <span className="text-ink-3">{t(`tool_is_${x.purpose}`)}</span>
              </li>
            ))}
          </ul>
        )}
      </div>
      <Button small variant="quiet" aria-label={`${t('bridge_tool_add')}: ${b.name}`} onClick={() => setTelling(true)}>
        {t('bridge_tool_add')}
      </Button>
      <Button small variant="quiet" aria-label={`${t('remove')}: ${b.name}`} onClick={onRemove}>
        {t('remove')}
      </Button>
      {telling && <AddTool bridge={b} onClose={() => setTelling(false)} />}
    </li>
  )
}

const PURPOSES: Purpose[] = ['read', 'write', 'export', 'image']
/** What an owner may want in the arguments. PowerShell takes braces for its own, so they stand in quotes. */
const PLACES = {
  read: ['folder', 'address', 'name', 'extra'],
  write: ['folder', 'address', 'name', 'extra'],
  export: ['folder', 'project'],
  image: ['folder', 'name'],
} as const satisfies Record<Purpose, unknown>

/** Only the owner of the computer decides what may be started there, so this only says how it is done. */
function AddTool({ bridge, onClose }: { bridge: Bridge; onClose: () => void }) {
  const { t } = useI18n()
  const [purpose, setPurpose] = useState<Purpose>('read')
  const tools = `C:\\${t('tool_folder')}`
  const rest =
    purpose === 'image'
      ? `--folder "D:\\${t('tool_images')}" -- "${tools}\\wimlib-imagex.exe" capture C:\\ "{folder}\\{name}.wim" --snapshot --check`
      : `--minutes 30 -- "${tools}\\${purpose}.exe" "{${purpose === 'export' ? 'project' : 'address'}}" "{folder}"`
  const command = `otcenter-bridge tool add "${t(`tool_name_${purpose}`)}" --for ${purpose} ${rest}`
  return (
    <Modal
      wide
      title={t('bridge_tool_h', { name: bridge.name })}
      onClose={onClose}
      footer={<Button onClick={onClose}>{t('close')}</Button>}
    >
      <div className="flex flex-col gap-4">
        <p className="max-w-prose text-ink-2">{t('bridge_tool_p')}</p>
        <Segmented
          label={t('bridge_tool_for')}
          value={purpose}
          onChange={setPurpose}
          options={PURPOSES.map((value) => ({ value, label: t(`tool_for_${value}`) }))}
        />
        <div className="flex flex-col items-start gap-3">
          <h3 className="font-semibold">{t('bridge_code_h')}</h3>
          <pre className="w-full rounded-xl bg-raised p-4 font-mono text-[12.5px] break-all whitespace-pre-wrap">
            {command}
          </pre>
          <CopyButton text={command} />
        </div>
        <dl className="grid gap-x-5 gap-y-1.5 text-[13px] sm:grid-cols-[auto_minmax(0,1fr)]">
          {PLACES[purpose].map((key) => (
            <div key={key} className="contents">
              <dt className="font-mono">{`{${key}}`}</dt>
              <dd className="text-ink-2">{t(key === 'folder' ? `tool_folder_${purpose}` : `tool_place_${key}`)}</dd>
            </div>
          ))}
          {(purpose === 'read' || purpose === 'write') && (
            <div className="contents">
              <dt className="font-mono">OTC_USER, OTC_PASSWORD</dt>
              <dd className="text-ink-2">{t('tool_place_password')}</dd>
            </div>
          )}
        </dl>
        <p className="max-w-prose text-[13px] text-ink-2">{t(purpose === 'image' ? 'tool_image_p' : 'tool_codes')}</p>
      </div>
    </Modal>
  )
}

function AddBridge({ onClose }: { onClose: () => void }) {
  const { t } = useI18n()
  const [name, setName] = useState('')
  const create = useChange(() => api<NewBridge>('POST', '/bridges', { name }), 'bridges')
  const command = create.data && `otcenter-bridge pair ${create.data.code} --allow "C:\\Projeler"`
  return (
    <Modal
      title={t('bridge_add')}
      wide={!!command}
      onClose={onClose}
      footer={
        command ? (
          <Button onClick={onClose}>{t('close')}</Button>
        ) : (
          <>
            <Button onClick={onClose}>{t('cancel')}</Button>
            <Button type="submit" form="add-bridge" variant="primary" busy={create.isPending}>
              {t('add')}
            </Button>
          </>
        )
      }
    >
      {command ? (
        <div className="flex flex-col items-start gap-3">
          <h3 className="font-semibold">{t('bridge_code_h')}</h3>
          <pre className="w-full rounded-xl bg-raised p-4 font-mono text-[12.5px] break-all whitespace-pre-wrap">
            {command}
            {'\notcenter-bridge run'}
          </pre>
          <CopyButton text={command} />
          <p className="max-w-prose text-ink-2">{t('bridge_code_p')}</p>
        </div>
      ) : (
        <form
          id="add-bridge"
          className="flex flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault()
            create.mutate()
          }}
        >
          <Field label={t('bridge_name')}>
            <Input value={name} maxLength={80} onChange={(e) => setName(e.target.value)} required />
          </Field>
          <ErrorNote error={create.error} />
        </form>
      )}
    </Modal>
  )
}
