import { useMemo } from 'react'
import { Link } from 'react-router'
import { useAreas, useDevices, useEvents, useLibrary, useStatuses } from '../api/queries'
import { type Key, useI18n } from '../i18n'
import { Button, cx, Empty, Panel } from '../ui/base'
import { DeviceArt, Mark, type Shown, StateLabel, shown, URGENCY } from '../ui/device'
import { PageHead } from '../ui/Shell'
import { EventRow } from './Events'

export function Overview() {
  const { t, ago, text } = useI18n()
  const areas = useAreas().data ?? []
  const devices = useDevices().data
  const statuses = useStatuses()
  const events = useEvents(undefined, 12).data ?? []
  const lib = useLibrary()

  const rows = useMemo(
    () =>
      (devices ?? [])
        .map((d) => ({ d, s: statuses.get(d.id), c: shown(d, statuses.get(d.id)) }))
        .sort((a, b) => URGENCY.indexOf(a.c) - URGENCY.indexOf(b.c) || (a.s?.since ?? 0) - (b.s?.since ?? 0)),
    [devices, statuses],
  )
  const count = (c: Shown) => rows.filter((r) => r.c === c).length
  const attention = rows.filter((r) => ['fault', 'offline', 'warning'].includes(r.c))
  const plant = areas.find((a) => !a.parent_id)

  if (devices && !devices.length) {
    return (
      <>
        <PageHead title={plant?.name ?? t('nav_overview')} />
        <Empty title={t('overview_empty_h')}>
          <p className="text-ink-2">{t('overview_empty_p')}</p>
          <Link to="/fabrika">
            <Button variant="primary">{t('add_device')}</Button>
          </Link>
        </Empty>
      </>
    )
  }

  return (
    <>
      <PageHead title={plant?.name ?? t('nav_overview')} sub={t('overview_n_devices', { n: rows.length })}>
        <ul className="flex flex-wrap gap-x-5 gap-y-1">
          {URGENCY.filter((c) => count(c)).map((c) => (
            <li key={c}>
              <Link to={`/cihazlar?durum=${c}`} className="inline-flex items-center gap-1.5 hover:underline">
                <Mark c={c} />
                <span className="font-semibold tabular-nums">{count(c)}</span>
                <span className="text-ink-2">{t(`c_${c}` as Key)}</span>
              </Link>
            </li>
          ))}
        </ul>
      </PageHead>
      <div className="grid gap-4 px-5 pb-6 xl:grid-cols-[1fr_400px]">
        <div className="flex min-w-0 flex-col gap-4">
          <Panel title={t('overview_attention')}>
            {attention.length ? (
              <ul className="divide-y divide-line">
                {attention.map(({ d, s, c }) => (
                  <li key={d.id}>
                    <Link to={`/cihaz/${d.id}`} className="flex items-center gap-4 px-4 py-2.5 hover:bg-raised">
                      <span className="grid h-16 w-24 shrink-0 place-items-center">
                        <DeviceArt model={lib.byId.get(d.model_id)?.model} status={s ?? null} fit={{ w: 96, h: 64 }} />
                      </span>
                      <span className="min-w-0 flex-1">
                        <span className="block truncate font-semibold">{d.name}</span>
                        <span className="block truncate text-[13px] text-ink-3">
                          {[d.asset_tag, areas.find((a) => a.id === d.area_id)?.name].filter(Boolean).join(' · ')}
                        </span>
                      </span>
                      <span className="text-right">
                        <StateLabel c={c} />
                        <span className="block text-[13px] text-ink-3">
                          {s?.diagnostics.find((x) => x.severity !== 'info')
                            ? text(s.diagnostics.find((x) => x.severity !== 'info')!.text)
                            : c === 'warning' && s && s.mode !== 'unknown'
                              ? t(`m_${s.mode}`)
                              : null}
                          {s && ` ${ago(s.since)}`}
                        </span>
                      </span>
                    </Link>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="flex items-center gap-2 px-4 py-5 text-ink-2">
                <Mark c="ok" />
                {t('overview_all_ok')}
              </p>
            )}
          </Panel>
          <div className="grid gap-4 lg:grid-cols-2">
            {areas
              .map((a) => ({ a, list: rows.filter((r) => r.d.area_id === a.id) }))
              .filter((x) => x.list.length)
              .map(({ a, list }) => (
                <Link
                  key={a.id}
                  to={`/fabrika?bolum=${a.id}`}
                  className="rounded-lg border border-line bg-panel p-4 hover:border-line-strong"
                >
                  <span className="flex items-baseline justify-between gap-2">
                    <span className="truncate font-semibold">{a.name}</span>
                    <span className="shrink-0 text-[13px] text-ink-3">
                      {t('overview_n_devices', { n: list.length })}
                    </span>
                  </span>
                  <span className="relative mt-3 flex h-24 items-center gap-3 overflow-hidden px-2">
                    <span className="din-rail absolute inset-x-0 h-4" />
                    {list.slice(0, 12).map(({ d, s, c }) => (
                      <span key={d.id} className="relative" title={d.name}>
                        <DeviceArt
                          model={lib.byId.get(d.model_id)?.model}
                          status={s ?? null}
                          fit={{ w: 130, h: 92, max: 0.62 }}
                        />
                        {c !== 'ok' && (
                          <span
                            className={cx(
                              'absolute -top-1 -right-1.5 grid size-5 place-items-center rounded-full border border-line bg-panel',
                            )}
                          >
                            <Mark c={c} size={12} />
                          </span>
                        )}
                      </span>
                    ))}
                  </span>
                </Link>
              ))}
          </div>
        </div>
        <Panel
          title={t('overview_events')}
          className="self-start"
          actions={
            <Link to="/olaylar" className="text-[13px] font-medium text-accent hover:underline">
              {t('show_all')}
            </Link>
          }
        >
          {events.length ? (
            <ul className="divide-y divide-line">
              {events.map((e) => (
                <EventRow key={e.id} e={e} compact />
              ))}
            </ul>
          ) : (
            <p className="px-4 py-5 text-ink-2">{t('events_none')}</p>
          )}
        </Panel>
      </div>
    </>
  )
}
