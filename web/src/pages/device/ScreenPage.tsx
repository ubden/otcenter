import type RFB from '@novnc/novnc'
import { Camera, Circle, Hand, Keyboard, Maximize, Monitor, RotateCw, X } from 'lucide-react'
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react'
import { useNavigate, useParams, useSearchParams } from 'react-router'
import { useCan, useDevices, useLibrary } from '../../api/queries'
import type { ScreenCheck, ScreenMessage, ScreenSeat } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { Button, cx, Field, Input, Modal, Select } from '../../ui/base'
import { Finding, Guide } from './ScreenTab'

type Phase =
  | { at: 'connecting' }
  | { at: 'waiting'; seats: ScreenSeat[] }
  | { at: 'open'; recorded: boolean }
  | { at: 'failed'; check: ScreenCheck }
  | { at: 'denied'; code: string }
  | { at: 'closed'; code: number }

/** Reasons the server gives when it closes a session. */
const CLOSED: Record<number, Key> = {
  4001: 'sc_panel',
  4002: 'sc_idle',
  4003: 'sc_stopped',
  4004: 'sc_signed_out',
  4005: 'sc_misuse',
}

const socketUrl = (path: string) => `${location.origin.replace(/^http/, 'ws')}/api/v1${path}`

/**
 * Shows what arrives over a WebSocket. With `ask` the server first answers in words and
 * then sends the picture over the same connection; a recording starts at once.
 */
function usePicture(path: string, ask: { control: boolean; reason: string } | null, round: number) {
  const box = useRef<HTMLDivElement>(null)
  const rfb = useRef<RFB>(undefined)
  const [phase, setPhase] = useState<Phase>({ at: 'connecting' })
  const { control, reason } = ask ?? { control: false, reason: '' }
  const live = !!ask
  // `round` only asks for a new connection.
  useEffect(() => {
    let over = false
    let socket: WebSocket | undefined
    setPhase({ at: 'connecting' })
    import('@novnc/novnc').then(({ default: Screen }) => {
      const target = box.current
      if (over || !target) return
      const ws = new WebSocket(socketUrl(path))
      socket = ws
      // The picture may be on its way before noVNC gets to say this itself.
      ws.binaryType = 'arraybuffer'
      ws.addEventListener('close', (e) => {
        if (!over) setPhase((p) => (p.at === 'failed' || p.at === 'denied' ? p : { at: 'closed', code: e.code }))
      })
      const show = (recorded: boolean) => {
        const screen = new Screen(target, ws, { shared: true })
        screen.viewOnly = !control
        screen.scaleViewport = true
        screen.background = 'transparent'
        rfb.current = screen
        screen.addEventListener('connect', () => {
          setPhase({ at: 'open', recorded })
          if (control) screen.focus()
        })
      }
      if (!live) return show(false)
      ws.onopen = () => ws.send(JSON.stringify({ control, reason }))
      ws.onmessage = (e) => {
        const m = JSON.parse(e.data) as ScreenMessage
        if (m.type === 'open') show(m.recorded)
        else if (m.type === 'waiting') setPhase({ at: 'waiting', seats: m.seats })
        else if (m.type === 'connecting') setPhase({ at: 'connecting' })
        else if (m.type === 'failed') setPhase({ at: 'failed', check: m.check })
        else setPhase({ at: 'denied', code: m.code })
      }
    })
    return () => {
      over = true
      if (rfb.current) rfb.current.disconnect()
      else socket?.close()
      rfb.current = undefined
    }
  }, [path, live, control, reason, round])
  return { box, rfb, phase }
}

