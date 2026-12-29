import { ChevronLeft, ChevronRight, Columns2, Copy, Info, Plus, X } from 'lucide-react'
import { type MouseEvent, type ReactNode, useState } from 'react'
import { Link } from 'react-router'
import { type Entry, useDevices } from '../../api/queries'
import { useI18n } from '../../i18n'
import { copyText, cx, IconButton } from '../../ui/base'
import { DISPLAY, STAGE_ACTION, STAGE_PRIMARY } from '../../ui/stage'
import { AbilityMark } from './AbilityMark'
import { type Fact, useAbilities, useFacts } from './facts'
import { MeasuredDrawing } from './MeasuredDrawing'

const SHOWN: Fact[] = ['dims', 'screen', 'io', 'ports', 'supply', 'software']

/** One model in the light: its drawing at a readable size, its facts and what OTCenter can do with it. */
export function Showcase({
  entry,
  place,
  moving,
  details,
  onAdd,
  onCompare,
  onDetails,
  onStep,
  onVendor,
  onFamily,
  onClose,
}: {
  entry: Entry
  /** Its place within the family, such as "3 / 8". */
  place: string
  moving: boolean
  details: boolean
  onAdd?: () => void
  onCompare: () => void
  onDetails: () => void
  onStep: (by: number) => void
  onVendor: () => void
  onFamily: () => void
  onClose: () => void
}) {
  const { t, text } = useI18n()
  const { vendor, family, model } = entry
  const facts = useFacts()(entry)
  const crumb = 'rounded text-left hover:text-ink hover:underline'
  return (
    <div className="grid flex-1 grid-cols-1 items-center gap-x-12 gap-y-8 lg:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]">
      <div className="min-w-0">
        <MeasuredDrawing key={model.id} model={model} fit={{ w: 460, h: 330, max: 3 }} moving={moving} />
      </div>
      <div className="min-w-0">
        <div className="flex items-start justify-between gap-x-4 max-sm:flex-col-reverse">
          <p className="pt-1 text-ink-2">
            <button type="button" className={crumb} onClick={onVendor}>
              {vendor.name}
            </button>
            {' · '}
            <button type="button" className={crumb} onClick={onFamily}>
              {family.name}
            </button>
            {family.lifecycle !== 'active' && ` · ${t(`l_${family.lifecycle}`)}`}
          </p>
          <span className="flex shrink-0 items-center max-sm:-mr-2 max-sm:self-end">
            <IconButton label={t('lib_previous')} onClick={() => onStep(-1)}>
              <ChevronLeft size={18} />
            </IconButton>
            <span className="min-w-12 text-center text-[13px] text-ink-3 tabular-nums">{place}</span>
            <IconButton label={t('lib_next')} onClick={() => onStep(1)}>
              <ChevronRight size={18} />
            </IconButton>
            <IconButton label={t('close')} className="ml-1" onClick={onClose}>
              <X size={18} />
            </IconButton>
          </span>
        </div>
        <h1 className={cx('mt-1 break-words', DISPLAY)}>{model.name}</h1>
        <OrderCode code={model.order_code} />
        <dl className="mt-6 grid grid-cols-2 gap-x-8 gap-y-4 border-t border-ink/12 pt-5 sm:grid-cols-3">
          {SHOWN.map(
            (k) =>
              facts[k] && (
                <div key={k} className="min-w-0">
                  <dt className="text-[13px] text-ink-3">{t(k)}</dt>
                  <dd className="mt-0.5 leading-snug font-medium break-words">{facts[k]}</dd>
                </div>
              ),
          )}
        </dl>
        <Abilities entry={entry} />
        <div className="mt-7 flex flex-wrap gap-2">
          {onAdd && (
            <button type="button" className={STAGE_PRIMARY} onClick={onAdd}>
              <Plus size={16} />
              {t('lib_add')}
            </button>
          )}
          <button type="button" className={STAGE_ACTION} onClick={onCompare}>
            <Columns2 size={16} />
            {t('compare')}
          </button>
          <button type="button" className={STAGE_ACTION} aria-expanded={details} onClick={onDetails}>
            <Info size={16} />
            {t(details ? 'lib_details_hide' : 'lib_details')}
          </button>
        </div>
        <InPlant model={model.id} />
        <p className="sr-only">{text(family.summary)}</p>
      </div>
    </div>
  )
}

function OrderCode({ code }: { code: string | null }) {
  const { t } = useI18n()
  const [done, setDone] = useState(false)
  if (!code) return <p className="mt-1.5 text-ink-3">{t('lib_no_code')}</p>
  const copy = async (e: MouseEvent<HTMLElement>) => {
    await copyText(code, e.currentTarget)
    setDone(true)
    setTimeout(() => setDone(false), 1600)
  }
  return (
    <button
      type="button"
      onClick={copy}
      title={t('copy')}
      aria-label={`${t('copy')}: ${code}`}
      className="group mt-1.5 -ml-2 inline-flex min-h-8 items-center gap-2 rounded-lg px-2 text-ink-2 transition-colors hover:bg-ink/10 hover:text-ink"
    >
      <span className="font-mono">{code}</span>
      <Copy size={14} className="text-ink-3" />
      <span role="status" className="text-[13px]">
        {done && t('copied')}
      </span>
    </button>
  )
}

function Abilities({ entry }: { entry: Entry }) {
  const { t } = useI18n()
  const list = useAbilities()(entry)
  if (!list.length) return null
  return (
    <section className="mt-6 border-t border-ink/12 pt-5">
      <h2 className="font-semibold">{t('capabilities')}</h2>
      <ul className="mt-3 grid gap-x-8 gap-y-2.5 sm:grid-cols-2">
        {list.map((a) => (
          <li key={a.function} className="flex min-w-0 gap-2.5 leading-snug" title={a.notes.join('\n') || undefined}>
            <AbilityMark state={a.state} className="mt-0.5" />
            <span className="min-w-0">
              <span className={cx('block', a.state === 'ready' ? 'font-medium' : 'text-ink-2')}>
                {t(`f_${a.function}`)}
              </span>
              <span className="block text-[13px] text-ink-3">
                {[a.limit || t(`ab_${a.state}`), a.proof].filter(Boolean).join(' · ')}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </section>
  )
}

/** The devices of this model that stand in the plant already. */
function InPlant({ model }: { model: string }) {
  const { t } = useI18n()
  const list = (useDevices().data ?? []).filter((d) => d.model_id === model)
  if (!list.length) return null
  const links = list.slice(0, 3).map<ReactNode>((d, i) => (
    <span key={d.id}>
      {i > 0 && ', '}
      <Link to={`/cihaz/${d.id}`} viewTransition className="font-medium text-ink underline-offset-2 hover:underline">
        {d.name}
      </Link>
    </span>
  ))
  return (
    <p className="mt-5 text-[13px] text-ink-2">
      {t('lib_in_plant', { n: list.length })} {links}
      {list.length > 3 && ` +${list.length - 3}`}
    </p>
  )
}
