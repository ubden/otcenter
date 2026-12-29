import { Check, ChevronDown } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import type { ScreenAccess } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, Facts } from '../../../ui/base'

const FACTS = ['password', 'licence', 'note'] as const

/** What the library knows about reaching the screen of this family is worth showing. */
export const hasGuide = (access: ScreenAccess | null | undefined, text: (x: ScreenAccess['note']) => string) =>
  !!access && (access.setup.length > 0 || access.method === 'vnc' || !!text(access.note))

/**
 * The way to switch on the screen access of exactly this family, to be followed at the
 * panel and ticked off step by step.
 */
export function Guide({
  access,
  memory,
  end,
}: {
  access: ScreenAccess
  /** Names the device, so that the ticks are still there when the phone comes out of the pocket. */
  memory: string
  /** Stands at the end of every way. */
  end?: ReactNode
}) {
  const { t, text } = useI18n()
  const facts = FACTS.filter((k) => text(access[k])).map((k) => [t(`screen_${k}`), text(access[k])] as [string, string])
  const several = access.setup.length > 1
  return (
    <div className="flex flex-col gap-8">
      {several && <p className="-mb-4 text-ink-2">{t('screen_ways', { n: access.setup.length })}</p>}
      {access.setup.length > 0 ? (
        <div className={several ? 'divide-y divide-line border-y border-line' : ''}>
          {access.setup.map((way, i) => {
            const steps = <Way way={way} memory={`${memory}:${i}`} end={end} />
            const name = (
              <span className="min-w-0 flex-1">
                <span className="block text-base font-semibold">{text(way.title)}</span>
                <span className="block text-[13px] text-ink-2">{t(`place_${way.place}`)}</span>
              </span>
            )
            return several ? (
              <details key={text(way.title)} name={memory} open={i === 0} className="group/way">
                <summary className="flex list-none items-center gap-4 py-4 [&::-webkit-details-marker]:hidden">
                  {name}
                  <ChevronDown
                    size={18}
                    aria-hidden="true"
                    className="shrink-0 text-ink-3 transition-transform group-open/way:rotate-180"
                  />
                </summary>
                <div className="pt-2 pb-7">{steps}</div>
              </details>
            ) : (
              <div key={text(way.title)}>
                <h3 className="mb-6">{name}</h3>
                {steps}
              </div>
            )
          })}
        </div>
      ) : (
        <div>
          <p className="max-w-prose text-ink-2">{t('screen_steps_none')}</p>
          {end && <div className="mt-5">{end}</div>}
        </div>
      )}
      {facts.length > 0 && <Facts rows={facts} />}
    </div>
  )
}

const stored = (key: string): number[] => {
  try {
    return JSON.parse(sessionStorage.getItem(key) ?? '[]')
  } catch {
    return []
  }
}

function Way({ way, memory, end }: { way: ScreenAccess['setup'][number]; memory: string; end?: ReactNode }) {
  const { t, text } = useI18n()
  const key = `otcenter-steps:${memory}`
  const [done, setDone] = useState(() => new Set(stored(key)))
  const next = way.steps.findIndex((_, n) => !done.has(n))
  const tick = (n: number) => {
    const list = new Set(done)
    list.has(n) ? list.delete(n) : list.add(n)
    setDone(list)
    sessionStorage.setItem(key, JSON.stringify([...list]))
  }
  return (
    <>
      <ol className="steps">
        {way.steps.map((step, n) => {
          const ticked = done.has(n)
          return (
            <li key={step.en}>
              <label className="group/step relative flex cursor-pointer gap-4 pb-5">
                <input type="checkbox" checked={ticked} onChange={() => tick(n)} className="peer sr-only" />
                <span
                  className={cx(
                    'steps-node text-[13px] font-semibold tabular-nums transition-colors peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent',
                    ticked
                      ? 'bg-ink text-panel'
                      : n === next
                        ? 'text-ink ring-2 ring-ink ring-inset'
                        : 'text-ink-2 ring-1 ring-line-strong ring-inset group-hover/step:ring-ink-3',
                  )}
                >
                  {ticked ? <Check size={15} strokeWidth={3} aria-hidden="true" /> : n + 1}
                </span>
                <span
                  className={cx(
                    'max-w-prose pt-[3px] transition-colors',
                    ticked ? 'text-ink-3' : n === next && done.size > 0 && 'font-medium',
                  )}
                >
                  {text(step)}
                </span>
              </label>
            </li>
          )
        })}
        {end && (
          <li className="relative flex gap-4">
            <span
              className={cx(
                'steps-node ring-inset',
                next < 0 ? 'ring-2 ring-ink' : 'ring-1 ring-line-strong [&>span]:opacity-0',
              )}
            >
              <span className="size-2.5 rounded-full bg-ink transition-opacity" />
            </span>
            <span className="min-w-0 flex-1">{end}</span>
          </li>
        )}
      </ol>
      <p className="mt-5 text-[13px] text-ink-3">
        {t(way.evidence === 'documented' ? 'screen_steps_documented' : 'screen_steps_unverified')}{' '}
        {way.source && (
          <a href={way.source} target="_blank" rel="noreferrer" className="text-accent hover:underline">
            {t('source')}
          </a>
        )}
      </p>
    </>
  )
}
