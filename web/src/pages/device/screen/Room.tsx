import { ArrowLeft } from 'lucide-react'
import { type ReactNode, useEffect, useRef } from 'react'
import { useAreas, useDevices } from '../../../api/queries'
import { useI18n } from '../../../i18n'
import { StageSurface } from '../../../ui/stage'
import { useToasts } from '../../../ui/Toasts'

/** The whole window as a dark stage for one panel, over everything else of the program. */
export function Room({
  device,
  note,
  bare,
  busy,
  onBack,
  children,
  over,
}: {
  device: string
  /** Stands beside the name instead of the place of the device. */
  note?: ReactNode
  /** Leaves every pixel to the picture. */
  bare?: boolean
  /** Somebody works on the machine: news of other devices wait. */
  busy?: boolean
  onBack: () => void
  children: ReactNode
  /** Lies above the stage without taking room. */
  over?: ReactNode
}) {
  const { t } = useI18n()
  const d = useDevices().data?.find((x) => x.id === device)
  const area = useAreas().data?.find((a) => a.id === d?.area_id)
  useEffect(() => {
    useToasts.setState({ place: bare || busy ? 'later' : 'strip' })
    return () => useToasts.setState({ place: 'page' })
  }, [bare, busy])
  const room = useRef<HTMLDivElement>(null)
  // What lies behind the stage is out of reach for the keyboard too. Messages stay above it.
  useEffect(() => {
    const page = room.current?.closest('main')
    const behind = [...(page?.parentElement?.children ?? [])].filter((x) => x !== page && !x.matches('.toasts, dialog'))
    for (const x of behind) x.setAttribute('inert', '')
    return () => {
      for (const x of behind) x.removeAttribute('inert')
    }
  }, [])
  return (
    <div ref={room} className="screen-room fixed inset-0 z-40">
      <StageSurface className="h-full">
        <div className="relative z-2 flex h-full flex-col">
          {!bare && (
            <header className="flex items-center gap-3 px-3 pt-3 pb-1 sm:px-5">
              <button
                type="button"
                onClick={onBack}
                title={t('screen_back')}
                aria-label={t('screen_back')}
                className="grid size-10 shrink-0 place-items-center rounded-full bg-ink/8 transition-colors hover:bg-ink/16"
              >
                <ArrowLeft size={18} />
              </button>
              <div className="min-w-0 leading-tight">
                <h1 className="truncate text-base font-semibold">{d?.name}</h1>
                <p className="truncate text-[13px] text-ink-2">
                  {note ?? [area?.name, d?.asset_tag].filter(Boolean).join(' · ')}
                </p>
              </div>
            </header>
          )}
          {children}
        </div>
        {over}
      </StageSurface>
    </div>
  )
}
