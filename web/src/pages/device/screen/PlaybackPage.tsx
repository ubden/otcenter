import { Frame, Pause, Play, RotateCw } from 'lucide-react'
import { type KeyboardEvent, useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react'
import { useNavigate, useParams } from 'react-router'
import { useCan, useDevices, useLibrary, useScreen } from '../../../api/queries'
import { useI18n } from '../../../i18n'
import { cx, Segmented } from '../../../ui/base'
import { clock } from '../../../ui/clock'
import { Mark } from '../../../ui/device'
import { STAGE_ACTION, STAGE_PRIMARY } from '../../../ui/stage'
import { hasDisplay, PanelStage } from './PanelStage'
import type { Player, PlayerState } from './player'
import { Room } from './Room'
import { changes, type Piece } from './recording'

const SPEEDS = [1, 2, 4, 8]
/** Milliseconds that an arrow key goes. */
const STEP = 5000
const BARS = 160

const NOTHING: PlayerState = {
  phase: 'loading',
  complete: false,
  shortened: false,
  at: 0,
  end: 0,
  playing: true,
  speed: 1,
  size: undefined,
}
const none = () => () => {}

/** Shows what a session showed. A recording holds the picture only, never what was typed. */
export function PlaybackPage() {
  const { id = '', session = '' } = useParams()
  const { t, when } = useI18n()
  const go = useNavigate()
  const device = useDevices().data?.find((d) => d.id === id)
  const entry = useLibrary().byId.get(device?.model_id ?? '')
  const screen = useScreen(id)
  const past = screen.data?.sessions.find((s) => s.id === session)
  const allowed = useCan('engineer')
  const box = useRef<HTMLDivElement>(null)
  const [player, setPlayer] = useState<Player>()
  const [round, setRound] = useState(0)
  const [bare, setBare] = useState(() => innerWidth < 640)
  const state = useSyncExternalStore(player?.subscribe ?? none, player?.snapshot ?? (() => NOTHING))
  const length = past?.ended_at ? past.ended_at - past.started_at : undefined
  // The length of the session has to be known first, but the list may not reach back that far.
  const ready = allowed && screen.isFetched

  // `round` only asks for the recording once more.
  useEffect(() => {
    if (!ready) return
    let over = false
    let made: Player | undefined
    import('./player').then(({ Player }) => {
      if (over || !box.current) return
      made = new Player(box.current, session, length)
      setPlayer(made)
    })
    return () => {
      over = true
      made?.close()
      setPlayer(undefined)
    }
  }, [ready, session, length, round])

  const back = () => go(`/cihaz/${id}?sekme=screen`, { viewTransition: true })
  const keys = (e: globalThis.KeyboardEvent) => {
    if (!player || e.ctrlKey || e.altKey || e.metaKey) return
    const free = !(e.target instanceof HTMLElement && e.target.closest('button, a, input, select'))
    if (e.key === ' ' && free) player.toggle()
    else if (e.key === 'ArrowLeft' && free) player.seek(player.state.at - STEP)
    else if (e.key === 'ArrowRight' && free) player.seek(player.state.at + STEP)
    else if (e.key === 'Home' && free) player.seek(0)
    else if (e.key === 'End' && free) player.seek(player.state.end)
    else return
    e.preventDefault()
  }
  const latest = useRef(keys)
  latest.current = keys
  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => latest.current(e)
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [])

  const failed = state.phase === 'failed'
  const over = state.complete && !state.playing && state.at >= state.end
  return (
    <Room
      device={id}
      onBack={back}
      note={
        past
          ? [t('screen_recording_of', { name: past.user }), when(past.started_at), past.reason && `“${past.reason}”`]
              .filter(Boolean)
              .join(' · ')
          : t('screen_playback')
      }
    >
      <div className="flex min-h-0 flex-1 px-3 py-2 sm:px-5">
        <PanelStage model={entry?.model} name={`device-${id}`} bare={bare} picture={box} size={state.size}>
          {(!allowed || failed || state.phase === 'loading') && (
            <div role="status" className="absolute inset-0 grid place-content-center justify-items-center gap-3 p-4">
              {allowed && !failed ? (
                <span>{t('loading')}</span>
              ) : (
                <>
                  <Mark c="warning" size={20} />
                  <p className="text-center font-medium text-balance">
                    {t(allowed ? 'screen_playback_failed' : 'screen_playback_forbidden')}
                  </p>
                  {allowed && (
                    <button type="button" className={STAGE_PRIMARY} onClick={() => setRound(round + 1)}>
                      <RotateCw size={15} />
                      {t('retry')}
                    </button>
                  )}
                </>
              )}
            </div>
          )}
        </PanelStage>
      </div>
      {player && !failed && (
        <footer className="mx-auto w-full max-w-5xl px-3 pt-1 pb-4 sm:px-5">
          <div className="flex items-center gap-3 sm:gap-5">
            <button
              type="button"
              // biome-ignore lint/a11y/noAutofocus: the page has one purpose, and space should work at once
              autoFocus
              aria-label={t(state.playing ? 'screen_pause' : over ? 'screen_play_again' : 'screen_play')}
              title={t(state.playing ? 'screen_pause' : over ? 'screen_play_again' : 'screen_play')}
              onClick={() => player.toggle()}
              className="grid size-12 shrink-0 place-items-center rounded-full bg-ink text-panel transition-transform active:scale-95"
            >
              {state.playing ? (
                <Pause size={20} className="fill-current" />
              ) : over ? (
                <RotateCw size={19} />
              ) : (
                <Play size={20} className="translate-x-px fill-current" />
              )}
            </button>
            <TimeLine player={player} state={state} />
          </div>
          <div className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2">
            <Segmented
              label={t('screen_speed')}
              value={String(state.speed)}
              onChange={(s) => player.setSpeed(Number(s))}
              options={SPEEDS.map((s) => ({ value: String(s), label: `${s}×` }))}
            />
            {hasDisplay(entry?.model) && (
              <button type="button" className={cx(STAGE_ACTION, 'h-9')} onClick={() => setBare(!bare)}>
                <Frame size={16} />
                {t(bare ? 'screen_with_panel' : 'screen_only_picture')}
              </button>
            )}
            <p className="min-w-0 flex-1 basis-80 text-[13px] text-ink-3">
              {t('screen_playback_p')} {state.shortened && t('screen_playback_cut')}
            </p>
          </div>
        </footer>
      )}
    </Room>
  )
}

