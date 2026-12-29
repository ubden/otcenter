import { ImagePlus, LayoutGrid, Library } from 'lucide-react'
import { type ReactNode, useRef } from 'react'
import { Link } from 'react-router'
import { useCan } from '../../api/queries'
import { useI18n } from '../../i18n'
import { PLAN_TYPES } from './PlanTool'

/** An empty plan, drawn as the ground plan it will be: each room is one way to begin. */
export function Invitation({
  area,
  waiting,
  onArrange,
  onPlanFile,
  onLibrary,
}: {
  area: string
  /** Devices of this area without a place. */
  waiting: number
  onArrange: () => void
  onPlanFile: (f: File) => void
  onLibrary: () => void
}) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const file = useRef<HTMLInputElement>(null)
  return (
    <div className="pointer-events-none absolute inset-0 grid place-items-center overflow-y-auto px-4 pt-32 pb-24 md:pt-20">
      <div className="look-in w-full max-w-3xl">
        <h2 className="text-center text-2xl font-[620] tracking-[-0.02em] [font-stretch:112%]">
          {t('layout_empty_h')}
        </h2>
        {engineer ? (
          <div className="house relative mt-7 grid md:grid-cols-[1.25fr_1fr]">
            <Room
              icon={<ImagePlus size={20} strokeWidth={1.7} />}
              title={t('plan_upload')}
              text={t('plan_drop')}
              onClick={() => file.current?.click()}
            />
            {waiting ? (
              <Room
                icon={<LayoutGrid size={20} strokeWidth={1.7} />}
                title={t(waiting === 1 ? 'layout_arrange_one' : 'layout_arrange', { n: waiting })}
                text={t('layout_arrange_p')}
                onClick={onArrange}
              />
            ) : (
              <Room
                icon={<Library size={20} strokeWidth={1.7} />}
                title={t('layout_first')}
                text={t('layout_first_p')}
                onClick={onLibrary}
              />
            )}
            <input
              ref={file}
              type="file"
              accept={PLAN_TYPES}
              className="hidden"
              onChange={(e) => {
                const f = e.target.files?.[0]
                if (f) onPlanFile(f)
                e.target.value = ''
              }}
            />
          </div>
        ) : (
          <p className="pointer-events-auto mt-2 text-center text-ink-2">
            {t('layout_empty_viewer')}{' '}
            <Link
              to={`/fabrika?bolum=${area}&gorunum=bolumler`}
              className="font-medium text-ink underline underline-offset-3"
            >
              {t('layout_as_sections')}
            </Link>
          </p>
        )}
      </div>
    </div>
  )
}

function Room({ icon, title, text, onClick }: { icon: ReactNode; title: string; text: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="room group pointer-events-auto relative flex min-h-56 flex-col items-start justify-end p-6 text-left transition-colors hover:bg-ink/4 max-md:min-h-40"
    >
      <span className="mb-auto text-ink-3 transition-transform duration-300 group-hover:-translate-y-1 group-hover:text-ink">
        {icon}
      </span>
      <span className="mt-6 text-lg font-semibold">{title}</span>
      <span className="mt-0.5 text-ink-2">{text}</span>
    </button>
  )
}
