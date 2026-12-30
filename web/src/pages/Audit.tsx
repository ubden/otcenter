import { useEffect, useMemo, useRef } from 'react'
import { useAreas, useAuditCheck, useCan, useDevices, useRetry } from '../api/queries'
import type { AuditEntry } from '../api/types'
import { useI18n } from '../i18n'
import { useAddress } from '../ui/address'
import { Button, Chip, Chips, Empty, ErrorNote, focusPage, Loading, Select } from '../ui/base'
import { PageHead } from '../ui/Shell'
import { runs, TOPICS, topicOf } from './audit/actions'
import { Chain } from './audit/Chain'
import { Entry } from './audit/Entry'
import { useTold } from './audit/useTold'
import { Day } from './log/Day'
import { byDay, DAY, startOfDay } from './log/days'
import { jumpTo } from './log/jump'
import { useMoments } from './log/time'
import { usePages } from './log/usePages'

const PAGE = 300
const PERIODS = ['1', '7', '30'] as const

export function AuditPage() {
  const { t } = useI18n()
  const admin = useCan('admin')
  return (
    <>
      <PageHead title={t('nav_audit')} sub={t('audit_p')} />
      {admin ? <Trail /> : <Empty title={t('audit_role')} />}
    </>
  )
}

const rowsOf = (page: AuditEntry[]) => page

function Trail() {
  const { t } = useI18n()
  const { on } = useMoments()
  const [params, change] = useAddress()
  const who = params.get('kim') ?? ''
  const topic = params.get('tur') ?? ''
  const period = PERIODS.find((p) => p === params.get('sure')) ?? ''
  const { list, error, more, loading, older } = usePages('/audit', ['audit'], PAGE, rowsOf)
  const retry = useRetry()
  const broken = useAuditCheck().data?.broken_at ?? null
  const told = useTold()
  const linkOf = useLinks()
  const box = useRef<HTMLDivElement>(null)
  /** The record to show once it is loaded. */
  const wanted = useRef<number>(undefined)

  const since = period ? startOfDay(Date.now()) - (Number(period) - 1) * DAY : 0
  const oldest = list?.at(-1)
  // A period that reaches further back than what is here asks for the rest by itself.
  const short = !!since && more && !!oldest && oldest.at >= since
  useEffect(() => {
    if (short && !loading && !error) older()
  }, [short, loading, error, older])

  const here = useMemo(() => (list ?? []).filter((a) => a.at >= since && (!who || a.actor === who)), [list, since, who])
  const days = useMemo(
    () =>
      byDay(topic ? here.filter((a) => topicOf(a) === topic) : here, (a) => a.at).map(
        ([day, all]) => [day, runs(all)] as const,
      ),
    [here, topic],
  )
  // Somebody from the address counts too, or the list would say "everybody" while it is filtered.
  const people = useMemo(
    () => [...new Set([...(list?.map((a) => a.actor) ?? []), ...(who ? [who] : [])])].sort(),
    [list, who],
  )

  const show = (id: number) => {
    wanted.current = id
    change({ kim: '', tur: '', sure: '' })
    if (oldest && oldest.id > id && more) older()
    // Without a filter to take away nothing would be drawn again.
    requestAnimationFrame(reveal)
  }
  const reveal = () => {
    const line = wanted.current && box.current?.querySelector<HTMLElement>(`[data-ids~="${wanted.current}"]`)
    if (!line) return
    wanted.current = undefined
    jumpTo(line)
  }
  useEffect(() => {
    if (!wanted.current) return
    if (error) wanted.current = undefined
    else if (oldest && oldest.id > wanted.current && more && !loading) older()
    else reveal()
  })

  if (!list)
    return error ? (
      <div className="px-5 sm:px-8">
        <ErrorNote error={error} onRetry={retry} />
      </div>
    ) : (
      <Loading />
    )
  const filtered = !!(who || topic || period)
  return (
    <div ref={box} className="flex flex-col px-5 pb-16 sm:px-8">
      {list[0] && <Chain newest={list[0].id} onShow={show} />}
      <div className="mt-8 mb-6 flex flex-wrap items-center gap-2">
        <Select
          aria-label={t('audit_who')}
          className="w-56 max-sm:w-[calc(50%-4px)]"
          value={who}
          onChange={(e) => change({ kim: e.target.value })}
        >
          <option value="">{t('audit_everybody')}</option>
          {people.map((p) => (
            <option key={p} value={p}>
              {told.nameOf(p)}
            </option>
          ))}
        </Select>
        <Select
          aria-label={t('audit_period')}
          className="w-44 max-sm:w-[calc(50%-4px)]"
          value={period}
          onChange={(e) => change({ sure: e.target.value })}
        >
          <option value="">{t('audit_period_all')}</option>
          {PERIODS.map((p) => (
            <option key={p} value={p}>
              {t(`audit_period_${p}`)}
            </option>
          ))}
        </Select>
        <Chips label={t('audit_topic')} className="max-sm:w-screen">
          {TOPICS.filter((k) => k === topic || here.some((a) => topicOf(a) === k)).map((k) => (
            <Chip
              key={k}
              on={k === topic}
              count={here.filter((a) => topicOf(a) === k).length}
              onClick={() => change({ tur: k === topic ? '' : k })}
            >
              {t(`audit_topic_${k}`)}
            </Chip>
          ))}
        </Chips>
      </div>
      {days.map(([day, all]) => (
        <Day key={day} at={day} lines={all.length}>
          <ol>
            {all.map((run) => (
              <Entry key={run.at(-1)!.id} run={run} told={told} linkOf={linkOf} broken={broken} />
            ))}
          </ol>
        </Day>
      ))}
      {!days.length && !short && (
        <Empty title={t(filtered ? 'audit_none' : 'audit_empty')}>
          {filtered && (
            <Button
              onClick={(e) => {
                focusPage(e.currentTarget)
                change({ kim: '', tur: '', sure: '' })
              }}
            >
              {t('filters_clear')}
            </Button>
          )}
        </Empty>
      )}
      {more && oldest && (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-line pt-6">
          <Button busy={loading} onClick={() => older()}>
            {t('audit_older')}
          </Button>
          <p className="text-[13px] text-ink-2">
            {t(filtered ? 'audit_loaded_filtered' : 'audit_loaded', { n: list.length, when: on(oldest.at, true) })}
          </p>
          <ErrorNote error={error} />
        </div>
      )}
    </div>
  )
}

/** The way to a device or area that still exists; the record keeps the names of all others. */
function useLinks() {
  const devices = useDevices().data
  const areas = useAreas().data
  return useMemo(() => {
    const ids = new Set(devices?.map((d) => d.id))
    const byName = new Map(devices?.map((d) => [d.name, d.id]))
    const areaByName = new Map(areas?.map((a) => [a.name, a.id]))
    return (a: AuditEntry) => {
      const id = (a.detail as { id?: string } | null)?.id
      const topic = a.action.split('.')[0]!
      if (topic === 'area') {
        const area = areaByName.get(a.target)
        return area && `/fabrika?bolum=${area}`
      }
      if (!['device', 'screen', 'version', 'backup', 'program', 'load', 'watch', 'card', 'card_image'].includes(topic))
        return undefined
      // Another device may have got the name of a deleted one.
      const device = id ? (ids.has(id) ? id : undefined) : byName.get(a.target)
      return device && `/cihaz/${device}`
    }
  }, [devices, areas])
}
