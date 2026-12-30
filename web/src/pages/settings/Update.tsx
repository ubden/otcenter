import { useMutation, useQueryClient } from '@tanstack/react-query'
import { RotateCw } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { ApiError, api } from '../../api/client'
import { useAppState, useCan, useUpdate } from '../../api/queries'
import type { Update, UpdateFound, UpdateOrder } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote, Heading, Modal } from '../../ui/base'
import { Mark } from '../../ui/device'
import { fileSize } from '../device/history/words'
import { useMoments } from '../log/time'
import { dayOf, MAKER, releasesOf } from './maker'
import { External, Ready } from './parts'
import { endOf, isOdd, isWork, lookOf, notesOf, shareOf, WORK, type Work } from './release'
import { UpdateRules } from './UpdateRules'

/** Whether there is a newer version, and the way to it. Who may not ask for it sees only the version above. */
export function UpdatePanel({ repository }: { repository: string | null | undefined }) {
  return useCan('engineer') ? <Panel releases={releasesOf(repository)} /> : null
}

/** Every order is answered with the whole state, so nobody has to ask for it again. */
function useUpdateOrder<In>(path: string) {
  const client = useQueryClient()
  return useMutation({
    mutationFn: (body: In) => api<Update>('POST', path, body),
    onSuccess: (u) => client.setQueryData(['update'], u),
  })
}

/** The sentence for a word of the server about updates. */
function useSaid() {
  const { error } = useI18n()
  return (code: string | null) => (code ? error(new ApiError(0, code, '')) : '')
}

function Panel({ releases }: { releases: string | undefined }) {
  const { t } = useI18n()
  const update = useUpdate(true, true)
  const check = useUpdateOrder<void>('/update/check')
  const u = update.data
  const looks = check.isPending || u?.state === 'checking'
  const soon = check.error instanceof ApiError && check.error.code === 'update_too_soon'
  return (
    <section className="max-w-3xl">
      <Heading
        actions={
          u?.can_check &&
          !isWork(u.state) && (
            <Button small busy={looks} onClick={() => check.mutate()}>
              <RotateCw size={14} />
              {t(looks ? 'update_checking' : 'update_check')}
            </Button>
          )
        }
      >
        {t('update_h')}
      </Heading>
      <Ready query={update}>
        {(u) => (
          <div className="flex flex-col gap-7">
            {soon ? (
              <p role="status" className="text-[13px] text-ink-2">
                {t('err_update_too_soon')}
              </p>
            ) : (
              <ErrorNote error={check.error} />
            )}
            <Standing u={u} releases={releases} />
            <UpdateRules u={u} />
          </div>
        )}
      </Ready>
    </section>
  )
}

