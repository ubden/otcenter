import { Ellipsis, LayoutGrid, Map as MapIcon, Plus, X } from 'lucide-react'
import { type FormEvent, useState } from 'react'
import { useSearchParams } from 'react-router'
import { api } from '../../api/client'
import { useAreas, useCan, useChange, useDevices, usePlacements } from '../../api/queries'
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
import { DeviceForm } from '../device/DeviceForm'
import { AreaNav } from './AreaNav'
import { ISLAND } from './island'
import { Layout } from './Layout'
import { PlanTool, usePlanImage } from './PlanTool'
import { Sections } from './Sections'
import { Unready } from './Unready'

type View = 'yerlesim' | 'bolumler'

/** The plant on its plan, or area by area. All controls float above it. */
export function FactoryPage() {
  const { t, error } = useI18n()
  const [params, setParams] = useSearchParams()
  const loaded = [useAreas(), useDevices(), usePlacements()] as const
  const areas = loaded[0].data ?? []
  const engineer = useCan('engineer')
  const root = areas.find((a) => !a.parent_id)
  const area = areas.find((a) => a.id === params.get('bolum')) ?? root
  const view: View = params.get('gorunum') === 'bolumler' ? 'bolumler' : 'yerlesim'
  const [dialog, setDialog] = useState<'add' | 'new-area' | 'rename' | 'delete'>()
  const image = usePlanImage(area)
  const show = (change: Record<string, string>) => {
    const { cihaz: _, ...others } = Object.fromEntries(params)
    setParams({ ...others, ...change }, { replace: true, viewTransition: true })
  }
  const remove = useChange(async (a: Area) => {
    await api('DELETE', `/areas/${a.id}`)
    // Before the areas are read again; otherwise the whole plant shows for a moment.
    setDialog(undefined)
    show({ bolum: a.parent_id ?? '' })
  }, 'areas')

  // What is already known stays on the screen when a later request fails.
  if (!area || !root || loaded.some((q) => !q.data)) {
    const failed = loaded.filter((q) => q.error)
    return <Unready error={failed[0]?.error} onRetry={() => Promise.all(failed.map((q) => q.refetch()))} />
  }

  return (
    <div className="relative h-full overflow-hidden">
      <h1 className="sr-only">{t('nav_factory')}</h1>
      {view === 'yerlesim' ? (
        <Layout
          key={area.id}
          area={area}
          areas={areas}
          planWidth={image.width}
          onPlanFile={(f) => image.upload.mutate(f)}
        />
      ) : (
        <Sections area={area} areas={areas} />
      )}

      <div className="pointer-events-none absolute inset-x-4 top-4 z-30 flex items-start gap-2 max-md:flex-wrap">
        <div data-island className={cx(ISLAND, 'shrink-0 p-1')}>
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
        </div>
        <div data-island className={cx(ISLAND, 'min-w-0 p-1.5 max-md:order-last max-md:w-full')}>
          <AreaNav area={area} areas={areas} onArea={(id) => show({ bolum: id })} onAdd={() => setDialog('new-area')} />
        </div>
        {engineer && (
          <div data-island className={cx(ISLAND, 'ml-auto flex shrink-0 items-center gap-1 p-1')}>
            {view === 'yerlesim' && <PlanTool area={area} image={image} />}
            <Menu
              trigger={(open, toggle) => (
                <IconButton
                  label={t('actions_of', { name: area.name })}
                  aria-haspopup="true"
                  aria-expanded={open}
                  className="size-9"
                  onClick={toggle}
                >
                  <Ellipsis size={18} />
                </IconButton>
              )}
            >
              <MenuItem onClick={() => setDialog('rename')}>{t('rename')}</MenuItem>
              <MenuItem danger disabled={area.id === root.id} onClick={() => setDialog('delete')}>
                {t('area_delete')}
              </MenuItem>
            </Menu>
            <Button
              variant="primary"
              aria-label={t('add_device')}
              className="max-lg:w-9 max-lg:px-0"
              onClick={() => setDialog('add')}
            >
              <Plus size={16} />
              <span className="max-lg:hidden">{t('add_device')}</span>
            </Button>
          </div>
        )}
      </div>
      {image.error && (
        <div className="absolute inset-x-0 top-20 z-20 mx-auto flex w-fit max-w-[90%] items-center gap-1 max-md:top-32">
          <ErrorNote error={image.error} />
          <IconButton label={t('close')} onClick={image.forget}>
            <X size={15} />
          </IconButton>
        </div>
      )}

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
          onConfirm={() => remove.mutate(area)}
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