/** The frame around a picture: a bar above it and whatever has to be said instead of it. */
function Frame({
  title,
  state,
  tools,
  notice,
  onClose,
  box,
  dimmed,
}: {
  title: string
  state: ReactNode
  tools: ReactNode
  notice: ReactNode
  onClose: () => void
  box: React.RefObject<HTMLDivElement | null>
  dimmed: boolean
}) {
  const { t } = useI18n()
  return (
    <div className="fixed inset-0 z-40 flex flex-col bg-bg">
      <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line bg-panel px-3 py-2">
        <h1 className="font-semibold">{title}</h1>
        {state}
        <div className="ml-auto flex flex-wrap items-center gap-1.5">
          {tools}
          <Button variant="quiet" onClick={onClose}>
            <X size={16} />
            {t('close')}
          </Button>
        </div>
      </header>
      <div className="relative min-h-0 flex-1">
        <div ref={box} className={cx('absolute inset-3', dimmed && 'invisible')} />
        {notice && (
          <div className="absolute inset-0 grid place-items-center overflow-y-auto p-5" aria-live="polite">
            {notice}
          </div>
        )}
      </div>
    </div>
  )
}

export function ScreenPage() {
  const { id = '' } = useParams()
  const { t, has } = useI18n()
  const go = useNavigate()
  const [params, setParams] = useSearchParams()
  const device = useDevices().data?.find((d) => d.id === id)
  const entry = useLibrary().byId.get(device?.model_id ?? '')
  const operator = useCan('operator')
  const wants = params.get('kontrol') === '1' && operator
  const [reason, setReason] = useState('')
  const [round, setRound] = useState(0)
  const control = wants && !!reason
  const { box, rfb, phase } = usePicture(
    `/devices/${id}/screen/live`,
    { control, reason: control ? reason : '' },
    round,
  )
  const open = phase.at === 'open'

  const back = () => go(`/cihaz/${id}?sekme=screen`)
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

  const again = (
    <Button variant="primary" onClick={() => setRound(round + 1)}>
      <RotateCw size={15} />
      {t('screen_again')}
    </Button>
  )
  const access = entry?.family.screen
  let notice: ReactNode = null
  if (phase.at === 'connecting') notice = <p className="text-ink-2">{t('screen_connecting')}</p>
  if (phase.at === 'waiting') {
    const others = phase.seats.filter((s) => s.active)
    notice = (
      <div className="max-w-md text-center">
        <p className="font-semibold">{t('screen_waiting')}</p>
        <p className="mt-1 text-ink-2">
          {t(control && others.some((s) => s.control) ? 'screen_waiting_control' : 'screen_waiting_p', {
            names: others.map((s) => s.user).join(', '),
          })}
        </p>
      </div>
    )
  }
  if (phase.at === 'failed') {
    notice = (
      <div className="flex w-full max-w-2xl flex-col gap-5 rounded-lg border border-line bg-panel p-5">
        <Finding check={phase.check} />
        <div className="flex gap-2">
          {again}
          <Button onClick={back}>{t('screen_to_settings')}</Button>
        </div>
        {access && ['off', 'blocked', 'refused', 'encrypted'].includes(phase.check.finding) && (
          <div className="border-t border-line pt-4">
            <p className="mb-3 font-semibold">{t('screen_guide')}</p>
            <Guide access={access} />
          </div>
        )}
      </div>
    )
  }
  if (phase.at === 'denied' || phase.at === 'closed') {
    const code = phase.at === 'denied' ? `sd_${phase.code}` : (CLOSED[phase.code] ?? 'sc_lost')
    notice = (
      <div className="flex max-w-md flex-col items-center gap-3 text-center">
        <p className="font-semibold">{t(has(code) ? code : 'sc_lost')}</p>
        {again}
      </div>
    )
  }

  return (
    <>
      <Frame
        title={device?.name ?? ''}
        onClose={back}
        box={box}
        dimmed={!open}
        notice={notice}
        state={
          open && (
            <span className="flex items-center gap-3 text-[13px]">
              <span className={cx('flex items-center gap-1.5', control ? 'font-medium text-warn' : 'text-ink-2')}>
                {control ? <Hand size={15} /> : <Monitor size={15} />}
                {t(control ? 'screen_controls' : 'screen_watches')}
              </span>
              {phase.recorded && (
                <span className="flex items-center gap-1.5 text-ink-2">
                  <Circle size={9} className="fill-fault text-fault" />
                  {t('screen_recorded')}
                </span>
              )}
            </span>
          )
        }
        tools={
          <>
            {operator &&
              (control ? (
                <Button onClick={() => setControl(false)}>{t('screen_release')}</Button>
              ) : (
                <Button variant="primary" onClick={() => setControl(true)}>
                  <Hand size={15} />
                  {t('screen_control')}
                </Button>
              ))}
            {open && control && entry?.family.class === 'ipc' && (
              <Button variant="quiet" onClick={() => rfb.current?.sendCtrlAltDel()}>
                <Keyboard size={16} />
                Ctrl+Alt+Del
              </Button>
            )}
            {open && (
              <Button variant="quiet" onClick={save} title={t('screen_save')}>
                <Camera size={16} />
                {t('screen_save')}
              </Button>
            )}
            <Button
              variant="quiet"
              title={t('screen_full')}
              aria-label={t('screen_full')}
              onClick={() =>
                document.fullscreenElement
                  ? document.exitFullscreen()
                  : document.documentElement.requestFullscreen().catch(() => {})
              }
            >
              <Maximize size={16} />
            </Button>
          </>
        }
      />
      {wants && !reason && <ReasonForm onClose={() => setControl(false)} onDone={setReason} />}
    </>
  )
}

