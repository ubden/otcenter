import { Ellipsis, LayoutGrid, Map as MapIcon, Plus } from 'lucide-react'
import { type FormEvent, useState } from 'react'
import { useSearchParams } from 'react-router'
import { api } from '../../api/client'
import { useAreas, useCan, useChange, useDevices, useStatuses } from '../../api/queries'
import type { Area } from '../../api/types'
import { useI18n } from '../../i18n'
import {
  Button,
  Confirm,
  cx,
  ErrorNote,
  Field,
  IconButton,
  Input,
  Menu,
  MenuItem,
  Modal,
  Segmented,
} from '../../ui/base'
import { Mark, shown, worst } from '../../ui/device'
import { DeviceForm } from '../device/DeviceForm'
import { areaOptions, within } from './areas'
import { Layout } from './Layout'
import { Sections } from './Sections'

type View = 'yerlesim' | 'bolumler'

export function FactoryPage() {
  const { t, error } = useI18n()
  const [params, setParams] = useSearchParams()
  const areas = useAreas().data ?? []
  const devices = useDevices().data ?? []
  const statuses = useStatuses()
  const engineer = useCan('engineer')
  const root = areas.find((a) => !a.parent_id)
  const area = areas.find((a) => a.id === params.get('bolum')) ?? root
  const view = (params.get('gorunum') ?? 'yerlesim') as View
  const [dialog, setDialog] = useState<'add' | 'new-area' | 'rename' | 'delete'>()
  const show = (change: Record<string, string>) =>
    setParams({ ...Object.fromEntries(params), ...change }, { replace: true })
  const remove = useChange((a: Area) => api('DELETE', `/areas/${a.id}`), 'areas')

  if (!area || !root) return null
  const state = (a: Area) => {
    const ids = within(areas, a.id)
    return worst(devices.filter((d) => ids.has(d.area_id)).map((d) => shown(d, statuses.get(d.id))))
  }

  return (
    <div className="flex h-full flex-col">
      <header className="flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-line bg-panel px-4 py-2.5">
        <Segmented<View>
          label={t('nav_factory')}
          value={view}
          onChange={(v) => show({ gorunum: v })}
          options={[
            {
              value: 'yerlesim',
              label: (
                <>
                  <MapIcon size={15} />
                  {t('view_layout')}
                </>
              ),
            },
            {
              value: 'bolumler',
              label: (
                <>
                  <LayoutGrid size={15} />
                  {t('view_sections')}
                </>
              ),
            },
          ]}
        />
        <nav
          aria-label={t('areas')}
          className="order-last flex max-h-[4.5rem] w-full flex-wrap items-center gap-1 overflow-y-auto 2xl:order-none 2xl:w-auto 2xl:flex-1"
        >
          {areaOptions(areas).map(({ area: a, depth }) => (
            <button
              key={a.id}
              type="button"
              aria-current={a.id === area.id}
              onClick={() => show({ bolum: a.id })}
              className={cx(
                'inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md px-2.5 whitespace-nowrap',
                a.id === area.id ? 'bg-accent-soft font-medium' : 'text-ink-2 hover:bg-raised hover:text-ink',
              )}
            >
              <Mark c={state(a)} size={12} />
              {depth ? a.name : t('whole_plant')}
            </button>
          ))}
          {engineer && (
            <IconButton label={t('add_area')} onClick={() => setDialog('new-area')}>
              <Plus size={16} />
            </IconButton>
          )}
        </nav>
        <span className="flex-1 2xl:hidden" />
        {engineer && (
          <>
            <Menu
              trigger={(open, toggle) => (
                <IconButton label={`${t('edit')}: ${area.name}`} aria-expanded={open} onClick={toggle}>
                  <Ellipsis size={18} />
                </IconButton>
              )}
            >
              <MenuItem onClick={() => setDialog('rename')}>{t('rename')}</MenuItem>
              <MenuItem danger disabled={area.id === root.id} onClick={() => setDialog('delete')}>
                {t('area_delete')}
              </MenuItem>
            </Menu>
            <Button variant="primary" onClick={() => setDialog('add')}>
              <Plus size={16} />
              {t('add_device')}
            </Button>
          </>
        )}
      </header>
      <div className="min-h-0 flex-1">
        {view === 'yerlesim' ? (
          <Layout key={area.id} area={area} areas={areas} />
        ) : (
          <Sections area={area} areas={areas} />
        )}
      </div>

      {dialog === 'add' && <DeviceForm areaId={area.id} onClose={() => setDialog(undefined)} />}
      {dialog === 'new-area' && (
        <AreaName
          title={t('add_area')}
          onClose={() => setDialog(undefined)}
          save={(name) => api<Area>('POST', '/areas', { parent_id: area.id, name })}
          done={(a) => show({ bolum: a.id })}
        />
      )}
      {dialog === 'rename' && (
        <AreaName
          title={t('rename')}
          name={area.name}
          onClose={() => setDialog(undefined)}
          save={(name) => api<Area>('PATCH', `/areas/${area.id}`, { name })}
        />
      )}
      {dialog === 'delete' && (
        <Confirm
          title={t('area_delete')}
          text={t('area_delete_q', { name: area.name })}
          action={t('delete')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => {
            remove.reset()
            setDialog(undefined)
          }}
          onConfirm={() =>
            remove.mutate(area, {
              onSuccess: () => {
                setDialog(undefined)
                show({ bolum: area.parent_id ?? root.id })
              },
            })
          }
        />
      )}
    </div>
  )
}

function AreaName({
  title,
  name: initial = '',
  save,
  done,
  onClose,
}: {
  title: string
  name?: string
  save: (name: string) => Promise<Area>
  done?: (a: Area) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const [name, setName] = useState(initial)
  const run = useChange(save, 'areas')
  const submit = (e: FormEvent) => {
    e.preventDefault()
    run.mutate(name, {
      onSuccess: (a) => {
        onClose()
        done?.(a)
      },
    })
  }
  return (
    <Modal
      title={title}
      onClose={onClose}
      footer={
        <Button type="submit" form="area-name" variant="primary" busy={run.isPending}>
          {t('save')}
        </Button>
      }
    >
      <form id="area-name" onSubmit={submit} className="flex flex-col gap-3">
        <Field label={t('area_name')}>
          <Input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder={t('area_example')}
            maxLength={120}
            required
            autoFocus
          />
        </Field>
        <ErrorNote error={run.error} />
      </form>
    </Modal>
  )
}
