import { memo, useId, useState } from 'react'
import { Link } from 'react-router'
import type { AuditEntry } from '../../api/types'
import { useI18n } from '../../i18n'
import { CopyButton, cx } from '../../ui/base'
import { Filled } from '../log/Filled'
import { useMoments } from '../log/time'
import { detailOf, type Run, sentenceOf } from './actions'
import type { useTold } from './useTold'

/** One step of somebody as a sentence. The stored record itself is behind its number. */
export const Entry = memo(function Entry({
  run,
  told,
  linkOf,
  broken,
}: {
  run: Run
  told: ReturnType<typeof useTold>
  linkOf: (a: AuditEntry) => string | undefined
  broken: number | null
}) {
  const { t } = useI18n()
  const { time } = useMoments()
  const [raw, setRaw] = useState(false)
  const panel = useId()
  const [a] = run
  const detail = detailOf(a)
  const link = linkOf(a)
  const notes = told.notes(a)
  const torn = run.some((x) => x.id === broken)
  const [from, to] = [run.at(-1)!.id, a.id]
  return (
    <li
      data-ids={run.map((x) => x.id).join(' ')}
      className="jump-mark -mx-2 grid grid-cols-[2.75rem_minmax(0,1fr)_auto] gap-x-4 rounded-lg px-2 py-1.5"
    >
      <time
        dateTime={new Date(a.at).toISOString()}
        className="text-right text-[13px] leading-[21px] text-ink-3 tabular-nums"
      >
        {time(a.at)}
      </time>
      <div className="min-w-0">
        <p className="break-words text-ink-2">
          <Filled
            text={t(sentenceOf(a))}
            parts={{
              who: <span className="font-medium text-ink">{told.nameOf(a.actor)}</span>,
              target: link ? (
                <Link to={link} viewTransition className="font-medium text-ink hover:underline">
                  {a.target}
                </Link>
              ) : (
                <span className="font-medium text-ink">{a.target}</span>
              ),
              from: <span className="font-medium text-ink">{String(detail.from ?? '')}</span>,
              n: String(detail.version ?? ''),
              code: <code className="font-mono text-[13px]">{a.action}</code>,
            }}
          />
          {run.length > 1 && (
            <span className="ml-2 font-medium text-ink tabular-nums">{t('times_n', { n: run.length })}</span>
          )}
        </p>
        {notes.length > 0 && <p className="text-[13px] break-words text-ink-3">{notes.join(' · ')}</p>}
        {torn && <p className="text-[13px] font-medium text-fault">{t('audit_torn')}</p>}
      </div>
      <button
        type="button"
        aria-expanded={raw}
        aria-controls={panel}
        title={t('audit_raw')}
        aria-label={`${t('audit_raw')}: ${to}`}
        onClick={() => setRaw(!raw)}
        className={cx(
          'h-8 min-w-11 -my-1 self-start rounded-lg px-2 text-right text-[13px] tabular-nums hover:bg-raised hover:text-ink',
          raw ? 'bg-raised text-ink' : 'text-ink-3',
        )}
      >
        {from === to ? to : `${from}–${to}`}
      </button>
      {raw && (
        <div id={panel} className="col-span-3 mt-2 mb-3 flex flex-col gap-2 sm:col-span-1 sm:col-start-2">
          {run.map((x) => (
            <Raw key={x.id} a={x} />
          ))}
        </div>
      )}
    </li>
  )
})

function Raw({ a }: { a: AuditEntry }) {
  const { when } = useI18n()
  const text = JSON.stringify(a, null, 1)
  return (
    <div className="flex items-start gap-3 rounded-xl bg-raised px-4 py-3">
      <div className="min-w-0 flex-1 font-mono text-[12.5px]">
        <p>
          <span className="font-medium">{a.action}</span>
          <span className="text-ink-2"> · {a.actor}</span>
          {a.target && <span className="text-ink-2"> · {a.target}</span>}
        </p>
        <p className="text-ink-2">
          {a.id} · {when(a.at)}
        </p>
        <pre className="mt-1 break-all whitespace-pre-wrap text-ink-2">{JSON.stringify(a.detail)}</pre>
      </div>
      <CopyButton text={text} />
    </div>
  )
}
