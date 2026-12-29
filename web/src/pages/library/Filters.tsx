import { X } from 'lucide-react'
import type { ReactNode } from 'react'
import { useLibrary } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, Chip, SearchInput, Select } from '../../ui/base'
import { type Filter, NO_FILTER, SIZES, type SizeId, type sift } from './search'

interface Props {
  filter: Filter
  onChange: (change: Partial<Filter>) => void
  found: ReturnType<typeof sift>
}

/** Chips on one line that scrolls on a phone and wraps where there is room. */
const CHIPS = 'flex gap-1.5 max-sm:-mx-5 max-sm:overflow-x-auto max-sm:px-5 max-sm:[scrollbar-width:none] sm:flex-wrap'

function useSizeName() {
  const { t } = useI18n()
  return (id: SizeId) => {
    const i = SIZES.findIndex((s) => s.id === id)
    const { from, to } = SIZES[i]!
    if (!i) return t('lib_size_under', { n: to })
    return i === SIZES.length - 1 ? t('lib_size_over', { n: from }) : `${from}–${to - 1}″`
  }
}

/** The outline of a screen, larger with every step. */
function ScreenIcon({ step }: { step: number }) {
  const w = 9 + step * 2.6
  return (
    <span
      aria-hidden="true"
      className="rounded-[2px] border-[1.5px] border-current"
      style={{ width: w, height: w * 0.66 }}
    />
  )
}

export function VendorChips({ filter, onChange, found }: Props) {
  const { t } = useI18n()
  const { vendors } = useLibrary()
  const all = [...found.vendors.values()].reduce((a, b) => a + b, 0)
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset cannot scroll its content
    <div role="group" aria-label={t('brand')} className={CHIPS}>
      <Chip on={!filter.vendor} count={all} onClick={() => onChange({ vendor: '' })}>
        {t('all')}
      </Chip>
      {vendors.map(({ vendor: v }) => {
        const on = filter.vendor === v.id
        const count = found.vendors.get(v.id) ?? 0
        return (
          (on || count > 0) && (
            <Chip key={v.id} on={on} count={count} onClick={() => onChange({ vendor: on ? '' : v.id })}>
              {v.name}
            </Chip>
          )
        )
      })}
    </div>
  )
}

export function KindChips({ filter, onChange, found }: Props) {
  const { t } = useI18n()
  const sizeName = useSizeName()
  const kinds = [...found.kinds].sort((a, b) => b[1] - a[1])
  const panels = filter.size || filter.kind === 'hmi' || filter.kind === 'ipc'
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset cannot scroll its content
    <div role="group" aria-label={t('kind_of_device')} className={CHIPS}>
      {kinds.map(([kind, count]) => {
        const on = filter.kind === kind
        return (
          <Chip key={kind} on={on} count={count} onClick={() => onChange({ kind: on ? '' : kind, size: '' })}>
            {t(`k_${kind}`)}
          </Chip>
        )
      })}
      {panels && (
        <>
          <span aria-hidden="true" className="mx-1.5 h-8 w-px shrink-0 bg-line-strong" />
          {SIZES.map(({ id }, i) => {
            const on = filter.size === id
            const count = found.sizes.get(id) ?? 0
            return (
              (on || count > 0) && (
                <Chip key={id} on={on} count={count} onClick={() => onChange({ size: on ? '' : id })}>
                  <ScreenIcon step={i} />
                  {sizeName(id)}
                </Chip>
              )
            )
          })}
        </>
      )}
    </div>
  )
}

export function VendorSelect({ filter, onChange, found }: Props) {
  const { t } = useI18n()
  const { vendors } = useLibrary()
  return (
    <Select
      value={filter.vendor}
      onChange={(e) => onChange({ vendor: e.target.value })}
      aria-label={t('brand')}
      className="max-w-60"
    >
      <option value="">
        {t('brand')}: {t('all')}
      </option>
      {vendors.map(({ vendor: v }) => (
        <option key={v.id} value={v.id}>
          {v.name} ({found.vendors.get(v.id) ?? 0})
        </option>
      ))}
    </Select>
  )
}

/** Search, how much is on the shelves, and the filters that are on: each goes away with one click. */
export function SearchRow({ filter, onChange, found }: Props) {
  const { t } = useI18n()
  const { vendors } = useLibrary()
  const sizeName = useSizeName()
  const active: [keyof Filter, string][] = []
  if (filter.vendor)
    active.push(['vendor', vendors.find((v) => v.vendor.id === filter.vendor)?.vendor.name ?? filter.vendor])
  if (filter.kind) active.push(['kind', t(`k_${filter.kind}`)])
  if (filter.size) active.push(['size', sizeName(filter.size)])
  return (
    <div className="flex items-center gap-x-4 gap-y-2">
      <SearchInput
        value={filter.q}
        onChange={(q) => onChange({ q })}
        placeholder={t('lib_search')}
        className="w-full sm:w-80"
      />
      <span className="flex min-w-0 items-center gap-1.5 max-sm:hidden">
        {active.map(([key, name]) => (
          <button
            key={key}
            type="button"
            aria-label={t('filter_drop', { name })}
            onClick={() => onChange({ [key]: '' })}
            className="inline-flex h-7 min-w-0 items-center gap-1 rounded-full bg-ink/8 pr-1.5 pl-2.5 text-[13px] font-medium hover:bg-ink/14"
          >
            <span className="truncate">{name}</span>
            <X size={13} className="shrink-0" />
          </button>
        ))}
      </span>
      <span role="status" className="ml-auto text-[13px] whitespace-nowrap text-ink-3 tabular-nums">
        {t('lib_count', { n: found.total })}
      </span>
    </div>
  )
}

/** Nothing on the shelves; for an order code the nearest relatives are offered. */
export function NothingFound({ onChange, children }: { onChange: Props['onChange']; children?: ReactNode }) {
  const { t } = useI18n()
  return (
    <div className="mx-auto flex max-w-xl flex-col items-center gap-4 px-6 py-16 text-center">
      <p className="text-lg font-semibold">{t('lib_empty')}</p>
      {children}
      <Button onClick={() => onChange(NO_FILTER)}>{t('filters_clear')}</Button>
    </div>
  )
}
