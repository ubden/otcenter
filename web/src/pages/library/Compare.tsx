import { X } from 'lucide-react'
import { useRef } from 'react'
import type { Entry } from '../../api/queries'
import { MARGIN } from '../../drawings'
import { type Key, useI18n } from '../../i18n'
import { Button, cx, Facts, Heading, IconButton } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { useWidth } from '../../ui/scroll'
import { DISPLAY } from '../../ui/stage'
import { AbilityMark } from './AbilityMark'
import { FACTS, isFailsafe, portsOf, useAbilities, useFacts, usePortName } from './facts'

export const MOST = 4
const HEIGHT = 300

/** The columns of the stage and of the facts below it are the same, so that both line up. */
const columns = (n: number) =>
  ({ '--cols': `minmax(120px, 0.55fr) repeat(${n}, minmax(0, 1fr))` }) as React.CSSProperties
const GRID = 'grid gap-x-3 sm:gap-x-6 md:[grid-template-columns:var(--cols)]'

/** Up to four models side by side in true proportion. The outline of the first stands behind the others. */
export function Lineup({
  list,
  full,
  moving,
  onRemove,
  onOpen,
  onClose,
}: {
  list: Entry[]
  /** Somebody chose one more than fit. */
  full: boolean
  moving?: string
  onRemove: (e: Entry) => void
  onOpen: (e: Entry) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const width = useWidth(box)
  const wide = width >= 768
  // A phone has no room for the empty place.
  const open = wide && list.length < MOST
  const slots = open ? list.length + 1 : Math.max(2, list.length)
  // The gaps and the column of names are not there for drawings.
  const room = (wide ? (width - Math.max(120, width * 0.12) - 24 * slots) / slots : (width - 12 * slots) / slots) - 8
  const size = (e: Entry) => ({ w: e.model.size.width, h: e.model.size.height })
  const scale = Math.min(
    1.6,
    HEIGHT / Math.max(1, ...list.map((e) => size(e).h + 2 * MARGIN)),
    Math.max(room, 40) / Math.max(1, ...list.map((e) => size(e).w + 2 * MARGIN)),
  )
  const height = wide ? HEIGHT : Math.max(0, ...list.map((e) => size(e).h * scale)) + 12
  const first = list[0]
  return (
    <div className="flex flex-1 flex-col">
      <div className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3">
        <div>
          <h1 className={DISPLAY}>{t('compare_h')}</h1>
          <p className="mt-2 text-ink-2">
            {full
              ? t('compare_full')
              : t(list.length > 1 ? 'compare_p' : 'compare_p_one', { name: first?.model.name ?? '' })}
          </p>
        </div>
        <Button variant="quiet" className="max-sm:-ml-3" onClick={onClose}>
          <X size={16} />
          {t('compare_end')}
        </Button>
      </div>
      <div ref={box} className="mt-auto pt-10">
        <ul
          className={cx(GRID, 'max-md:[grid-template-columns:repeat(var(--n),minmax(0,1fr))]')}
          style={{ ...columns(slots), '--n': slots } as React.CSSProperties}
        >
          <li aria-hidden="true" className="max-md:hidden" />
          {width > 0 &&
            list.map((e, i) => (
              <li key={e.model.id} className="flex min-w-0 flex-col items-center">
                <span className="relative flex items-end justify-center" style={{ height }}>
                  {first && i > 0 && (
                    <span
                      aria-hidden="true"
                      className="absolute bottom-0 left-1/2 -translate-x-1/2 rounded-[3px] border border-dashed border-ink/45"
                      style={{ width: size(first).w * scale, height: size(first).h * scale }}
                    />
                  )}
                  <span
                    className="look-device relative"
                    style={{
                      marginBottom: -MARGIN * scale,
                      ...(moving === e.model.id ? { viewTransitionName: 'library-model' } : {}),
                    }}
                  >
                    <DeviceArt model={e.model} scale={scale} />
                  </span>
                </span>
                <span className="mt-4 flex max-w-full items-start gap-1 max-md:flex-col max-md:items-center">
                  <button
                    type="button"
                    onClick={() => onOpen(e)}
                    className="min-w-0 rounded text-center hover:underline"
                  >
                    <span className="line-clamp-2 font-semibold break-words max-md:text-[13px]">{e.model.name}</span>
                    <span className="block truncate text-[13px] text-ink-3 max-md:hidden">{e.vendor.name}</span>
                  </button>
                  <IconButton
                    label={t('compare_remove', { name: e.model.name })}
                    className="md:-mt-1.5"
                    onClick={() => onRemove(e)}
                  >
                    <X size={15} />
                  </IconButton>
                </span>
              </li>
            ))}
          {open && (
            <li className="flex flex-col items-center">
              <span
                className="grid w-full max-w-44 flex-1 place-items-center rounded-xl border border-dashed border-ink/25 px-3 text-center text-[13px] text-ink-3"
                style={{ maxHeight: HEIGHT }}
              >
                {t('compare_pick')}
              </span>
            </li>
          )}
        </ul>
      </div>
    </div>
  )
}

interface Line {
  key: string
  label: string
  /** One per model. */
  values: string[]
  cells: React.ReactNode[]
}

/** What differs, lined up below the drawings; what is the same is said once. */
export function Differences({ list }: { list: Entry[] }) {
  const { t } = useI18n()
  const facts = useFacts()
  const abilities = useAbilities()
  const versus = useVersus()
  const first = list[0]!

  const lines: Line[] = [
    ['kind', 'kind_of_device', (e: Entry) => t(isFailsafe(e) ? 'k_safety_plc' : `k_${e.family.class}`)] as const,
    ['life', 'lifecycle', (e: Entry) => t(`l_${e.family.lifecycle}`)] as const,
  ].map(([key, label, value]) => {
    const values = list.map(value)
    return { key, label: t(label as Key), values, cells: values }
  })
  const all = list.map(facts)
  for (const k of FACTS) {
    const values = all.map((f) => f[k])
    if (!values.some(Boolean)) continue
    lines.push({
      key: k,
      label: t(k),
      values,
      cells: list.map((e, i) => (
        <>
          <span className={cx('break-words', k === 'id_order_code' && values[i] && 'font-mono text-[13px]')}>
            {values[i] || <span className="text-ink-3">{t('not_known')}</span>}
          </span>
          {i > 0 && versus(k, first, e) && <span className="block text-[13px] text-ink-3">{versus(k, first, e)}</span>}
        </>
      )),
    })
  }
  const can = list.map(abilities)
  for (const name of new Set(can.flat().map((a) => a.function))) {
    const row = can.map((c) => c.find((a) => a.function === name))
    const values = row.map((a) => (a ? [t(`ab_${a.state}`), a.proof].filter(Boolean).join(' · ') : t('not_known')))
    lines.push({
      key: `can_${name}`,
      label: t(`f_${name}`),
      values,
      cells: row.map((a, i) => (
        <span className="flex gap-2">
          {a && <AbilityMark state={a.state} className="mt-[3px]" />}
          {values[i]}
        </span>
      )),
    })
  }
  const same = lines.filter((l) => l.values.every((v) => v === l.values[0]))
  const other = lines.filter((l) => !same.includes(l))
  const slots = list.length < MOST ? list.length + 1 : MOST

  return (
    <div className="flex flex-col gap-10">
      <section>
        <h2 className="sr-only">{t('compare_differs')}</h2>
        <dl className="divide-y divide-line border-b border-line">
          {other.map((l) => (
            <div key={l.key} className={cx(GRID, 'gap-y-1.5 py-3')} style={columns(slots)}>
              <dt className="text-ink-3">{l.label}</dt>
              {l.cells.map((cell, i) => (
                <dd key={list[i]!.model.id} className="min-w-0 max-md:grid max-md:grid-cols-[2fr_3fr] max-md:gap-3">
                  <span className="truncate text-[13px] text-ink-3 md:hidden">{list[i]!.model.name}</span>
                  <span className="min-w-0">{cell}</span>
                </dd>
              ))}
            </div>
          ))}
        </dl>
      </section>
      {same.length > 0 && (
        <section className="max-w-3xl">
          <Heading>{t('compare_same')}</Heading>
          <Facts rows={same.map((l) => [l.label, l.cells[0]])} />
        </section>
      )}
    </div>
  )
}

/** How a model differs from the first one where it matters for a replacement. */
function useVersus() {
  const { t, locale } = useI18n()
  const portName = usePortName()
  return (k: (typeof FACTS)[number], a: Entry, b: Entry): string => {
    if (k === 'dims') {
      const by = (d: number, more: Key, less: Key) =>
        d ? t(d > 0 ? more : less, { n: (Math.round(Math.abs(d) * 10) / 10).toLocaleString(locale) }) : ''
      const [x, y] = [a.model.size, b.model.size]
      const words = [
        by(y.width - x.width, 'cmp_wider', 'cmp_narrower'),
        by(y.height - x.height, 'cmp_taller', 'cmp_lower'),
      ].filter(Boolean)
      return words.join(', ') || t('cmp_same_front')
    }
    if (k === 'ports') {
      const has = portsOf(b.model.ports)
      const gone = [...portsOf(a.model.ports).keys()].filter((kind) => !has.has(kind))
      return gone.length ? t('cmp_missing', { list: gone.map(portName).join(', ') }) : ''
    }
    return ''
  }
}
