import { useEffect, useRef, useState } from 'react'
import { usePrefs } from '../../prefs'
import { cx, still } from '../ui'
import { useWords, type Words } from '../words'
import { Art, piece, Section, useRoom, useSeen } from './parts'

type Id = keyof Words['iot']['names']
const DEVICES: { id: Id; model: string }[] = [
  { id: 'esp', model: 'espressif.esp32.devkitc-v4' },
  { id: 'contact', model: 'aqara.sensor.mccgq11lm' },
  { id: 'climate', model: 'aqara.sensor.wsdcgq11lm' },
  { id: 'shelly', model: 'shelly.pro.4pm' },
  { id: 'pi', model: 'raspberry-pi.pi-5.pi-5' },
  { id: 'nodered', model: 'openjs.node-red.runtime' },
]
/** The first three speak over the broker, the others to OTCenter itself. */
const BROKER: Id[] = ['esp', 'contact', 'climate']
/** Without room for all beside each other, the last two stand below. */
const FIRST_ROW = 4
const inFirstRow = (id: Id) => DEVICES.findIndex((d) => d.id === id) < FIRST_ROW

interface Heard {
  n: number
  id: Id
  at: string
  /** Where it was read, as the protocol names it. */
  from: string
  raw: string
  says: string
}

/** What a device sends, in the form in which OTCenter really reads it, and the sentence made of it. */
function message(id: Id, n: number, w: Words['iot']): Pick<Heard, 'from' | 'raw' | 'says'> {
  const odd = n % 2 === 1
  const degrees = 24 + ((n * 7) % 9) / 10
  const topic = (name: string) =>
    name.toLocaleLowerCase('tr').replaceAll(' ', '-').replaceAll('ş', 's').replaceAll('ı', 'i')
  switch (id) {
    case 'esp':
      return {
        from: `otc/v1/${topic(w.names.esp)}/pins`,
        raw: `{"v":1,"seq":${418 + n},"full":false,"pins":[{"a":"GPIO4","d":"in","v":${Number(odd)}}]}`,
        says: w.says.bottles(1287 + n),
      }
    case 'contact':
      return {
        from: `zigbee2mqtt/${w.names.contact}`,
        raw: `{"battery":97,"contact":${!odd},"linkquality":132}`,
        says: odd ? w.says.open : w.says.closed,
      }
    case 'climate':
      return {
        from: `zigbee2mqtt/${w.names.climate}`,
        raw: `{"battery":88,"humidity":41,"temperature":${degrees}}`,
        says: w.says.climate(degrees),
      }
    case 'shelly':
      return {
        from: 'POST /rpc Shelly.GetStatus',
        raw: `{"switch:0":{"output":${odd},"apower":${odd ? 36.2 : 0}}}`,
        says: odd ? w.says.lightOn : w.says.lightOff,
      }
    case 'pi':
      return {
        from: '/sys/class/thermal/thermal_zone0/temp',
        raw: `${47600 + ((n * 7) % 9) * 90}`,
        says: w.says.pi(48),
      }
    case 'nodered':
      return { from: 'GET /flows/state', raw: '{"state":"start"}', says: w.says.nodered }
  }
}

const SHOWN = 5
const EVERY = 3400

