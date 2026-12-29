import { type ReactNode, useRef, useState } from 'react'
import { useCards } from '../../../api/cards'
import type { Card, CardRefusal, CardState } from '../../../api/types'
import { type Key, useI18n } from '../../../i18n'
import { cx, ErrorNote, Loading } from '../../../ui/base'
import { fileSize } from '../history/words'

/** Numbers are given again to other disks; together with size and name it is the same card. */
export const cardId = (c: Card) => `${c.number} ${c.size} ${c.name}`

const reason = (r: CardRefusal): Key => (typeof r === 'object' ? `card_no_${r.in_service}` : `card_no_${r}`)

/** What is on a card, as far as OTCenter can tell. */
export function useCardWords() {
  const { t, locale } = useI18n()
  return {
    /** The moment an image was taken, which is its name. */
    at: (ms: number) => new Date(ms).toLocaleString(locale, { dateStyle: 'long', timeStyle: 'short' }),
    content: (c: Card['content']) => t(c ? `card_content_${c}` : 'card_content_unknown'),
    /** The same beside the word "content". */
    contentOnly: (c: Card['content']) => t(c ? `card_content_${c}` : 'card_content_none'),
    volumes: (c: Card) =>
      c.volumes.map((v) => [v.path.replace(/\\$/, ''), v.label, v.file_system].filter(Boolean).join(' ')).join(', '),
  }
}

/**
 * The disks of the computer with the server, read again every few seconds while `on`, and the
 * one that somebody chose. `need` are the bytes that have to fit on it. With `suggest` the one
 * card that was just put in is chosen by itself.
 */
export function useChoice({ on, need = 0, suggest }: { on: boolean; need?: number; suggest?: boolean }) {
  const { data, error } = useCards(on)
  const [picked, pick] = useState<string>()
  /** The cards that were there from the beginning. */
  const before = useRef<Set<string>>(undefined)
  const usable = data?.cards.filter((c) => !c.refused) ?? []
  // An empty list of a server that cannot see cards says nothing about them.
  if (data?.state === 'ready' || usable.length > 0) before.current ??= new Set(usable.map(cardId))
  const isNew = (c: Card) => !!before.current && !before.current.has(cardId(c))
  const fresh = usable.filter(isNew)
  const only = suggest && !picked && fresh.length === 1 && fresh[0]!.size >= need ? fresh[0] : undefined
  return { data, error, need, usable, isNew, picked, pick, chosen: usable.find((c) => cardId(c) === picked) ?? only }
}

/** The list for a choice. Disks that are never touched are there as well and say why. */
export function ChooseCard({
  choice,
  children,
}: {
  choice: ReturnType<typeof useChoice>
  /** Another way for somebody who cannot get on here. */
  children?: ReactNode
}) {
  const { t, locale } = useI18n()
  const { data, error, need, usable, isNew, picked, pick, chosen } = choice
  const refused = data?.cards.filter((c) => c.refused) ?? []
  if (!data) return error ? <ErrorNote error={error} /> : <Loading className="px-0 py-2 sm:px-0" />
  return (
    <>
      {data.state !== 'ready' && <NoAccess state={data.state}>{children}</NoAccess>}
      {error && <ErrorNote error={error} />}
      {picked && !chosen && <p role="status">{t('card_taken_out')}</p>}
      {usable.length > 0 ? (
        <div role="radiogroup" aria-label={t('card_pick')} className="divide-y divide-line border-y border-line">
          {usable.map((c) => {
            const small = c.size < need
            const id = cardId(c)
            return (
              <label
                key={id}
                className={cx(
                  'group/card flex items-start gap-3.5 px-1 py-3',
                  small ? 'text-ink-3' : 'cursor-pointer hover:bg-raised/60',
                )}
              >
                <input
                  type="radio"
                  name="card"
                  disabled={small}
                  checked={!!chosen && cardId(chosen) === id}
                  onChange={() => pick(id)}
                  className="mt-0.5 size-4.5 shrink-0 appearance-none rounded-full border border-line-strong bg-panel checked:border-[5.5px] checked:border-ink disabled:opacity-50"
                />
                <span className="min-w-0 flex-1">
                  <span className="flex flex-wrap items-baseline justify-between gap-x-4">
                    <span className="min-w-0 font-medium break-words">
                      {c.name || t('card_unnamed')}
                      {isNew(c) && (
                        <span className="ml-2 text-[13px] font-medium text-accent">{t('card_just_in')}</span>
                      )}
                    </span>
                    <span className="tabular-nums">{fileSize(c.size, locale)}</span>
                  </span>
                  <About card={c} />
                  {small && (
                    <span className="block text-[13px]">{t('card_too_small', { size: fileSize(need, locale) })}</span>
                  )}
                </span>
              </label>
            )
          })}
        </div>
      ) : (
        (data.state === 'ready' || data.cards.length > 0) && (
          <div role="status" className="border-y border-line py-5">
            <p className="font-semibold">{t('card_wait')}</p>
            <p className="mt-1 max-w-prose text-ink-2">{t('card_wait_p')}</p>
          </div>
        )
      )}
      {refused.length > 0 && (
        <section>
          <h3 className="text-[13px] font-medium text-ink-2">{t('card_refused')}</h3>
          <ul className="mt-1.5 flex flex-col gap-1.5">
            {refused.map((c) => (
              <li
                key={cardId(c)}
                className="gap-x-4 text-[13px] text-ink-3 sm:flex sm:items-baseline sm:justify-between"
              >
                <span className="block min-w-0 break-words">
                  {[c.name || t('card_unnamed'), c.volumes.map((v) => v.path.replace(/\\$/, '')).join(' ')]
                    .filter(Boolean)
                    .join(', ')}
                  {!!c.size && `, ${fileSize(c.size, locale)}`}
                </span>
                <span className="block sm:text-right">{t(reason(c.refused!))}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  )
}

function About({ card: c }: { card: Card }) {
  const { t } = useI18n()
  const words = useCardWords()
  const facts = [
    t(c.bus === 'virtual' ? 'card_trial' : `card_bus_${c.bus}`),
    words.volumes(c),
    words.content(c.content),
  ]
  return <span className="block text-[13px] text-ink-2">{facts.filter(Boolean).join(' · ')}</span>
}

/** Why this server cannot get at cards, and what somebody can do about it. */
function NoAccess({ state, children }: { state: Exclude<CardState, 'ready'>; children?: ReactNode }) {
  const { t } = useI18n()
  return (
    <div role="status" className="rounded-xl bg-raised px-4 py-3.5">
      <p className="font-semibold">{t(`card_${state}`)}</p>
      <p className="mt-1 max-w-prose text-ink-2">{t(`card_${state}_p`)}</p>
      {children && <div className="mt-3">{children}</div>}
    </div>
  )
}