/** How it stands: one sentence, what belongs to it, and what can be done now. */
function Standing({ u, releases }: { u: Update; releases: string | undefined }) {
  const { t, locale } = useI18n()
  const { on } = useMoments()
  const said = useSaid()
  const admin = useCan('admin')
  const runs = useAppState().data?.version ?? ''
  const stop = useUpdateOrder<void>('/update/stop')
  const [asked, setAsked] = useState<UpdateFound>()
  const { found, last } = u
  const look = lookOf(u, runs, Date.now())
  const version = found?.version ?? ''
  const able = u.can_install === 'yes'
  const share = shareOf(u)

  // The button that was pressed goes with its own work. The keyboard then stays here.
  const box = useRef<HTMLDivElement>(null)
  const seen = useRef(look)
  useEffect(() => {
    if (seen.current === look) return
    seen.current = look
    if (document.activeElement === document.body) box.current?.focus({ preventScroll: true })
  }, [look])

  const titles = {
    downloading: () => t('update_downloading', { version }),
    waiting: () => t('update_waiting', { version }),
    installing: () => t('update_installing', { version }),
    found: () => t('update_found', { version }),
    updated: () => t('update_updated', { version: runs }),
    nowhere: () => t('update_nowhere'),
    never: () => t(u.failed ? 'update_never_failed' : 'update_never'),
    none: () => t('update_none'),
    current: () => t('update_current'),
    old: () => t('update_old'),
  }
  return (
    <div ref={box} tabIndex={-1} className="flex flex-col gap-4 outline-none">
      <div className="flex flex-wrap items-start justify-between gap-x-8 gap-y-3">
        <div className="min-w-0 flex-1 basis-72">
          <p
            role="status"
            className="text-[22px] leading-tight font-[620] tracking-[-0.018em] text-balance [font-stretch:110%]"
          >
            {titles[look]()}
          </p>
          <div className="mt-1.5 flex max-w-prose flex-col gap-1 text-ink-2">
            {look === 'found' && found && (
              <p className="tabular-nums">
                {[
                  dayOf(found.released, locale),
                  u.state === 'ready' ? t('update_ready') : fileSize(found.size, locale),
                  t('update_runs', { version: runs }),
                ]
                  .filter(Boolean)
                  .join(' · ')}
              </p>
            )}
            {look === 'updated' && last && (
              <p className="tabular-nums">{t('update_updated_p', { when: on(last.at, true), from: last.from })}</p>
            )}
            {look === 'nowhere' && <p>{t('err_update_no_repository')}</p>}
            {look === 'never' && !u.failed && <p>{t(u.checks ? 'update_never_p' : 'update_never_off')}</p>}
            {look === 'downloading' && u.total > 0 && (
              <p className="tabular-nums">
                {fileSize(u.done, locale)} / {fileSize(u.total, locale)} ·{' '}
                {share.toLocaleString(locale, { style: 'percent', maximumFractionDigits: 0 })}
              </p>
            )}
            {look === 'waiting' && (
              <>
                <p>{t('update_waiting_p')}</p>
                <ul className="list-disc pl-5">
                  {u.waits_for.map((what) => (
                    <li key={what}>{t(`update_w_${what}`)}</li>
                  ))}
                </ul>
              </>
            )}
            {look === 'installing' && <p>{t('update_installing_p')}</p>}
            {look === 'found' && admin && able && u.installs && endOf(u, runs) !== 'failed' && (
              <p>{t('update_says_installs', { at: u.install_at })}</p>
            )}
            {!isWork(u.state) && look !== 'nowhere' && <Looked u={u} />}
          </div>
        </div>
        {look === 'found' && admin && able && (
          <Button variant="primary" onClick={() => setAsked(found ?? undefined)}>
            {t('update_now')}
          </Button>
        )}
        {(look === 'downloading' || look === 'waiting') && admin && (
          <Button busy={stop.isPending} onClick={() => stop.mutate()}>
            {t('update_stop')}
          </Button>
        )}
      </div>
      {isWork(u.state) && <Steps at={u.state} share={share} />}
      <ErrorNote error={stop.error} />
      <End u={u} runs={runs} />
      {look === 'found' && found && (
        <>
          <News found={found} />
          {/* Who installs by hand reads how; everybody else reads who may press the button. */}
          {!able ? <p>{said(`update_${u.can_install}`)}</p> : !admin && <p>{t('update_admin')}</p>}
          <External to={found.page} className="min-h-8 self-start">
            {t('update_page')}
          </External>
        </>
      )}
      {!found && u.failed && !isOdd(u.failed.code) && releases && (
        <p className="max-w-prose text-ink-2">{t('update_offline')}</p>
      )}
      {!found && releases && !isWork(u.state) && (
        <External to={releases} className="min-h-8 self-start">
          {t('update_releases')}
        </External>
      )}
      {asked && <Ask found={asked} here={u.state === 'ready'} onClose={() => setAsked(undefined)} />}
    </div>
  )
}

/** When somebody looked last, and why the last look brought nothing. */
function Looked({ u: { checked_at, failed } }: { u: Update }) {
  const { t } = useI18n()
  const { on } = useMoments()
  const said = useSaid()
  return (
    <>
      {checked_at !== null && (
        <p className="tabular-nums">
          {t(failed ? 'update_checked_ok' : 'update_checked', { when: on(checked_at, true) })}
        </p>
      )}
      {failed && (
        <p className="flex items-start gap-2">
          {isOdd(failed.code) && <Mark c="warning" className="mt-[3px]" />}
          <span className="min-w-0">
            {t('update_failed_at', { when: on(failed.at, true), error: said(failed.code) })}
          </span>
        </p>
      )}
    </>
  )
}

