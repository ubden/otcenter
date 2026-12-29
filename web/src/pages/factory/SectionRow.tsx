import { Ellipsis, Map as MapIcon, Plus, Trash2 } from 'lucide-react'
import { type FormEvent, memo, type RefObject, useEffect, useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { useChange, useLibrary, useStatuses } from '../../api/queries'
import type { Area, Device, DeviceStatus } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, cx, ErrorNote, IconButton } from '../../ui/base'
import { alarming, DeviceArt, Mark, type Shown, STATE_COLOR, shown } from '../../ui/device'
import type { MenuAt } from './DeviceMenu'
import { sizeOf } from './PlanNodes'
import type { useDragging } from './useDragging'

type Grip = ReturnType<typeof useDragging>['grip']

/** Pixels: room for the name of an area with its lines, so that all rails begin at the same edge. */
const NAME = 280
/** Pixels: least width of a place on a rail, what stands below it, and the step per level. */
const PLACE = 158
const CAPTION = 62
const STEP = 26

/** On a phone two devices stand side by side. */
const placeWidth = (art: number) => `max(min(${PLACE}px, 50%), ${art + 24}px)`

/** The button that opened a field in the page gets the focus back when the field has gone. */
function useWayBack(open: boolean) {
  const button = useRef<HTMLButtonElement>(null)
  const was = useRef(open)
  useEffect(() => {
    if (was.current && !open && document.activeElement === document.body) button.current?.focus()
    was.current = open
  }, [open])
  return button
}

interface Props {
  area: Area
  depth: number
  lines: boolean[]
  parts: number
  devices: Device[]
  /** With everything below it. */
  state: { n: number; c: Shown } | undefined
  /** Pixels per millimetre. */
  scale: number
  /** What is being dragged, and whether it is above this area. */
  dragged: Device | undefined
  over: boolean
  /** Makes a device draggable, when there is another area to go to and the user may move it. */
  grip: Grip | undefined
  onMenu: (at: MenuAt) => void
  /** Missing for people who may not change the plant. */
  onAddDevice?: () => void
}

/** One area: its name on the line that comes from the area above, and its devices on rails. */
export function SectionRow(p: Props) {
  const { area, depth, lines, devices, scale, dragged, over } = p
  const { t } = useI18n()
  const lib = useLibrary()
  const statuses = useStatuses()
  const [growing, setGrowing] = useState(false)
  const grow = useWayBack(growing)
  const create = useChange((name: string) => api<Area>('POST', '/areas', { parent_id: area.id, name }), 'areas')

  const size = (d: Device) => sizeOf(lib.byId.get(d.model_id)?.model)
  const list = over && dragged ? [...devices, dragged] : devices
  const art = Math.max(64, ...list.map((d) => size(d).h * scale)) + 20
  const row = art + CAPTION
  const bare = !devices.length && p.parts > 0
  return (
    <section
      data-area={area.id}
      data-over={over}
      aria-label={area.name}
      className="section-row relative grid md:grid-cols-[var(--name)_minmax(0,1fr)]"
      style={{ paddingLeft: depth * STEP, '--name': `${NAME - depth * STEP}px` } as React.CSSProperties}
    >
      <Branches depth={depth} lines={lines} down={p.parts > 0 || growing} />
      <div className="relative min-w-0 py-4 md:pr-6">
        <Head {...p} grow={grow} onGrow={() => setGrowing(true)} />
        {growing && (
          <div className="mt-3 ml-6.5">
            <Name
              value=""
              label={t('add_sub_area')}
              busy={create.isPending}
              className="font-medium"
              onSave={(name) => create.mutate(name, { onSuccess: () => setGrowing(false) })}
              onClose={() => {
                create.reset()
                setGrowing(false)
              }}
            />
            <ErrorNote error={create.error} />
          </div>
        )}
      </div>
      {bare && !dragged ? (
        <span aria-hidden="true" className="max-md:hidden" />
      ) : (
        <ul
          className="rails my-3 flex min-w-0 flex-wrap content-start max-md:mt-0 max-md:ml-6.5"
          style={{ '--art': `${art}px`, '--row': `${row}px`, minHeight: row } as React.CSSProperties}
        >
          {devices.map((d) => (
            <Place
              key={d.id}
              device={d}
              // Not looked up in the place itself, so that one new answer draws one place.
              status={statuses.get(d.id)}
              width={placeWidth(size(d).w * scale)}
              art={art}
              row={row}
              scale={scale}
              lifted={dragged?.id === d.id}
              grip={p.grip}
              onMenu={p.onMenu}
            />
          ))}
          {over && dragged ? (
            <li
              aria-hidden="true"
              className="grid place-items-center"
              style={{ width: placeWidth(size(dragged).w * scale), height: art }}
            >
              <span
                className="hatched rounded-md bg-panel"
                style={{ width: size(dragged).w * scale, height: size(dragged).h * scale }}
              />
            </li>
          ) : (
            !devices.length && !bare && <Vacant height={art} drop={!!p.grip} onAdd={p.onAddDevice} />
          )}
        </ul>
      )}
    </section>
  )
}

