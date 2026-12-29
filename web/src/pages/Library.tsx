import { ExternalLink } from 'lucide-react'
import { useMemo, useState } from 'react'
import { useSearchParams } from 'react-router'
import { type Entry, fullName, useCan, useLibrary } from '../api/queries'
import type { DeviceClass } from '../api/types'
import { type Key, useI18n } from '../i18n'
import { matches } from '../text'
import { Button, cx, Empty, Input, Modal, Select } from '../ui/base'
import { DeviceArt } from '../ui/device'
import { PageHead } from '../ui/Shell'
import { DeviceForm } from './device/DeviceForm'

/** Filter row and models by family; also used to pick a model for a new device. */
export function LibraryBrowser({ onPick, height }: { onPick: (e: Entry) => void; height?: string }) {
  const { t, text } = useI18n()
  const lib = useLibrary()
  const [q, setQ] = useState('')
  const [vendor, setVendor] = useState('')
  const [kind, setKind] = useState('')
  const kinds = useMemo(() => [...new Set(lib.entries.map((e) => e.family.class))].sort(), [lib])

  const groups = useMemo(() => {
    const out = new Map<string, Entry[]>()
    for (const e of lib.entries) {
      if ((vendor && e.vendor.id !== vendor) || (kind && e.family.class !== kind)) continue
      if (q && !matches(q, e.vendor.name, e.family.name, e.model.name, e.model.order_code)) continue
      out.set(e.family.id, [...(out.get(e.family.id) ?? []), e])
    }
    return [...out.values()]
  }, [lib, q, vendor, kind])
  const total = groups.reduce((n, g) => n + g.length, 0)

  return (
    <div className="flex min-h-0 flex-col gap-3" style={{ height }}>
      <div className="flex flex-wrap items-center gap-2">
        <Input
          value={q}
          onChange={(e) => setQ(e.target.value)}
          type="search"
          placeholder={t('lib_search')}
          aria-label={t('lib_search')}
          className="max-w-72"
        />
        <Select value={vendor} onChange={(e) => setVendor(e.target.value)} aria-label={t('brand')} className="max-w-48">
          <option value="">
            {t('brand')}: {t('all')}
          </option>
          {lib.vendors.map((v) => (
            <option key={v.vendor.id} value={v.vendor.id}>
              {v.vendor.name}
            </option>
          ))}
        </Select>
        <div className="flex flex-wrap gap-1">
          {kinds.map((k: DeviceClass) => (
            <button
              key={k}
              type="button"
              aria-pressed={kind === k}
              onClick={() => setKind(kind === k ? '' : k)}
              className={cx(
                'h-7 rounded-full border px-3 text-[13px]',
                kind === k
                  ? 'border-accent bg-accent-soft font-medium'
                  : 'border-line bg-panel text-ink-2 hover:border-line-strong',
              )}
            >
              {t(`k_${k}`)}
            </button>
          ))}
        </div>
        <span className="ml-auto text-[13px] text-ink-3 tabular-nums">{t('lib_count', { n: total })}</span>
      </div>
      <div className={cx('flex flex-col gap-3', height && 'min-h-0 flex-1 overflow-y-auto pr-1')}>
        {groups.map((g) => {
          const { vendor: v, family: f } = g[0]!
          return (
            // Families off screen are skipped by the browser until they come near.
            <section
              key={f.id}
              className="rounded-lg border border-line bg-panel px-4 pt-3 pb-4 [contain-intrinsic-size:auto_260px] [content-visibility:auto]"
            >
              <header className="flex flex-wrap items-baseline gap-x-3">
                <h2 className="font-semibold">
                  <span className="text-ink-3">{v.name}</span> {f.name}
                </h2>
                {f.lifecycle !== 'active' && <span className="text-[13px] text-ink-3">{t(`l_${f.lifecycle}`)}</span>}
                <p className="w-full max-w-[80ch] text-[13px] text-ink-2">{text(f.summary)}</p>
              </header>
              <ul className="mt-3 flex flex-wrap items-end gap-x-3 gap-y-4">
                {g.map((e) => (
                  <li key={e.model.id}>
                    <button
                      type="button"
                      onClick={() => onPick(e)}
                      className="flex min-w-24 flex-col items-center gap-2 rounded-md p-2 hover:bg-raised"
                    >
                      <DeviceArt model={e.model} fit={{ w: 240, h: 200, max: 0.85 }} />
                      <span className="max-w-60 text-center text-[13px] font-medium">{e.model.name}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          )
        })}
        {lib.ready && !groups.length && <Empty title={t('lib_empty')} />}
      </div>
    </div>
  )
}

/** Everything the library knows about one model. */
export function ModelDetails({ entry }: { entry: Entry }) {
  const { t, text } = useI18n()
  const { family: f, model: m } = entry
  const { width, height, depth, confirmed } = m.size
  const facts: [Key, string | null | undefined][] = [
    ['id_order_code', m.order_code],
    ['dims', `${width} × ${height}${depth ? ` × ${depth}` : ''} mm${confirmed ? '' : ` (${t('dims_guess')})`}`],
    [
      'screen',
      m.screen && `${m.screen.inches}″${m.screen.px_width ? `, ${m.screen.px_width} × ${m.screen.px_height}` : ''}`,
    ],
    [
      'io',
      m.digital_inputs != null || m.digital_outputs != null
        ? `${m.digital_inputs ?? '–'} / ${m.digital_outputs ?? '–'}`
        : null,
    ],
    [
      'ports',
      m.ports
        .map((p) => `${p.count > 1 ? `${p.count} × ` : ''}${PORT[p.kind] ?? p.kind}${p.label ? ` (${p.label})` : ''}`)
        .join(', '),
    ],
    ['supply', m.supply],
    ['software', f.tools.join(', ')],
    ['languages', f.languages.join(', ')],
    ['protocols', f.protocols.map((p) => (p.port ? `${p.name} (${p.port})` : p.name)).join(', ')],
  ]
  return (
    <div className="flex flex-col gap-6">
      <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-1.5">
        {facts.map(([k, v]) =>
          v ? (
            <div key={k} className="contents">
              <dt className="text-ink-3">{t(k)}</dt>
              <dd>{v}</dd>
            </div>
          ) : null,
        )}
      </dl>
      {text(m.note) && <p className="max-w-prose text-ink-2">{text(m.note)}</p>}
      {f.capabilities.length > 0 && (
        <section>
          <h3 className="mb-2 font-semibold">{t('capabilities')}</h3>
          <ul className="divide-y divide-line border-y border-line">
            {f.capabilities.map((c) => (
              <li key={c.function} className="grid gap-x-4 py-2 sm:grid-cols-[210px_1fr]">
                <span>{t(`f_${c.function}`)}</span>
                <span>
                  <span className={cx('font-medium', c.access === 'none' && 'text-ink-3')}>{t(`a_${c.access}`)}</span>
                  {c.access !== 'none' && (
                    <span className="text-[13px] text-ink-3">
                      {' · '}
                      {t(`e_${c.evidence}`)}
                      {c.requires_stop && ` · ${t('needs_stop')}`}
                    </span>
                  )}
                  {text(c.note) && <span className="block max-w-prose text-[13px] text-ink-2">{text(c.note)}</span>}
                </span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {f.sources.length > 0 && (
        <section>
          <h3 className="mb-1 font-semibold">{t('sources')}</h3>
          <ul className="text-[13px]">
            {f.sources.map((s) => (
              <li key={s.url}>
                <a
                  href={s.url}
                  target="_blank"
                  rel="noreferrer noopener"
                  className="inline-flex items-center gap-1 text-accent hover:underline"
                >
                  {s.title}
                  <ExternalLink size={12} />
                </a>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  )
}

const PORT: Record<string, string> = {
  ethernet: 'Ethernet',
  fiber: 'Fiber',
  rs232: 'RS-232',
  rs485: 'RS-485',
  rs422: 'RS-422',
  usb_a: 'USB-A',
  usb_b: 'USB-B',
  usb_mini: 'USB mini',
  usb_micro: 'USB micro',
  usb_c: 'USB-C',
  sd: 'SD',
  micro_sd: 'microSD',
  cf: 'CF',
  can: 'CAN',
  profibus: 'PROFIBUS',
  mpi: 'MPI',
  hdmi: 'HDMI',
}

export function LibraryPage() {
  const { t } = useI18n()
  const [params, setParams] = useSearchParams()
  const entry = useLibrary().byId.get(params.get('model') ?? '')
  const engineer = useCan('engineer')
  const [adding, setAdding] = useState<Entry>()
  return (
    <>
      <PageHead title={t('nav_library')} />
      <div className="px-5 pb-6">
        <LibraryBrowser onPick={(e) => setParams({ model: e.model.id })} />
      </div>
      {entry && !adding && (
        <Modal
          wide
          title={fullName(entry)}
          onClose={() => setParams({})}
          footer={
            engineer && (
              <Button variant="primary" onClick={() => setAdding(entry)}>
                {t('lib_add')}
              </Button>
            )
          }
        >
          <div className="grid gap-8 md:grid-cols-[minmax(0,380px)_1fr]">
            <div className="grid self-start justify-items-center rounded-lg bg-raised p-5">
              <DeviceArt model={entry.model} fit={{ w: 330, h: 460, max: 3 }} />
            </div>
            <ModelDetails entry={entry} />
          </div>
        </Modal>
      )}
      {adding && (
        <DeviceForm
          entry={adding}
          onClose={() => {
            setAdding(undefined)
            setParams({})
          }}
        />
      )}
    </>
  )
}
