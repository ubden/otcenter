import { X } from 'lucide-react'
import { useEffect, useMemo, useRef, useState } from 'react'
import type { Entry } from '../../../api/queries'
import { faceSize, frontParts } from '../../../drawings'
import { useI18n } from '../../../i18n'
import { useTechnical } from '../../../technical/load'
import { technicalOf } from '../../../technical/resolve'
import { FACES, type Face } from '../../../technical/types'
import { cx, IconButton, Loading, Segmented, Tabs } from '../../../ui/base'
import { Failed } from '../../../ui/Failed'
import { StageSurface } from '../../../ui/stage'
import { Stepper } from '../Stepper'
import { Canvas, type Chosen, LAMP } from './Canvas'
import { DeviceSheet, FaultsSheet, ValuesSheet } from './Sheets'
import { SocketDetails, SocketList } from './Sockets'

type Sheet = 'sockets' | 'values' | 'faults' | 'device'

/** The device as large as the page, with everything that can be plugged into it. */
export function Inspector({
  entry,
  face,
  place,
  moving,
  onFace,
  onStep,
  onClose,
}: {
  entry: Entry
  face: Face
  /** Its place within the family, such as "3 / 8". */
  place: string
  /** It is arriving from the library page. */
  moving: boolean
  onFace: (face: Face) => void
  onStep?: (by: number) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const { model, vendor, family } = entry
  const { data, error, refetch } = useTechnical(vendor.id)
  const technical = useMemo(
    () => data && technicalOf(model, data.files, data.standard, frontParts(model)),
    [data, model],
  )
  const [sheet, setSheet] = useState<Sheet>('sockets')
  const [chosen, setChosen] = useState<Chosen>()
  const [lamp, setLamp] = useState<string>()
  const [wantedType, setWantedType] = useState<string>()

  // The next model has other sockets.
  const [last, setLast] = useState(model.id)
  if (last !== model.id) {
    setLast(model.id)
    setChosen(undefined)
    setLamp(undefined)
  }

  const room = useRef<HTMLElement>(null)
  useEffect(() => room.current?.focus({ preventScroll: true }), [])
  const close = useRef(onClose)
  close.current = onClose
  useEffect(() => {
    const leave = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('dialog[open]')) close.current()
    }
    addEventListener('keydown', leave)
    return () => removeEventListener('keydown', leave)
  }, [])

  // Some models are sold in several types, for mains or 24 V for instance: one type is shown at a time.
  const types = useMemo(() => [...new Set(technical?.connections.flatMap((c) => c.type ?? []))], [technical])
  const type = types.find((x) => x === wantedType) ?? types[0]
  const connections = useMemo(
    () => (technical?.connections ?? []).filter((c) => !c.type || c.type === type),
    [technical, type],
  )
  const connection = connections.find((c) => c.id === chosen?.id)
  const choose = (c: Chosen | undefined) => {
    if (c?.id.startsWith(LAMP)) {
      setLamp(c.id.slice(LAMP.length))
      setChosen(undefined)
      return setSheet('faults')
    }
    setChosen(c)
    if (!c) return
    setSheet('sockets')
    const to = connections.find((x) => x.id === c.id)?.face
    if (to && to !== face) onFace(to)
  }
  const lamps = useMemo(() => [...new Set(technical?.faults.flatMap((f) => (f.lamp ? [f.lamp] : [])))], [technical])
  const count = (f: Face) => connections.filter((c) => c.face === f).length

  // A new choice is read from its beginning.
  const panel = useRef<HTMLDivElement>(null)
  useEffect(() => {
    panel.current?.scrollTo({ top: 0 })
  }, [chosen?.id, sheet, model.id])

  /** Stands for a device of any maker, so no document tells about it. */
  const generic = vendor.id === 'generic'
  const side = face !== 'front'
  const remarks = [
    side && t('face_schematic'),
    faceSize(model, face).guessed && t('face_guessed'),
    technical && !count(face) && t(technical.documented ? 'face_none' : generic ? 'insp_generic' : 'face_not_known'),
  ].filter(Boolean)
  return (
    <section
      ref={room}
      tabIndex={-1}
      className="look-room flex h-full min-h-[520px] flex-col outline-none lg:flex-row"
      aria-label={t('insp_title', { model: model.name })}
    >
      <StageSurface className="flex min-h-0 min-w-0 flex-1 flex-col max-lg:basis-[52%]">
        <header className="relative z-3 flex flex-wrap items-start justify-between gap-x-6 gap-y-3 px-5 pt-5 sm:px-7">
          <div className="min-w-0 max-sm:max-w-[calc(100%-9.5rem)]">
            <p className="truncate text-[13px] text-ink-2">
              {vendor.name} · {family.name}
            </p>
            <h1 className="truncate text-xl leading-snug font-semibold tracking-tight">{model.name}</h1>
          </div>
          <span className="-mr-2 flex shrink-0 items-center">
            <Stepper place={place} onStep={onStep} />
            <IconButton label={t('insp_close')} className="ml-1" onClick={onClose}>
              <X size={18} />
            </IconButton>
          </span>
          <div className="-mx-1 w-full overflow-x-auto px-1 pb-1 [scrollbar-width:none]">
            <Segmented
              label={t('insp_faces')}
              value={face}
              onChange={(f) => {
                setChosen(undefined)
                onFace(f)
              }}
              options={FACES.map((f) => ({
                value: f,
                label: (
                  <span className="whitespace-nowrap">
                    {t(`face_${f}`)}
                    {count(f) > 0 && <span className="ml-1.5 text-ink-3 tabular-nums">{count(f)}</span>}
                  </span>
                ),
              }))}
            />
          </div>
        </header>
        <div
          className="relative z-2 min-h-0 flex-1"
          style={moving ? { viewTransitionName: 'library-model' } : undefined}
        >
          <Canvas
            key={`${model.id} ${face}`}
            model={model}
            face={face}
            list={connections}
            lamps={face === 'front' ? lamps : NONE}
            chosen={chosen}
            onChoose={choose}
          />
          {remarks.length > 0 && (
            <p className="pointer-events-none absolute bottom-4 left-5 z-10 max-w-[min(46ch,calc(100%-9.5rem))] text-[13px] leading-snug text-ink-2 sm:left-7">
              {remarks.join(' ')}
            </p>
          )}
        </div>
      </StageSurface>
      <aside className="flex min-h-0 flex-col border-line bg-panel max-lg:basis-[48%] max-lg:border-t lg:w-[400px] lg:shrink-0 lg:border-l xl:w-[440px]">
        <div className="shrink-0 border-b border-line px-2.5">
          <Tabs
            value={sheet}
            onChange={setSheet}
            tabs={[
              { value: 'sockets', label: t('insp_tab_sockets') },
              { value: 'values', label: t('insp_tab_values') },
              { value: 'faults', label: t('insp_tab_faults') },
              { value: 'device', label: t('insp_tab_device') },
            ]}
          />
        </div>
        <div ref={panel} role="tabpanel" className={cx('min-h-0 flex-1 overflow-y-auto px-5 py-5')}>
          {error ? (
            <Failed error={error} onRetry={() => refetch()} />
          ) : !technical ? (
            <Loading />
          ) : sheet === 'values' ? (
            <ValuesSheet entry={entry} technical={technical} generic={generic} />
          ) : sheet === 'faults' ? (
            <FaultsSheet key={model.id} technical={technical} generic={generic} lamp={lamp} onLamp={setLamp} />
          ) : sheet === 'device' ? (
            <DeviceSheet entry={entry} technical={technical} />
          ) : connection ? (
            <SocketDetails
              connection={connection}
              technical={technical}
              contact={chosen?.contact}
              onContact={(contact) => setChosen({ id: connection.id, contact })}
              onBack={() => setChosen(undefined)}
            />
          ) : (
            <>
              {type && (
                <div className="mb-5">
                  <p className="mb-1.5 text-[13px] text-ink-2">{t('insp_type')}</p>
                  <Segmented
                    label={t('insp_type')}
                    value={type}
                    onChange={setWantedType}
                    options={types.map((x) => ({ value: x, label: x }))}
                  />
                </div>
              )}
              <SocketList technical={{ ...technical, connections }} generic={generic} onChoose={choose} />
            </>
          )}
        </div>
      </aside>
    </section>
  )
}

const NONE: string[] = []
