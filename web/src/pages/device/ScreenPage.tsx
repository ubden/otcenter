import { Hand } from 'lucide-react'
import { type RefObject, useCallback, useRef, useState } from 'react'
import { useNavigate, useParams, useSearchParams } from 'react-router'
import { useAppState, useCan, useDevices, useLibrary, useScreen, useScreenPolicy } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { useSeconds } from '../../ui/clock'
import { ControlBar } from './screen/ControlBar'
import { hasDisplay, PanelStage } from './screen/PanelStage'
import { ReasonForm } from './screen/ReasonForm'
import { Room } from './screen/Room'
import { VNC_PORT } from './screen/SettingsForm'
import { StillPicture } from './screen/StillPicture'
import { Trouble } from './screen/Trouble'
import { usePicture } from './screen/usePicture'

export { PlaybackPage } from './screen/PlaybackPage'

/** A control room for one panel. Watching is the default, control an act of its own. */
export function ScreenPage() {
  const { id = '' } = useParams()
  const { t } = useI18n()
  const go = useNavigate()
  const [params, setParams] = useSearchParams()
  const device = useDevices().data?.find((d) => d.id === id)
  const entry = useLibrary().byId.get(device?.model_id ?? '')
  const settings = useScreen(id).data
  const me = useAppState().data?.user?.username
  const operator = useCan('operator')
  const wants = params.get('kontrol') === '1' && operator
  const [reason, setReason] = useState('')
  const [round, setRound] = useState(0)
  // A drawn panel leaves too little of a phone to its display.
  const [bare, setBare] = useState(() => innerWidth < 640)
  const control = wants && !!reason
  const box = useRef<HTMLDivElement>(null)
  const { rfb, phase, size, still, traffic, touched } = usePicture(
    box,
    id,
    { control, reason: control ? reason : '' },
    round,
  )
  const open = phase.at === 'open'
  const framed = hasDisplay(entry?.model)

  const back = () => go(`/cihaz/${id}?sekme=screen`, { viewTransition: true })
  const setControl = (on: boolean) => {
    if (!on) setReason('')
    setParams(on ? { kontrol: '1' } : {}, { replace: true })
  }
  const save = useCallback(() => {
    rfb.current?.toBlob((picture) => {
      if (!picture) return
      const a = document.createElement('a')
      a.href = URL.createObjectURL(picture)
      a.download = `${device?.name ?? 'ekran'} ${new Date().toLocaleString('sv').replaceAll(':', '.')}.png`
      a.click()
      setTimeout(() => URL.revokeObjectURL(a.href), 10_000)
    })
  }, [device?.name, rfb])

  /** Everybody at the panel except this session. */
  const others = (settings?.seats ?? []).filter((s) => s.active)
  const mine = others.findIndex((s) => s.user === me && s.control === control)
  if (mine >= 0) others.splice(mine, 1)

  const quiet = bare && open
  return (
    <>
      <Room
        device={id}
        bare={quiet}
        busy={control && open}
        onBack={back}
        over={control && open && <span aria-hidden="true" className="control-light" />}
      >
        {control && open && <Plate touched={touched} reason={reason} onRelease={() => setControl(false)} />}
        <div
          className={cx('flex min-h-0 flex-1 gap-4 px-3 py-2 max-lg:flex-col sm:px-5', quiet && control && 'sm:pt-14')}
        >
          <PanelStage
            model={entry?.model}
            name={`device-${id}`}
            bare={bare && (open || !framed)}
            picture={box}
            size={size}
            marked={control && open}
            own={control && entry?.family.class === 'ipc'}
          >
            {still && !open && <StillPicture still={still} dated={phase.at !== 'connecting'} />}
            {phase.at === 'connecting' && (
              <div role="status" className="absolute inset-0 grid place-content-center text-center">
                <span className="rounded-2xl bg-panel/90 px-6 pt-3.5 pb-4 font-medium">
                  {t(control ? 'screen_taking' : 'screen_connecting')}
                  <span className="mx-auto mt-3 block h-0.5 w-28 overflow-hidden rounded-full bg-ink/20">
                    <span className="reaching block h-full w-1/3 rounded-full bg-ink" />
                  </span>
                </span>
              </div>
            )}
          </PanelStage>
          {(phase.at === 'waiting' || phase.at === 'failed' || phase.at === 'denied' || phase.at === 'closed') && (
            <aside
              aria-live="polite"
              className="flex min-h-0 overflow-y-auto px-2 py-4 max-lg:flex-[1.4] sm:px-4 lg:w-[27rem] lg:shrink-0"
            >
              <div className="w-full max-w-xl lg:my-auto">
                <Trouble
                  phase={phase}
                  control={control}
                  host={settings?.settings.host || device?.host || ''}
                  port={settings?.settings.port ?? VNC_PORT}
                  model={entry?.model}
                  access={entry?.family.screen}
                  memory={id}
                  onAgain={() => setRound(round + 1)}
                  onWatch={() => (control ? setControl(false) : setRound(round + 1))}
                  onSettings={back}
                />
              </div>
            </aside>
          )}
        </div>
        {/* Keeps its height, so that the picture does not jump when a session begins or ends. */}
        <footer
          className={cx(
            'relative z-20 flex h-16 shrink-0 items-end justify-center px-3 pb-2.5',
            !open && 'max-lg:hidden',
          )}
        >
          {open && (
            <ControlBar
              rfb={rfb}
              traffic={traffic}
              since={phase.since}
              recorded={phase.recorded}
              control={control}
              mayControl={operator}
              computer={entry?.family.class === 'ipc'}
              others={others.map((s) => s.user)}
              bare={bare}
              framed={framed}
              onBare={setBare}
              onControl={setControl}
              onSave={save}
              onEnd={back}
            />
          )}
        </footer>
      </Room>
      {wants && !reason && <ReasonForm onClose={() => setControl(false)} onDone={setReason} />}
    </>
  )
}

/** The warning begins this long before the server takes control back. */
const NOTICE = 60_000

/** Says for as long as it lasts that touches are real, and is the shortest way out. */
function Plate({ touched, reason, onRelease }: { touched: RefObject<number>; reason: string; onRelease: () => void }) {
  const { t } = useI18n()
  const idle = (useScreenPolicy().data?.idle_minutes ?? 0) * 60_000
  const [left, setLeft] = useState(Infinity)
  useSeconds(() => setLeft(idle ? touched.current + idle - Date.now() : Infinity))
  return (
    <div className="z-20 mx-auto flex max-w-[calc(100%-1.5rem)] items-center gap-x-4 rounded-b-2xl bg-warn py-2 pr-2 pl-5 text-panel sm:absolute sm:top-0 sm:left-1/2 sm:-translate-x-1/2">
      <Hand size={18} aria-hidden="true" className="shrink-0" />
      <p role="status" className="min-w-0 leading-snug">
        <span className="font-semibold">{t('screen_plate')}</span>{' '}
        <span className="max-sm:hidden">
          {left < NOTICE ? t('screen_plate_idle', { n: Math.max(0, Math.ceil(left / 1000)) }) : reason}
        </span>
      </p>
      <button
        type="button"
        onClick={onRelease}
        title="Ctrl+Alt+Home"
        className="h-8 shrink-0 rounded-full bg-panel px-3.5 text-[13px] font-medium text-ink transition-colors hover:bg-raised"
      >
        {t('screen_release')}
      </button>
    </div>
  )
}
