import { Check } from 'lucide-react'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { Wordmark } from '../../ui/Shell'
import { DISPLAY } from '../../ui/stage'
import { type Answers, areasOf, STEPS } from './answers'
import type { Rail } from './arrange'
import { DEMO } from './demo'
import { Wall } from './Wall'

/** The plant as far as the answers built it, and the way that is left. All is done past the last step. */
export function Growing({ a, step, onStep }: { a: Answers; step: number; onStep?: (step: number) => void }) {
  const { t } = useI18n()
  const areas = areasOf(a)
  const demo = step >= STEPS.indexOf('first') && a.demo
  const rails: Rail[] = [
    // The server puts demo devices into an area that already has the right name.
    ...areas
      .filter((name) => !demo || !DEMO.some((d) => d.name === name))
      .map((name, i) => ({ key: `${i}`, name, devices: [] })),
    ...(demo ? DEMO : []),
  ]
  const answers = [
    areas.length ? t('setup_n_areas', { n: areas.length }) : a.plant,
    a.username && a.name ? `${a.name} (${a.username})` : a.name,
    a.storage,
    a.copy.wanted ? a.copy.path : t('setup_copy_none'),
    t(a.demo ? 'setup_demo' : 'setup_empty'),
  ]
  return (
    <>
      <div className="px-5 pt-5 sm:px-8 sm:pt-7">
        <Wordmark className="max-lg:hidden" />
        <p className={cx('max-lg:truncate lg:mt-10 lg:line-clamp-2 lg:pb-1', DISPLAY, !a.plant.trim() && 'text-ink-3')}>
          {a.plant.trim() || t('setup_no_name')}
        </p>
      </div>
      <Wall rails={rails.length ? rails : [{ key: 'plant', devices: [] }]} more={(n) => t('setup_more_areas', { n })} />
      <ol className="flex gap-2 px-5 pb-4 sm:px-8 lg:pb-7" aria-label={t('setup_title')}>
        {STEPS.map((s, i) => {
          const done = i < step
          return (
            <li key={s} aria-current={i === step ? 'step' : undefined} className="min-w-0 flex-1">
              <button
                type="button"
                disabled={!done || !onStep}
                onClick={() => onStep?.(i)}
                className="w-full rounded-lg text-left outline-offset-4 enabled:hover:[&_b]:underline"
              >
                <span
                  className={cx(
                    'mb-2.5 block h-1 rounded-full transition-colors duration-300',
                    i <= step ? 'bg-ink' : 'bg-ink/18',
                  )}
                />
                <b
                  className={cx(
                    'flex items-center gap-1 text-xs font-medium sm:text-[13px]',
                    i === step ? 'text-ink' : done ? 'text-ink-2' : 'text-ink-3',
                  )}
                >
                  <span className="truncate">{t(`setup_${s}`)}</span>
                  {done && <Check size={13} strokeWidth={2.6} className="shrink-0 max-sm:hidden" />}
                </b>
                <span className="block h-4.5 truncate text-xs text-ink-3 max-sm:hidden">{done && answers[i]}</span>
              </button>
            </li>
          )
        })}
      </ol>
    </>
  )
}
