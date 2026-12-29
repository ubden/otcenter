import { Pause, Play } from 'lucide-react'
import { useEffect, useMemo, useState } from 'react'
import { needsAddresses, useLiveIo } from '../../../api/pins'
import { useCan, useDrivers } from '../../../api/queries'
import type { Device, DeviceStatus, Model } from '../../../api/types'
import { frontLamps, lampsFrom } from '../../../drawings'
import { useI18n } from '../../../i18n'
import { Button, cx, Empty, ErrorNote, Heading, Loading, Tick } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { AddressForm } from './AddressForm'
import { directed, frontOf, isOld } from './front'
import { LiveBoard } from './LiveBoard'
import { LiveFront } from './LiveFront'
import { Rows } from './Rows'
import { EVERY, GAP, groups, SPAN } from './trace'

/** Whether the driver of this device can read its terminals. */
export function useReadsPins(device: Device | undefined) {
  const driver = useDrivers().data?.find((d) => d.id === device?.driver)
  return !!device?.host && !!driver?.capabilities.some((c) => c.function === 'io' && c.access !== 'none')
}

/** Time since `at`, correct when the page appears and as soon as it passes `GAP`. */
function useWaited(at: number, on: boolean) {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    if (!on) return
    const timer = setTimeout(() => setNow(Date.now()), Math.max(0, at + GAP - Date.now()) + 1)
    return () => clearTimeout(timer)
  }, [at, on])
  return on ? now - at : 0
}

/** Terminals of a controller or pins of a board as they are right now. */
export function PinsTab({ device, status, model }: { device: Device; status?: DeviceStatus; model?: Model }) {
  const { t, locale } = useI18n()
  const engineer = useCan('engineer')
  const [live, setLive] = useState(true)
  const [only, setOnly] = useState(false)
  const [editing, setEditing] = useState(false)
  const [at, setAt] = useState<string>()
  const [inner, setInner] = useState(false)
  const { data: look, dataUpdatedAt } = useLiveIo(device.id, device.updated_at, live)
  const waited = useWaited(dataUpdatedAt, live)
  const names = useMemo(() => {
    const pins = model?.pins.flatMap((r) => r.pins) ?? []
    return new Map(pins.flatMap((p) => (p.address ? [[p.address, p.name] as const] : [])))
  }, [model])
  const lamps = useMemo(() => (model?.io.length ? frontLamps(model) : undefined), [model])

  if (needsAddresses(look?.error)) {
    return (
      <Empty title={t('pins_which')}>
        <p className="text-ink-2">{t(engineer ? 'pins_which_text' : 'pins_which_ask')}</p>
        {engineer && <AddressForm device={device} />}
      </Empty>
    )
  }
  if (!look?.live) {
    return look?.error ? (
      <div className="flex max-w-xl flex-col gap-6">
        <ErrorNote error={look.error} />
        {engineer && <AddressForm device={device} />}
      </div>
    ) : (
      <Loading className="px-0 sm:px-0" />
    )
  }

  const { report, read_at } = look.live
  const stale = !!look.error || isOld(read_at, waited, status)
  // The program does not drive the outputs, and the inputs may be old.
  const stopped = lampsFrom(status).stop
  const clock = new Date(read_at).toLocaleTimeString(locale)
  // A board reports lines as well that end at one of its own chips.
  const hidden = names.size > 0 ? report.points.filter((p) => !names.has(p.address)) : []
  const front = model && lamps && frontOf(report.points, model, lamps, device.options.io)
  const list = groups(
    hidden.length && !inner
      ? report.points.filter((p) => names.has(p.address))
      : directed(report.points, model, device.options.io),
  )
  return (
    <div className="flex flex-col gap-8">
      <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
        <p className="flex items-center gap-2.5 font-medium">
          <span
            key={live && !stale ? read_at : 'still'}
            aria-hidden="true"
            className={cx('size-2.5 rounded-full', live && !stale ? 'fresh bg-ink' : 'ring-1 ring-ink-3 ring-inset')}
          />
          {/* Without the clock, which would be read out at every answer. */}
          <span role="status">{t(stale ? 'pins_old' : live ? 'pins_live' : 'pins_paused')}</span>
          <span className="font-normal text-ink-3 tabular-nums">{t('pins_read_at', { t: clock })}</span>
        </p>
        <span className="ml-auto flex flex-wrap items-center gap-x-5 gap-y-2">
          <Tick checked={only} onChange={(e) => setOnly(e.target.checked)} label={t('pins_only_changed')} />
          {engineer && !editing && names.size === 0 && (
            <Button variant="quiet" onClick={() => setEditing(true)}>
              {t('pins_addresses')}
            </Button>
          )}
          <Button onClick={() => setLive(!live)}>
            {live ? <Pause size={15} /> : <Play size={15} />}
            {t(live ? 'pins_pause' : 'pins_resume')}
          </Button>
        </span>
      </div>
      {editing && <AddressForm device={device} onDone={() => setEditing(false)} />}
      {!!look.error && <ErrorNote error={look.error} />}
      {stopped && (
        <p className="flex max-w-prose gap-2.5 rounded-xl bg-warn-soft px-4 py-3">
          <Mark c="warning" className="mt-0.5" />
          {t('pins_stop')}
        </p>
      )}
      {model && names.size > 0 && (
        <LiveBoard
          model={model}
          status={status}
          points={report.points}
          stale={stale}
          paused={!live}
          at={at}
          onAt={setAt}
        />
      )}
      {model && front && (
        <LiveFront
          model={model}
          status={status}
          points={report.points}
          front={front}
          stale={stale}
          paused={!live}
          at={at}
          onAt={setAt}
        />
      )}
      <div className={cx('grid items-start gap-x-14 gap-y-12', list.length > 1 && 'lg:grid-cols-2')}>
        {list.map((g) => (
          <section key={g.direction} className="min-w-0">
            <Heading actions={<span className="text-[13px] text-ink-3">{t('pins_span', { n: SPAN / 60_000 })}</span>}>
              {t(`pins_${g.direction}`)}
            </Heading>
            <Rows
              points={g.points}
              past={look.past}
              now={read_at + EVERY}
              stale={stale}
              dark={stale || stopped}
              only={only}
              nameOf={(a) => (names.get(a) === a ? undefined : names.get(a))}
              at={at}
              onAt={setAt}
              drawn={names.size > 0 || !!front}
            />
          </section>
        ))}
      </div>
      {hidden.length > 0 && (
        <Button variant="quiet" className="self-start" aria-expanded={inner} onClick={() => setInner(!inner)}>
          {t(inner ? 'pins_inner_hide' : 'pins_inner', { n: hidden.length })}
        </Button>
      )}
      <p className="max-w-prose text-[13px] text-ink-2">
        {t(`pins_source_${report.source}`)} {t('pins_safety')}
      </p>
    </div>
  )
}
