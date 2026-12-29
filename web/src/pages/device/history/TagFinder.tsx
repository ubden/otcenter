import { ArrowDown, X } from 'lucide-react'
import { type RefObject, useEffect, useId, useMemo, useRef, useState } from 'react'
import type { RungRow } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { matches } from '../../../text'
import { IconButton, Input } from '../../../ui/base'
import { leaves } from '../../../ui/diff'
import { isTag } from '../../../ui/operands'
import { bringTo } from './steps'

/** Finds the rungs that use a name. A name pressed in the drawing appears here too. */
export function TagFinder({
  rows,
  tag,
  onTag,
  content,
}: {
  rows: RungRow[]
  tag: string | undefined
  onTag: (tag: string | undefined) => void
  content: RefObject<HTMLElement | null>
}) {
  const { t } = useI18n()
  const list = useId()
  const [typed, setTyped] = useState('')
  const [missing, setMissing] = useState(false)
  const at = useRef(-1)
  /** Every name with the number of rungs that use it. */
  const names = useMemo(() => {
    const out = new Map<string, number>()
    for (const r of rows) {
      const found = [r.old, r.new].flatMap((x) => (x ? [...leaves(x.rung.series)].flatMap((e) => e.args) : []))
      for (const name of new Set(found.filter(isTag))) out.set(name, (out.get(name) ?? 0) + 1)
    }
    return out
  }, [rows])
  const next = () => {
    const uses = [...(content.current?.querySelectorAll<HTMLElement>('[data-use]') ?? [])]
    at.current = (at.current + 1) % Math.max(1, uses.length)
    const el = uses[at.current]
    if (el) bringTo(el)
  }
  /** Set when a part of a name was entered: the page goes there once its rungs are marked. */
  const going = useRef(false)
  useEffect(() => {
    if (tag && going.current) next()
    going.current = false
  }, [tag])
  const search = () => {
    if (tag) return next()
    if (!typed.trim()) return
    const found = [...names.keys()].sort().find((name) => matches(typed, name))
    going.current = !!found
    setMissing(!found)
    if (found) onTag(found)
  }
  if (!names.size) return null
  return (
    <form
      className="flex min-w-0 items-center gap-1"
      onSubmit={(e) => {
        e.preventDefault()
        search()
      }}
    >
      <Input
        list={list}
        value={tag ?? typed}
        spellCheck={false}
        aria-label={t('tag_find')}
        placeholder={t('tag_find')}
        className="w-44 font-mono text-[13px] max-sm:w-32"
        onChange={(e) => {
          at.current = -1
          setMissing(false)
          setTyped(e.target.value)
          onTag(names.has(e.target.value) ? e.target.value : undefined)
        }}
      />
      <datalist id={list}>
        {[...names.keys()].sort().map((name) => (
          <option key={name} value={name} />
        ))}
      </datalist>
      {missing && !tag && (
        <span className="px-1 text-[13px] text-ink-2" role="status">
          {t('search_empty', { q: typed })}
        </span>
      )}
      {tag && (
        <>
          <span className="px-1 text-[13px] whitespace-nowrap text-ink-2 tabular-nums" role="status">
            {t('tag_uses', { n: names.get(tag) ?? 0 })}
          </span>
          <IconButton label={t('tag_next')} type="submit">
            <ArrowDown size={15} />
          </IconButton>
          <IconButton
            label={t('clear')}
            onClick={() => {
              setTyped('')
              onTag(undefined)
            }}
          >
            <X size={15} />
          </IconButton>
        </>
      )}
    </form>
  )
}