/** The three parts of an installation on one line. The sentence above says the same in words. */
function Steps({ at, share }: { at: Work; share: number }) {
  const { t } = useI18n()
  const here = WORK.indexOf(at)
  return (
    <ol aria-hidden="true" className="grid grid-cols-3 gap-2">
      {WORK.map((step, i) => (
        <li
          key={step}
          className={cx('text-[13px]', i === here ? 'font-medium' : i < here ? 'text-ink-2' : 'text-ink-3')}
        >
          <span
            className={cx(
              'relative mb-2 block h-1.5 overflow-hidden rounded-full',
              i === here && step === 'waiting' ? 'dashed-line text-ink/40' : 'bg-ink/16',
            )}
          >
            {(i < here || step === 'downloading') && (
              <span
                className="absolute inset-0 origin-left bg-ink transition-transform duration-700"
                style={{ transform: `scaleX(${i < here ? 1 : share})` }}
              />
            )}
            {i === here && step === 'installing' && (
              <span className="reaching absolute inset-y-0 left-0 w-1/3 rounded-full bg-ink" />
            )}
          </span>
          {t(`update_s_${step}`)}
        </li>
      ))}
    </ol>
  )
}

/** How the last installation ended, when that was not as wanted. */
function End({ u, runs }: { u: Update; runs: string }) {
  const { t } = useI18n()
  const { on } = useMoments()
  const said = useSaid()
  const end = endOf(u, runs)
  if (!u.last || !end) return null
  const { from, to, at, code } = u.last
  const when = on(at, true)
  if (end === 'stopped') return <p className="text-ink-2">{t('update_end_stopped', { when })}</p>
  if (end === 'passing') return <p className="text-ink-2">{t('update_end_passing', { when, error: said(code) })}</p>
  return (
    <div className="flex gap-2.5 rounded-xl bg-warn-soft px-4 py-3">
      <Mark c="warning" className="mt-[3px]" />
      <div className="min-w-0">
        <p className="font-medium">{t('update_end_failed', { to, from })}</p>
        <p className="mt-0.5">{t('update_end_failed_p', { when, error: said(code) })}</p>
        <p className="mt-2">{t('update_end_failed_do', { mail: MAKER.mail })}</p>
      </div>
    </div>
  )
}

const SHOWN = 6

function News({ found }: { found: UpdateFound }) {
  const { t, lang: mine } = useI18n()
  const [all, setAll] = useState(false)
  const { lang, list } = notesOf(found.notes, mine)
  if (!list.length) return null
  const rest = all ? 0 : Math.max(0, list.length - SHOWN)
  return (
    <div>
      <h3 className="font-semibold">{t('update_notes')}</h3>
      <ul lang={lang} className="mt-1.5 flex max-w-prose list-disc flex-col gap-1 pl-5 marker:text-ink-3">
        {list.slice(0, list.length - rest).map((line, i) => (
          <li key={i} className="[overflow-wrap:anywhere]">
            {line}
          </li>
        ))}
      </ul>
      {rest > 0 && (
        <Button
          small
          variant="quiet"
          className="mt-2 -ml-2.5"
          onClick={(e) => {
            // The button goes, and the list below which it stood grows.
            e.currentTarget.closest<HTMLElement>('[tabindex="-1"]')?.focus({ preventScroll: true })
            setAll(true)
          }}
        >
          {t('update_notes_more', { n: rest })}
        </Button>
      )}
    </div>
  )
}

/** Says what will happen, in the order in which it happens. */
function Ask({ found, here, onClose }: { found: UpdateFound; here: boolean; onClose: () => void }) {
  const { t, locale } = useI18n()
  const install = useUpdateOrder<UpdateOrder>('/update/install')
  return (
    <Modal
      title={t('update_ask_h', { version: found.version })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button
            variant="primary"
            data-first
            busy={install.isPending}
            onClick={() => install.mutate({ version: found.version }, { onSuccess: onClose })}
          >
            {t('update_ask_go')}
          </Button>
        </>
      }
    >
      <ol className="flex list-decimal flex-col gap-2.5 pl-5 marker:text-ink-3 marker:tabular-nums">
        <li>{here ? t('update_ask_here') : t('update_ask_load', { size: fileSize(found.size, locale) })}</li>
        <li>{t('update_ask_wait')}</li>
        <li>{t('update_ask_off')}</li>
        <li>{t('update_ask_pages')}</li>
      </ol>
      <p className="mt-4 text-ink-2">{t('update_ask_back')}</p>
      {install.error ? (
        <div className="mt-4">
          <ErrorNote error={install.error} />
        </div>
      ) : null}
    </Modal>
  )
}
