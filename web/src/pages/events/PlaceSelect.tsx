import { ChevronDown } from 'lucide-react'
import { useCallback } from 'react'
import { useAreas, useDevices } from '../../api/queries'
import type { Area, Device } from '../../api/types'
import { useI18n } from '../../i18n'
import { CONTROL, cx, Select } from '../../ui/base'
import { Choice } from '../../ui/Choice'
import { MANY, type Option } from '../../ui/sought'
import { areaOptions } from '../factory/areas'

const NO_AREAS: Area[] = []
const NO_DEVICES: Device[] = []

/** The plant, one of its areas or one device. */
export function PlaceSelect({
  area,
  device,
  onChange,
}: {
  area: string
  device: string
  onChange: (place: { bolum?: string; cihaz?: string }) => void
}) {
  const { t } = useI18n()
  const areas = useAreas().data ?? NO_AREAS
  const devices = useDevices().data ?? NO_DEVICES
  const options = useCallback(() => {
    const inside = new Map<string, Device[]>()
    for (const d of devices) inside.set(d.area_id, [...(inside.get(d.area_id) ?? []), d])
    const devicesOf = (a: Area, depth: number) =>
      (inside.get(a.id) ?? []).map(
        (d): Option => ({
          value: `cihaz ${d.id}`,
          label: d.name,
          names: [d.name],
          sub: d.asset_tag,
          inside: a.name,
          also: d.host,
          depth,
        }),
      )
    const tree = areaOptions(areas).filter((x) => x.area.parent_id)
    return [
      { value: '', label: t('whole_plant') },
      ...tree.flatMap(({ area: a, depth }): Option[] => [
        { value: `bolum ${a.id}`, label: a.name, names: [a.name], depth: depth - 1, strong: true },
        ...devicesOf(a, depth),
      ]),
      ...areas.filter((a) => !a.parent_id).flatMap((a) => devicesOf(a, 0)),
    ]
  }, [areas, devices, t])

  const value = device ? `cihaz ${device}` : area ? `bolum ${area}` : ''
  const pick = (next: string) => {
    const [kind, id] = next.split(' ')
    onChange(kind ? { [kind]: id } : {})
  }
  if (areas.length + devices.length > MANY) {
    const chosen = device ? devices.find((d) => d.id === device) : areas.find((a) => a.id === area)
    const name = value ? (chosen?.name ?? '') : t('whole_plant')
    return (
      <Choice
        label={t('events_place')}
        current={name}
        value={value}
        options={options}
        hint={t('choice_place')}
        onPick={pick}
        className={cx(CONTROL, 'inline-flex w-64 items-center gap-2 text-left max-sm:w-full')}
      >
        <span className="min-w-0 flex-1 truncate">{name}</span>
        <ChevronDown size={14} className="shrink-0 text-ink-3" aria-hidden="true" />
      </Choice>
    )
  }
  return (
    <Select
      aria-label={t('events_place')}
      className="w-64 max-sm:w-full"
      value={value}
      onChange={(e) => pick(e.target.value)}
    >
      {options().map((o) => (
        <option key={o.value} value={o.value} className={cx(o.strong && 'font-semibold')}>
          {'\u2003'.repeat(o.depth ?? 0) + o.label}
        </option>
      ))}
    </Select>
  )
}