/** The course of the recording: high bars where much of the picture changed. */
function TimeLine({ player, state }: { player: Player; state: PlayerState }) {
  const { t } = useI18n()
  const track = useRef<HTMLDivElement>(null)
  const { at, end, complete } = state
  const share = end ? Math.min(1, at / end) : 0
  const seek = (x: number) => {
    const r = track.current?.getBoundingClientRect()
    if (r) player.seek(((x - r.left) / r.width) * end)
  }
  const onKey = (e: KeyboardEvent) => {
    const to = { ArrowLeft: at - STEP, ArrowDown: at - STEP, ArrowRight: at + STEP, ArrowUp: at + STEP }[e.key]
    if (to === undefined) return
    e.preventDefault()
    // The page listens to the same keys.
    e.stopPropagation()
    player.seek(to)
  }
  return (
    <div className="min-w-0 flex-1">
      <div
        ref={track}
        role="slider"
        tabIndex={0}
        aria-label={t('screen_place')}
        aria-valuemin={0}
        aria-valuemax={Math.round(end / 1000)}
        aria-valuenow={Math.round(at / 1000)}
        aria-valuetext={`${clock(at)} / ${clock(end)}`}
        onKeyDown={onKey}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId)
          seek(e.clientX)
        }}
        onPointerMove={(e) => e.currentTarget.hasPointerCapture(e.pointerId) && seek(e.clientX)}
        className="relative h-12 cursor-pointer touch-none rounded-lg"
      >
        {complete && <Bars pieces={player.pieces} end={end} share={share} />}
        <span className="absolute inset-x-0 bottom-0 h-0.5 rounded-full bg-ink/20">
          <span className="block h-full rounded-full bg-ink" style={{ width: `${share * 100}%` }} />
        </span>
        <span
          className="absolute -top-1 -bottom-1 w-0.5 -translate-x-1/2 rounded-full bg-ink"
          style={{ left: `${share * 100}%` }}
        >
          <span className="absolute -bottom-1 left-1/2 size-3 -translate-x-1/2 rounded-full bg-ink" />
        </span>
      </div>
      <p className="mt-2 flex justify-between text-[13px] text-ink-2 tabular-nums">
        <span>{clock(at)}</span>
        <span>{complete ? clock(end) : t('screen_playback_loading')}</span>
      </p>
    </div>
  )
}

function Bars({ pieces, end, share }: { pieces: Piece[]; end: number; share: number }) {
  const bars = useMemo(() => changes(pieces, end, BARS), [pieces, end])
  return (
    <svg
      viewBox={`0 0 ${BARS} 100`}
      preserveAspectRatio="none"
      aria-hidden="true"
      className="absolute inset-x-0 top-0 bottom-1.5 size-full h-[calc(100%-6px)]"
    >
      {bars.map((x, i) => (
        <rect
          key={i}
          x={i + 0.18}
          width={0.64}
          y={100 - Math.max(3, x * 88)}
          height={Math.max(3, x * 88)}
          className={(i + 0.5) / BARS <= share ? 'fill-ink/85' : 'fill-ink/28'}
        />
      ))}
    </svg>
  )
}