/** The lines that lead from an area to its parts, like the wiring of a cabinet. */
function Branches({ depth, lines, down }: { depth: number; lines: boolean[]; down: boolean }) {
  const x = (level: number) => level * STEP + 7
  return (
    <span aria-hidden="true" className="pointer-events-none absolute inset-y-0 left-0">
      {lines.map((goesOn, level) => {
        const own = level === depth - 1
        if (!goesOn && !own) return null
        return (
          <span
            // A level is its index
            key={level}
            className="absolute top-0 w-px bg-line-strong"
            style={{ left: x(level), height: goesOn ? '100%' : 29 }}
          />
        )
      })}
      {depth > 0 && (
        <span className="absolute top-7 h-px bg-line-strong" style={{ left: x(depth - 1), width: STEP - 9 }} />
      )}
      {down && <span className="absolute top-9.5 bottom-0 w-px bg-line-strong" style={{ left: x(depth) }} />}
    </span>
  )
}

function Head({
  area,
  depth,
  parts,
  devices,
  state,
  onAddDevice,
  grow,
  onGrow,
}: Props & { grow: RefObject<HTMLButtonElement | null>; onGrow: () => void }) {
  const { t, error } = useI18n()
  const statuses = useStatuses()
  const [renaming, setRenaming] = useState(false)
  const title = useWayBack(renaming)
  const [deleting, setDeleting] = useState(false)
  const rename = useChange((name: string) => api<Area>('PATCH', `/areas/${area.id}`, { name }), 'areas')
  const remove = useChange(() => api('DELETE', `/areas/${area.id}`), 'areas')
  const troubles = (['fault', 'offline', 'warning'] as const)
    .map((c) => ({ c, n: devices.filter((d) => shown(d, statuses.get(d.id)) === c).length }))
    .filter((x) => x.n > 0)
  const all = state?.n ?? 0
  const full = devices.length > 0 || parts > 0
  const type = depth ? 'text-[17px] font-semibold' : 'text-[22px] font-[620] tracking-[-0.02em]'
  const engineer = !!onAddDevice
  return (
    <div className="group/head flex gap-3">
      <span className={cx('relative shrink-0 self-start bg-sheet', depth ? 'mt-1.5' : 'mt-2.5')}>
        <Mark c={state?.c ?? 'none'} size={14} />
      </span>
      <div className="min-w-0 flex-1">
        {renaming ? (
          <Name
            value={area.name}
            label={t('rename')}
            busy={rename.isPending}
            className={type}
            onSave={(name) => rename.mutate(name, { onSuccess: () => setRenaming(false) })}
            onClose={() => {
              rename.reset()
              setRenaming(false)
            }}
          />
        ) : engineer ? (
          <h2 className="-ml-1.5 min-w-0">
            <button
              ref={title}
              type="button"
              title={t('rename')}
              onClick={() => setRenaming(true)}
              className={cx(type, 'block max-w-full truncate rounded-lg px-1.5 text-left hover:bg-ink/6')}
            >
              {area.name}
            </button>
          </h2>
        ) : (
          <h2 className={cx(type, 'truncate')}>{area.name}</h2>
        )}
        <p className="text-[13px] text-ink-2 tabular-nums">
          {t('overview_n_devices', { n: devices.length })}
          {all > devices.length && <span className="text-ink-3">, {t('section_with_parts', { n: all })}</span>}
        </p>
        {troubles.map(({ c, n }) => (
          <p key={c} className={cx('text-[13px] font-medium', STATE_COLOR[c])}>
            {t(n === 1 ? `hl_${c}_one` : `hl_${c}`, { n })}
          </p>
        ))}
        <div className="section-tools mt-1 -ml-2 flex items-center">
          <Link
            to={`/fabrika?bolum=${area.id}`}
            title={t('area_open_plan')}
            aria-label={t('area_open_plan')}
            className="grid size-8 place-items-center rounded-[9px] text-ink-2 transition-colors hover:bg-ink/6 hover:text-ink"
          >
            <MapIcon size={15} />
          </Link>
          {engineer && (
            <>
              <IconButton ref={grow} label={t('add_sub_area')} onClick={onGrow}>
                <Plus size={16} />
              </IconButton>
              {area.parent_id && (
                <IconButton
                  label={full ? t('err_area_not_empty') : t('area_delete')}
                  disabled={full}
                  onClick={() => setDeleting(true)}
                >
                  <Trash2 size={15} />
                </IconButton>
              )}
            </>
          )}
        </div>
        <ErrorNote error={rename.error} />
      </div>
      {deleting && (
        <Confirm
          title={t('area_delete')}
          text={t('area_delete_q', { name: area.name })}
          action={t('delete')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => setDeleting(false)}
          onConfirm={() => remove.mutate()}
        />
      )}
    </div>
  )
}

