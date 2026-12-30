import { ArrowUpRight } from 'lucide-react'
import { type KeyboardEvent, useRef, useState } from 'react'
import type { Text } from '../../api/types'
import { usePrefs } from '../../prefs'
import { type Answer, type Cell, PRODUCTS, type Product, READ_ON, ROWS, type Row } from '../compare'
import { cx } from '../ui'
import { useWords } from '../words'
import { Section } from './parts'

/** Without rows there is nothing to compare, and no section. */
export function CompareScene({ products = PRODUCTS, rows = ROWS }: { products?: Product[]; rows?: Row[] }) {
  const w = useWords().compare
  const lang = usePrefs((s) => s.lang)
  if (!rows.length) return null
  const day = new Date(`${READ_ON}T12:00:00`).toLocaleDateString(lang === 'tr' ? 'tr-TR' : 'en-GB', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
  return (
    <Section id="karsilastirma" title={w.title} lead={w.lead} className="bg-panel">
      <Matrix products={products} rows={rows} />
      <p className="mt-5 max-w-[90ch] text-[13px] text-ink-3">{w.readOn(day)}</p>
    </Section>
  )
}

interface At {
  row: number
  col: number
}

export function Matrix({ products, rows }: { products: Product[]; rows: Row[] }) {
  const w = useWords().compare
  const lang = usePrefs((s) => s.lang)
  const say = (t: Text) => t[lang]
  const table = useRef<HTMLTableElement>(null)
  const [over, setOver] = useState<At>()
  // A pressed cell stays, so that its link can be reached.
  const [held, setHeld] = useState<At>()
  const at = held ?? over
  const shown: { row: Row; product: Product; cell: Cell } | undefined = at && {
    row: rows[at.row]!,
    product: products[at.col]!,
    cell: rows[at.row]!.cells[products[at.col]!.id]!,
  }

  const move = (e: KeyboardEvent, row: number, col: number) => {
    const by = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] }[e.key]
    if (e.key === 'Escape') setHeld(undefined)
    if (!by) return
    e.preventDefault()
    setHeld(undefined)
    table.current
      ?.querySelector<HTMLButtonElement>(`[data-cell="${row + by[0]!}-${col + by[1]!}"]`)
      ?.focus({ preventScroll: false })
  }
  // One cell takes part in the order of the Tab key, the arrows reach the others.
  const [stop, setStop] = useState<At>({ row: 0, col: 0 })

  return (
    <div className="site-answers mt-12 sm:mt-16">
      <ul className="mb-5 flex flex-wrap gap-x-7 gap-y-2 text-sm text-ink-2">
        {(['yes', 'partly', 'no', 'unknown'] as const).map((a) => (
          <li key={a} className="flex items-center gap-2">
            <Shape answer={a} size={17} />
            {w.answers[a]}
          </li>
        ))}
        <li className="basis-full text-[13px] text-ink-3 md:hidden">{w.scroll}</li>
      </ul>
      <div className="site-matrix">
        <table ref={table} className="w-full border-separate border-spacing-0">
          <caption className="sr-only">{w.title}</caption>
          <thead>
            <tr>
              <th scope="col">
                <span className="sr-only">{w.feature}</span>
              </th>
              {products.map((p) => (
                <th key={p.id} scope="col" className={cx(p.id === 'otcenter' && 'is-ours')}>
                  <span className="block font-semibold">{p.name}</span>
                  {p.maker !== p.name && <span className="block text-xs font-normal text-ink-3">{p.maker}</span>}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row, r) => (
              <tr key={row.id} className={cx(at?.row === r && 'is-at')}>
                <th scope="row">{say(row.name)}</th>
                {products.map((p, c) => {
                  const { answer, why } = row.cells[p.id]!
                  const here = at?.row === r && at.col === c
                  return (
                    <td key={p.id} className={cx(p.id === 'otcenter' && 'is-ours')}>
                      <button
                        type="button"
                        data-cell={`${r}-${c}`}
                        data-here={here}
                        aria-pressed={held?.row === r && held.col === c}
                        aria-label={`${w.answers[answer]}. ${say(why)}`}
                        tabIndex={stop.row === r && stop.col === c ? 0 : -1}
                        onPointerEnter={(e) => e.pointerType !== 'touch' && setOver({ row: r, col: c })}
                        onFocus={() => {
                          setStop({ row: r, col: c })
                          setOver({ row: r, col: c })
                        }}
                        onKeyDown={(e) => move(e, r, c)}
                        onClick={() => setHeld(held?.row === r && held.col === c ? undefined : { row: r, col: c })}
                      >
                        <Shape answer={answer} />
                      </button>
                    </td>
                  )
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {/* A cell has the same reason in its own name, so that it is not read out twice. */}
      <div className="site-reason" data-open={!!shown} data-theme="dark">
        {shown ? (
          <>
            <Shape answer={shown.cell.answer} size={24} />
            <p className="min-w-0 flex-1 basis-64">
              <span className="block text-[13px] text-ink-2">
                {shown.product.name}, {say(shown.row.name)}
              </span>
              <span className="block leading-snug font-medium">{say(shown.cell.why)}</span>
            </p>
            {shown.cell.source && (
              <a
                href={shown.cell.source}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-9 items-center gap-1.5 rounded-full bg-ink/12 px-4 text-sm font-medium hover:bg-ink/20"
              >
                {w.source}
                <ArrowUpRight size={15} />
              </a>
            )}
          </>
        ) : (
          <p className="text-ink-2">{w.pick}</p>
        )}
      </div>
    </div>
  )
}

/** Four answers, four shapes: they can be told apart without any colour. */
export function Shape({ answer, size = 22 }: { answer: Answer; size?: number }) {
  return (
    <svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true" className="shrink-0" fill="none">
      {answer === 'yes' && (
        <>
          <circle cx="12" cy="12" r="10" fill="currentColor" />
          <path
            d="M7.4 12.4l3.1 3.1 6.2-6.6"
            stroke="var(--under)"
            strokeWidth="2.4"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </>
      )}
      {answer === 'partly' && (
        <>
          <circle cx="12" cy="12" r="9" stroke="currentColor" strokeWidth="2" />
          <path d="M12 3a9 9 0 0 0 0 18z" fill="currentColor" />
        </>
      )}
      {answer === 'no' && (
        <path d="M6.5 6.5l11 11M17.5 6.5l-11 11" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" />
      )}
      {answer === 'unknown' && (
        <circle
          cx="12"
          cy="12"
          r="8"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeDasharray="1.2 4.2"
          strokeLinecap="round"
        />
      )}
    </svg>
  )
}
