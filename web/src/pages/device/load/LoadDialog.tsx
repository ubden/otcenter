import { useEffect, useRef, useState } from 'react'
import { api } from '../../../api/client'
import { useIsMine, useLook } from '../../../api/load'
import { queryClient, useCan, useJobs, useLibrary, useOrder, useVersions } from '../../../api/queries'
import type { Device, Job, LoadInput, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Loading, Modal } from '../../../ui/base'
import { Phase, Problem } from '../cards/Steps'
import { BoardStage } from './BoardStage'
import { Check, NO_ANSWERS } from './Check'
import { endedTitle, Outcome } from './Outcome'
import { stepOf, workOf } from './state'
import { Underway } from './Underway'

/** Brings a stored program into the board. The server checks every answer that is given here again. */
export function LoadDialog({
  device,
  version,
  job: begun,
  onClose,
}: {
  device: Device
  version: Version
  /** A load that goes on already. */
  job?: Job
  onClose: () => void
}) {
  const { t } = useI18n()
  const entry = useLibrary().byId.get(device.model_id)
  const form = useRef<HTMLFormElement>(null)
  const [answers, setAnswers] = useState(NO_ANSWERS)
  const [tried, setTried] = useState(false)
  const [followed, setFollowed] = useState(begun)
  const line = useRef<AbortController>(undefined)
  /** Whoever closes the dialog while the server is still looking at the board has not agreed. */
  useEffect(() => () => line.current?.abort(), [])
  const { start, job: ordered } = useOrder((input: LoadInput) => {
    line.current = new AbortController()
    return api<Job>('POST', `/devices/${device.id}/load`, input, line.current.signal)
  })
  const known = useJobs().data?.find((j) => j.id === followed?.id) ?? followed
  const job = ordered ?? known
  const phase = !job ? 'check' : job.finished_at ? 'end' : 'work'

  // A person decides about what the board says now, not about what it said when the page was opened.
  const [since, setSince] = useState(Date.now)
  const looked = useLook(device.id, version.id, { on: phase === 'check', watch: true })
  const look = looked.dataUpdatedAt >= since ? looked.data : undefined
  const work = job && workOf(job)
  // As soon as a load goes on, "before" is what the board ran when it began.
  const versions = useVersions(device.id).data
  const oldId = work ? versions?.find((v) => v.number === work.before)?.id : looked.data?.running?.version
  const engineer = useCan('engineer')
  const old = useLook(device.id, oldId, { on: engineer }).data?.program
  const mine = useIsMine(job)

  const missing = { safety: !answers.safety, final: !look?.can_return && !answers.final }
  const again = () => {
    start.reset()
    setFollowed(undefined)
    // The answers were about a board that has been through a load since then.
    setAnswers(NO_ANSWERS)
    setTried(false)
    setSince(Date.now())
  }
  const send = () => {
    setTried(true)
    if (missing.safety || missing.final || answers.name.trim() !== device.name) {
      requestAnimationFrame(() => {
        const wrong = form.current?.querySelector<HTMLElement>('[aria-invalid=true]')
        wrong?.focus()
        // What is wrong stands below the field.
        wrong?.parentElement?.scrollIntoView({ block: 'nearest' })
      })
      return
    }
    start.mutate(
      { version: version.id, device_name: answers.name, safety: answers.safety, no_return: answers.final },
      // The reason is one that a new look shows as well.
      { onError: () => queryClient.invalidateQueries({ queryKey: ['load', device.id] }) },
    )
  }

  const title = !job
    ? t('load_q', { n: version.number })
    : t(phase === 'end' ? endedTitle(job) : `load_step_${stepOf(job)}`)
  const named = (p: { project: string; version: string } | null | undefined) =>
    p ? [p.project, p.version].filter(Boolean).join(' ') : ''
  return (
    <Modal
      title={title}
      onClose={onClose}
      aside={
        <BoardStage
          entry={entry}
          device={device.name}
          old={{ number: work ? work.before : looked.data?.running?.number, name: named(old) }}
          next={{ number: version.number, name: work?.program || named(looked.data?.program) }}
          job={job}
          seen={!!look?.board}
        />
      }
      footer={
        <>
          {phase === 'check' && (
            <>
              <Button onClick={onClose}>{t('cancel')}</Button>
              {look?.doubts.length === 0 && (
                <Button variant="primary" type="submit" form="load-board" busy={start.isPending}>
                  {t(start.isPending ? 'load_sending' : 'load_send')}
                </Button>
              )}
            </>
          )}
          {phase === 'work' && job && (
            // Nothing goes on by itself while the board waits for a decision.
            <Button onClick={onClose}>
              {t(stepOf(job) !== 'ready' ? 'card_background' : mine ? 'load_later' : 'close')}
            </Button>
          )}
          {phase === 'end' && work?.end !== 'done' && (
            <Button onClick={again}>{t(work?.end === 'unknown' ? 'load_look' : 'load_again')}</Button>
          )}
          {phase === 'end' && (
            <Button variant="primary" onClick={onClose}>
              {t('close')}
            </Button>
          )}
        </>
      }
    >
      <Phase name={phase} title={title}>
        {phase === 'check' &&
          (look ? (
            <form
              ref={form}
              id="load-board"
              noValidate
              className="flex flex-col gap-6"
              onSubmit={(e) => {
                e.preventDefault()
                send()
              }}
            >
              <Check
                look={look}
                old={old}
                number={version.number}
                device={device.name}
                answers={answers}
                onAnswer={(change) => setAnswers((was) => ({ ...was, ...change }))}
                tried={tried}
              />
              <Problem error={start.error} />
            </form>
          ) : looked.error ? (
            <ErrorNote error={looked.error} onRetry={() => looked.refetch()} />
          ) : (
            <Loading className="px-0 py-2 sm:px-0" />
          ))}
        {phase === 'work' && job && <Underway job={job} />}
        {phase === 'end' && job && <Outcome job={job} />}
      </Phase>
    </Modal>
  )
}