/** A name that is typed in its place: Enter or leaving it saves, Escape does not. */
function Name({
  value: initial,
  label,
  busy,
  className,
  onSave,
  onClose,
}: {
  value: string
  label: string
  busy: boolean
  className: string
  onSave: (name: string) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const [value, setValue] = useState(initial)
  const save = (e?: FormEvent) => {
    e?.preventDefault()
    const name = value.trim()
    if (busy) return
    if (!name || name === initial) onClose()
    else onSave(name)
  }
  return (
    <form onSubmit={save}>
      <input
        aria-label={label}
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onBlur={() => save()}
        onKeyDown={(e) => e.key === 'Escape' && onClose()}
        placeholder={t('area_example')}
        maxLength={120}
        // biome-ignore lint/a11y/noAutofocus: the user has just asked to type here
        autoFocus
        className={cx(
          className,
          '-ml-1.5 w-full rounded-lg bg-panel px-1.5 outline-2 outline-accent placeholder:font-normal placeholder:text-ink-3',
        )}
      />
    </form>
  )
}

const Place = memo(
  ({
    device,
    status,
    width,
    art,
    row,
    scale,
    lifted,
    grip,
    onMenu,
  }: {
    device: Device
    status: DeviceStatus | undefined
    width: string
    art: number
    row: number
    scale: number
    lifted: boolean
    grip: Grip | undefined
    onMenu: (at: MenuAt) => void
  }) => {
    const { t } = useI18n()
    const lib = useLibrary()
    const c = shown(device, status)
    return (
      <li data-device={device.id} className="section-place group/place relative" style={{ width, height: row }}>
        <Link
          to={`/cihaz/${device.id}`}
          viewTransition
          draggable={false}
          {...grip?.(device)}
          className={cx('block size-full', grip && 'cursor-grab select-none')}
        >
          <span className={cx('grid place-items-center', lifted && 'opacity-25')} style={{ height: art }}>
            <DeviceArt model={lib.byId.get(device.model_id)?.model} status={status ?? null} scale={scale} />
          </span>
          <span className="flex items-center justify-center gap-1.5 px-2">
            <Mark c={c} size={12} />
            <span title={device.name} className="truncate font-medium group-hover/place:underline">
              {device.name}
            </span>
          </span>
          <span
            className={cx('block truncate px-2 text-center text-[13px]', alarming(c) ? STATE_COLOR[c] : 'text-ink-3')}
          >
            {alarming(c) ? t(`c_${c}`) : [device.asset_tag, device.host].filter(Boolean).join(' · ')}
          </span>
        </Link>
        <IconButton
          label={t('actions_of', { name: device.name })}
          aria-haspopup="menu"
          className="section-more absolute top-1 right-1 bg-panel shadow-panel"
          onClick={(e) => onMenu({ device, box: e.currentTarget.getBoundingClientRect() })}
        >
          <Ellipsis size={16} />
        </IconButton>
      </li>
    )
  },
)

/** An area without devices shows the rail that waits for them. */
function Vacant({ height, drop, onAdd }: { height: number; drop: boolean; onAdd?: () => void }) {
  const { t } = useI18n()
  return (
    <li className="min-w-0 px-3">
      <span className="flex items-center" style={{ height }}>
        {onAdd ? (
          <Button onClick={onAdd}>
            <Plus size={15} />
            {t('add_device')}
          </Button>
        ) : (
          <span aria-hidden="true" className="hatched h-14 w-24 rounded-lg bg-panel" />
        )}
      </span>
      {/* A finger scrolls the page and cannot drag, see useDragging. */}
      <span className={cx('text-[13px] text-ink-3', drop && 'pointer-coarse:hidden')}>
        {t(drop ? 'section_drop' : 'section_empty')}
      </span>
    </li>
  )
}