/** Nobody touches a machine from a distance without saying why. */
function ReasonForm({ onClose, onDone }: { onClose: () => void; onDone: (reason: string) => void }) {
  const { t } = useI18n()
  const [reason, setReason] = useState('')
  return (
    <Modal
      title={t('screen_control')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="screen-reason" variant="primary" disabled={!reason.trim()}>
            {t('screen_take')}
          </Button>
        </>
      }
    >
      <form
        id="screen-reason"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          if (reason.trim()) onDone(reason.trim())
        }}
      >
        <p className="rounded-md bg-warn-soft px-3 py-2">{t('screen_control_warning')}</p>
        <Field label={t('screen_reason')} hint={t('screen_reason_hint')}>
          <Input value={reason} maxLength={300} required onChange={(e) => setReason(e.target.value)} />
        </Field>
      </form>
    </Modal>
  )
}

const SPEEDS = [1, 2, 4, 8]

/** Plays a recorded session. */
export function PlaybackPage() {
  const { id = '', session = '' } = useParams()
  const { t } = useI18n()
  const go = useNavigate()
  const device = useDevices().data?.find((d) => d.id === id)
  const [speed, setSpeed] = useState(1)
  const [round, setRound] = useState(0)
  const { box, phase } = usePicture(`/screens/${session}/replay?speed=${speed}`, null, round)
  const ended = phase.at === 'closed'
  return (
    <Frame
      title={device?.name ?? ''}
      onClose={() => go(`/cihaz/${id}?sekme=screen`)}
      box={box}
      dimmed={ended}
      state={<span className="text-[13px] text-ink-2">{t('screen_playback')}</span>}
      notice={
        phase.at === 'connecting' ? (
          <p className="text-ink-2">{t('loading')}</p>
        ) : ended ? (
          <div className="flex flex-col items-center gap-3 text-center">
            <p className="font-semibold">{t(phase.code === 4001 ? 'screen_playback_end' : 'screen_playback_failed')}</p>
            <Button variant="primary" onClick={() => setRound(round + 1)}>
              <RotateCw size={15} />
              {t('screen_play_again')}
            </Button>
          </div>
        ) : null
      }
      tools={
        <Select
          aria-label={t('screen_speed')}
          className="w-28"
          value={speed}
          onChange={(e) => setSpeed(Number(e.target.value))}
        >
          {SPEEDS.map((s) => (
            <option key={s} value={s}>
              {t('screen_speed_n', { n: s })}
            </option>
          ))}
        </Select>
      }
    />
  )
}
