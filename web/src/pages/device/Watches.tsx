import { Plus, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { api } from '../../api/client'
import { useBridges, useCan, useChange, useRetry, useWatches } from '../../api/queries'
import { computerOf, offered } from '../../api/tools'
import type { Device, Watch } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, ErrorNote, Field, Heading, IconButton, Input, Loading, Modal, Select } from '../../ui/base'
import { Mark } from '../../ui/device'

/** Project folders of the vendor's software that OTCenter keeps an eye on. */
export function Watches({ device }: { device: Device }) {
  const { t, ago, error } = useI18n()
  const { data: watches, error: unread } = useWatches()
  const list = watches?.filter((w) => w.device_id === device.id)
  const retry = useRetry()
  const bridges = useBridges().data ?? []
  const admin = useCan('admin')
  const engineer = useCan('engineer')
  const [adding, setAdding] = useState(false)
  const [removing, setRemoving] = useState<Watch>()
  const remove = useChange((id: string) => api('DELETE', `/watches/${id}`), 'watches', 'backups')
  const bridgeOf = (w: Watch) => bridges.find((b) => b.id === w.bridge_id)
  const silent = (w: Watch) => {
    const bridge = bridgeOf(w)
    return !!bridge && (bridge.last_seen ?? 0) < Date.now() - 5 * 60_000
  }
  const detail = (w: Watch) => {
    const bridge = bridgeOf(w)
    if (silent(w)) return t('bridge_silent', { name: bridge?.name ?? '' })
    if (w.state === 'error' && w.detail === 'not_allowed') return t('watch_not_allowed', { name: bridge?.name ?? '' })
    if (w.state === 'new') return t('watch_new')
    if (w.state === 'waiting') {
      if (w.detail === 'export') return t('watch_exporting', { program: w.tool })
      return t(w.detail === 'in_use' ? 'watch_in_use' : 'watch_settling')
    }
    if (w.detail.startsWith('export: ')) return t('watch_export_failed', { program: w.tool, detail: w.detail.slice(8) })
    if (w.state === 'error') return w.detail === 'empty' ? t('watch_empty') : t('watch_error', { detail: w.detail })
    return w.changed_at ? t('watch_changed', { t: ago(w.changed_at) }) : t('watch_ok')
  }
  const may = admin || (engineer && bridges.length > 0)
  return (
    <section>
      <Heading
        actions={
          may && (
            <Button small variant="quiet" onClick={() => setAdding(true)}>
              <Plus size={14} />
              {t('add')}
            </Button>
          )
        }
      >
        {t('watches')}
      </Heading>
      {!list ? (
        unread ? (
          <ErrorNote error={unread} onRetry={retry} />
        ) : (
          <Loading className="px-0 py-3 sm:px-0" />
        )
      ) : list.length ? (
        <ul className="divide-y divide-line border-y border-line">
          {list.map((w) => (
            <li key={w.id} className="flex items-start gap-3 py-3">
              <Mark
                c={
                  w.state === 'error' || w.detail.startsWith('export: ') || silent(w)
                    ? 'warning'
                    : w.state === 'ok'
                      ? 'ok'
                      : 'unknown'
                }
                className="mt-1"
              />
              <div className="min-w-0 flex-1">
                <p className="font-mono text-[13px] leading-snug break-all">{w.path}</p>
                <p className="mt-0.5 text-[13px] text-ink-2">
                  {[bridgeOf(w)?.name, w.pattern, w.tool].filter(Boolean).map((x) => `${x} · `)}
                  {detail(w)}
                </p>
              </div>
              {engineer && (
                <IconButton label={t('watch_remove')} className="-mt-1" onClick={() => setRemoving(w)}>
                  <Trash2 size={15} />
                </IconButton>
              )}
            </li>
          ))}
        </ul>
      ) : (
        <p className="max-w-prose text-ink-2">{t('watches_none')}</p>
      )}
      {adding && <AddWatch device={device} onClose={() => setAdding(false)} />}
      {removing && (
        <Confirm
          title={t('watch_remove')}
          text={t('watch_remove_q', { path: removing.path })}
          action={t('remove')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => setRemoving(undefined)}
          onConfirm={() => remove.mutate(removing.id, { onSuccess: () => setRemoving(undefined) })}
        />
      )}
    </section>
  )
}

function AddWatch({ device, onClose }: { device: Device; onClose: () => void }) {
  const { t } = useI18n()
  const admin = useCan('admin')
  const bridges = useBridges().data ?? []
  const [place, setPlace] = useState(admin ? '' : (bridges[0]?.id ?? ''))
  const [path, setPath] = useState('')
  const [pattern, setPattern] = useState('')
  const [tool, setTool] = useState('')
  const bridge = bridges.find((b) => b.id === place)
  const programs = offered(bridge, 'export')
  const create = useChange(
    () => api('POST', `/devices/${device.id}/watches`, { bridge_id: place || null, path, pattern, tool }),
    'watches',
    'backups',
  )
  return (
    <Modal
      title={t('watch_add')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="add-watch" variant="primary" busy={create.isPending}>
            {t('add')}
          </Button>
        </>
      }
    >
      <form
        id="add-watch"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          create.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <p className="text-ink-2">{t('watch_p')}</p>
        <Field label={t('watch_place')} hint={bridges.length ? undefined : t('watch_place_hint')}>
          <Select
            value={place}
            onChange={(e) => {
              setPlace(e.target.value)
              setTool('')
            }}
          >
            {admin && <option value="">{t('watch_place_server')}</option>}
            {bridges.map((b) => (
              <option key={b.id} value={b.id}>
                {computerOf(b)}
              </option>
            ))}
          </Select>
        </Field>
        <Field label={t('watch_path')} hint={t(place ? 'watch_path_bridge' : 'watch_path_hint')}>
          <Input value={path} onChange={(e) => setPath(e.target.value)} className="font-mono" required />
        </Field>
        <Field label={`${t('watch_pattern')} (${t('optional')})`} hint={t('watch_pattern_hint')}>
          <Input
            value={pattern}
            onChange={(e) => setPattern(e.target.value)}
            placeholder="*.L5X;*.ACD"
            className="font-mono"
          />
        </Field>
        {bridge && (
          <Field
            label={`${t('watch_tool')} (${t('optional')})`}
            hint={t(programs.length ? 'watch_tool_p' : 'watch_tool_none', { name: bridge.name })}
          >
            <Select value={tool} disabled={!programs.length} onChange={(e) => setTool(e.target.value)}>
              <option value="">{t('watch_tool_off')}</option>
              {programs.map((name) => (
                <option key={name}>{name}</option>
              ))}
            </Select>
          </Field>
        )}
        <ErrorNote error={create.error} />
      </form>
    </Modal>
  )
}