/** Every small device on one bench, and what OTCenter hears from them. */
export function IotScene() {
  const w = useWords().iot
  const lang = usePrefs((s) => s.lang)
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  const seen = useSeen(box, '-20% 0px')
  const [heard, setHeard] = useState<{ n: number; id: Id; at: number }[]>(() =>
    (['shelly', 'nodered', 'contact', 'climate', 'esp'] as Id[]).map((id, i, all) => ({
      n: i - all.length,
      id,
      at: Date.now() - (all.length - i) * 4000,
    })),
  )
  // Until somebody presses one, the devices speak in turn.
  const [taken, setTaken] = useState(false)
  const turn = useRef(0)
  const send = (id: Id) =>
    setHeard((old) => [...old.slice(1 - SHOWN), { n: (old.at(-1)?.n ?? 0) + 1, id, at: Date.now() }])
  useEffect(() => {
    if (!seen || taken || still()) return
    const timer = setInterval(() => {
      if (!document.hidden) send(DEVICES[turn.current++ % DEVICES.length]!.id)
    }, EVERY)
    return () => clearInterval(timer)
  }, [seen, taken])

  const last = heard.at(-1)!
  const wide = room >= 860
  const scale = wide ? Math.min(room * 0.00172, 2.6) : room / 278
  const device = ({ id, model }: (typeof DEVICES)[number]) => (
    <button
      key={id}
      type="button"
      aria-label={w.send(w.names[id])}
      onClick={() => {
        setTaken(true)
        send(id)
      }}
      className="group flex min-w-0 flex-col items-center rounded-xl"
    >
      <span className="site-bench flex w-full flex-1 items-end justify-center">
        <span className="site-stands">
          <Art model={piece(model).model} scale={scale} />
        </span>
      </span>
      <span
        className={cx(
          'flex flex-col items-center px-1 pt-3 text-center',
          // The words of a row take the same room, so that its devices stand on one bench.
          wide ? 'h-19 max-xl:h-22' : inFirstRow(id) ? 'h-12 sm:h-17' : 'pb-1',
        )}
      >
        <span className="leading-tight font-semibold underline-offset-4 group-hover:underline max-sm:text-[13px]">
          {w.names[id]}
        </span>
        <span className="mt-0.5 text-[13px] leading-tight text-ink-3 max-sm:hidden">{w.kinds[id]}</span>
      </span>
      <Way
        label={w.ways[id]}
        short={BROKER.includes(id)}
        beat={last.id === id && last.n > 0 ? last.n : 0}
        hidden={!wide}
      />
    </button>
  )
  return (
    <Section title={w.title} lead={w.lead} className="bg-panel">
      <div ref={box} className="mt-14 sm:mt-20">
        {room > 0 && (
          <>
            {wide ? (
              <div className="site-lines relative">
                {DEVICES.map(device)}
                <span aria-hidden="true" className="site-broker">
                  <span>{w.broker}</span>
                </span>
              </div>
            ) : (
              <div className="flex flex-col gap-y-8">
                <div className="grid grid-cols-[1fr_1fr_1fr_1.3fr]">{DEVICES.slice(0, FIRST_ROW).map(device)}</div>
                <div className="grid grid-cols-[1fr_1.55fr] pb-8">{DEVICES.slice(FIRST_ROW).map(device)}</div>
              </div>
            )}
            <div data-theme="dark" className="rounded-2xl bg-[oklch(0.2_0.018_236)] px-4 py-4 text-ink sm:px-6 sm:py-5">
              <h3 className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1 border-b border-line pb-3">
                <span className="text-[17px] font-semibold">{w.last}</span>
                <span className="text-sm font-normal text-ink-2">{w.hint}</span>
              </h3>
              <ol aria-live={taken ? 'polite' : 'off'} className="flex h-[300px] flex-col overflow-hidden sm:h-[215px]">
                {[...heard].reverse().map(({ n, id, at }, i) => {
                  const m = message(id, n + SHOWN, w)
                  return (
                    <li
                      key={n}
                      className={cx(
                        'site-heard grid shrink-0 gap-x-6 border-b border-line/60 py-2.5 sm:grid-cols-[84px_minmax(0,1fr)_minmax(0,1.75fr)] sm:items-baseline',
                        n > 0 && !i && 'site-line',
                      )}
                    >
                      <time className="font-mono text-[13px] text-ink-3 tabular-nums max-sm:hidden">
                        {new Date(at).toLocaleTimeString(lang === 'tr' ? 'tr-TR' : 'en-GB')}
                      </time>
                      <span className="font-medium">{m.says}</span>
                      <span className="truncate font-mono text-[12.5px] text-ink-3">
                        <span className="text-ink-2">{m.from}</span> {m.raw}
                      </span>
                    </li>
                  )
                })}
              </ol>
            </div>
          </>
        )}
      </div>
    </Section>
  )
}

/** The line from a device to where it is heard; a new message runs along it. */
function Way({ label, beat, hidden, short }: { label: string; beat: number; hidden: boolean; short: boolean }) {
  if (hidden)
    return (
      <span className="mt-1 font-mono text-[11px] text-ink-3 max-sm:text-[10.5px] max-sm:tracking-[-0.045em]">
        {label}
      </span>
    )
  return (
    <span aria-hidden="true" className="site-way" data-short={short}>
      <span className="site-way-name">{label}</span>
      {beat > 0 && <i key={beat} />}
    </span>
  )
}
