import { memo } from 'react'
import { useI18n } from '../../../i18n'
import { type Places, shortName, type Touched } from './life'
import { groups } from './parts'

export const MAP_WIDTH = 232
const HEIGHT = 20
const THIN = 3

/** Where a place of the program stands in every map; several share a column when there are many. */
export function columnOf(places: Places) {
  const pitch = Math.min(24, Math.max(THIN, Math.floor(MAP_WIDTH / Math.max(1, places.keys.length))))
  const columns = Math.min(places.keys.length, Math.floor(MAP_WIDTH / pitch))
  const share = columns / Math.max(1, places.keys.length)
  return { pitch, columns, of: (key: string) => Math.floor((places.index.get(key) ?? 0) * share) }
}

/**
 * The program as a row of places. The same place has the same column in every version, so
 * that one sees at once which part of the program is changed again and again.
 */
export const PartMap = memo(function PartMap({ places, touched }: { places: Places; touched: Touched[] }) {
  const { t } = useI18n()
  const { pitch, columns, of } = columnOf(places)
  const hit = groups(
    touched.filter((x) => places.index.has(x.key)),
    (x) => of(x.key),
  )
  const w = pitch - (pitch > 4 ? 2 : 1)
  return (
    <svg
      width={columns * pitch}
      height={HEIGHT}
      role="img"
      aria-label={t('map_label', { n: touched.length, all: places.keys.length })}
      className="block max-w-full"
    >
      <path
        d={Array.from({ length: columns }, (_, i) => (hit.has(i) ? '' : `M${i * pitch} ${HEIGHT / 2}h${w}`)).join('')}
        stroke="var(--line-strong)"
        strokeWidth="2"
      />
      {[...hit].map(([i, list]) => {
        const known = list.some((c) => c.logic !== false)
        const only = (kind: Touched['kind']) => list.every((c) => c.kind === kind)
        const [y, h] = only('added') ? [0, 11] : only('removed') ? [9, 11] : [1, 18]
        return (
          <rect
            key={i}
            data-places={list.map((c) => shortName(c.key)).join(', ')}
            data-column={i}
            x={i * pitch + 0.5}
            y={y + 0.5}
            width={w - 1}
            height={h - 1}
            rx="1"
            fill={known && !only('removed') ? 'var(--ink)' : 'var(--sheet)'}
            stroke="var(--ink)"
          />
        )
      })}
    </svg>
  )
})
