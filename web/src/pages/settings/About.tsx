import { useQuery } from '@tanstack/react-query'
import { Download, FileText } from 'lucide-react'
import { type ReactNode, useMemo, useState } from 'react'
import { api, apiFile } from '../../api/client'
import { useAppState } from '../../api/queries'
import type { About as Built } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { Button, buttonLook, CopyButton, ErrorNote, Heading, Loading, Modal } from '../../ui/base'
import { DISPLAY, StageSurface } from '../../ui/stage'
import { blocksOf } from './lists'
import { dayOf, MAKER, sourceOf } from './maker'
import { External } from './parts'
import { UpdatePanel } from './Update'

const useAbout = () =>
  useQuery({ queryKey: ['about'], queryFn: () => api<Built>('GET', '/about'), staleTime: Number.POSITIVE_INFINITY })

export function About() {
  const about = useAbout()
  const source = sourceOf(about.data?.repository)
  return (
    <div className="flex max-w-4xl flex-col gap-10">
      <Sign built={about.data?.built} />
      {/* The place of the updates: directly below the version, above everything that never changes. */}
      <UpdatePanel repository={about.data?.repository} />
      <div className="@container">
        <div className="grid gap-x-12 gap-y-10 @3xl:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
          <Maker source={source} />
          <Licence about={about.data} error={about.error} onRetry={() => about.refetch()} />
        </div>
      </div>
    </div>
  )
}

/** OTCenter itself on the rail, where otherwise its devices hang. */
function Sign({ built }: { built: string | null | undefined }) {
  const { t, locale } = useI18n()
  const version = useAppState().data?.version ?? ''
  const day = dayOf(built, locale)
  return (
    <StageSurface morph={false} className="rounded-2xl">
      <div className="relative z-2 flex flex-wrap items-center gap-x-9 gap-y-6 px-6 py-9 sm:px-10 sm:py-12">
        <span aria-hidden="true" className="relative grid shrink-0 place-items-center">
          <span className="din-rail absolute -right-4 -left-10 h-4" />
          <img
            src={`${import.meta.env.BASE_URL}icon.svg`}
            alt=""
            width={104}
            height={104}
            draggable={false}
            className="look-device relative"
          />
        </span>
        <div className="min-w-0">
          <p className={DISPLAY}>OTCenter</p>
          <p className="mt-1.5 text-lg font-medium tabular-nums">{t('now_version', { version })}</p>
          {day && <p className="text-[13px] text-ink-2">{t('about_built', { when: day })}</p>}
        </div>
      </div>
    </StageSurface>
  )
}

function Maker({ source }: { source: string | undefined }) {
  const { t } = useI18n()
  return (
    <section>
      <Heading>{t('about_maker')}</Heading>
      <p className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">{MAKER.name}</p>
      <dl className="mt-4 divide-y divide-line border-y border-line">
        <Line name="about_site">
          <External to={MAKER.site} className="min-h-8">
            {MAKER.shown}
          </External>
        </Line>
        <Line name="about_mail">
          <a
            href={`mailto:${MAKER.mail}`}
            className="inline-flex min-h-8 items-center font-medium text-accent [overflow-wrap:anywhere] hover:underline"
          >
            {MAKER.mail}
          </a>
          <CopyButton text={MAKER.mail} />
        </Line>
        {source && (
          <Line name="about_source">
            <External to={source} className="min-h-8">
              {source.replace('https://', '')}
            </External>
          </Line>
        )}
      </dl>
    </section>
  )
}

const Line = ({ name, children }: { name: Key; children: ReactNode }) => (
  <div className="py-3">
    <dt className="text-[13px] text-ink-3">{useI18n().t(name)}</dt>
    <dd className="mt-0.5 flex min-h-8 flex-wrap items-center justify-between gap-x-3 gap-y-1">{children}</dd>
  </div>
)

function Licence({ about, error, onRetry }: { about: Built | undefined; error: unknown; onRetry: () => void }) {
  const { t } = useI18n()
  const [open, setOpen] = useState<{ which: 'agpl' | 'third-party'; title: Key }>()
  return (
    <section>
      <Heading>{t('about_licence')}</Heading>
      <p className="font-medium">AGPL-3.0-or-later</p>
      <p className="mt-1 max-w-prose text-ink-2">{t('about_licence_p')}</p>
      <div className="mt-4 flex flex-wrap gap-2">
        <Button onClick={() => setOpen({ which: 'agpl', title: 'about_licence_full' })}>
          <FileText size={16} />
          {t('about_licence_full')}
        </Button>
        {about?.third_party && (
          <>
            <Button onClick={() => setOpen({ which: 'third-party', title: 'about_licence_parts' })}>
              <FileText size={16} />
              {t('about_licence_parts')}
            </Button>
            {/* A page made by others is never shown inside OTCenter; it goes to the downloads. */}
            <a href="/api/v1/about/licences/rust" download className={buttonLook()}>
              <Download size={16} />
              {t('about_licence_rust')}
            </a>
          </>
        )}
      </div>
      {about && !about.third_party && (
        <p className="mt-3 max-w-prose text-[13px] text-ink-3">{t('about_licence_missing')}</p>
      )}
      {!about && error ? (
        <div className="mt-4">
          <ErrorNote error={error} onRetry={onRetry} />
        </div>
      ) : null}
      <h3 className="mt-7 font-semibold">{t('about_marks_h')}</h3>
      <p className="mt-1 max-w-prose text-ink-2">{t('about_marks')}</p>
      {open && <LicenceText {...open} onClose={() => setOpen(undefined)} />}
    </section>
  )
}

function LicenceText({ which, title, onClose }: { which: string; title: Key; onClose: () => void }) {
  const { t } = useI18n()
  const { data, error, refetch } = useQuery({
    queryKey: ['licence', which],
    queryFn: async () => (await apiFile(`/about/licences/${which}`)).text(),
    staleTime: Number.POSITIVE_INFINITY,
  })
  const blocks = useMemo(() => blocksOf(data ?? '', 120), [data])
  return (
    <Modal title={t(title)} wide onClose={onClose} footer={<Button onClick={onClose}>{t('close')}</Button>}>
      {data === undefined ? (
        error ? (
          <ErrorNote error={error} onRetry={() => refetch()} />
        ) : (
          <Loading className="px-0 sm:px-0" />
        )
      ) : (
        <div lang="en" className="font-mono text-[12.5px] leading-relaxed">
          {blocks.map((block, i) => (
            // Some thousand lines: only those in sight are laid out.
            <pre
              key={i}
              className="font-[inherit] whitespace-pre-wrap [contain-intrinsic-size:auto_2400px] [content-visibility:auto] [overflow-wrap:anywhere]"
            >
              {block}
            </pre>
          ))}
        </div>
      )}
    </Modal>
  )
}
