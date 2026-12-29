import { useAreas, useDevices } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Select } from '../../ui/base'
import { areaOptions } from '../factory/areas'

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
  const areas = useAreas().data ?? []
  const devices = useDevices().data ?? []
  return (
    <Select
      aria-label={t('events_place')}
      className="w-64 max-sm:w-full"
      value={device ? `cihaz ${device}` : area ? `bolum ${area}` : ''}
      onChange={(e) => {
        const [kind, id] = e.target.value.split(' ')
        onChange(kind ? { [kind]: id } : {})
      }}
    >
      <option value="">{t('whole_plant')}</option>
      {areaOptions(areas)
        .filter(({ area: a }) => a.parent_id)
        .flatMap(({ area: a, depth }) => [
          <option key={a.id} value={`bolum ${a.id}`} className="font-semibold">
            {'\u2003'.repeat(depth - 1) + a.name}
          </option>,
          ...devicesOf(a.id, depth),
        ])}
      {areas.filter((a) => !a.parent_id).flatMap((a) => devicesOf(a.id, 0))}
    </Select>
  )

  function devicesOf(id: string, depth: number) {
    return devices
      .filter((d) => d.area_id === id)
      .map((d) => (
        <option key={d.id} value={`cihaz ${d.id}`}>
          {'\u2003'.repeat(depth) + d.name}
        </option>
      ))
  }
}
