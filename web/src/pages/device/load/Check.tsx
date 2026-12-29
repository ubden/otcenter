import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { ApiError } from '../../../api/client'
import { useCan } from '../../../api/queries'
import type { LoadDoubt, LoadLook, LoadProgram } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, Field, Input, Tick } from '../../../ui/base'
import { Mark } from '../../../ui/device'
import { Todo } from '../cards/Steps'
import { fileSize } from '../history/words'
import { chipName, revisionName, revisionsOf } from './state'

/** What the person has said so far. Only the server decides whether it is enough. */
export interface Answers {
  name: string
  safety: boolean
  final: boolean
}

export const NO_ANSWERS: Answers = { name: '', safety: false, final: false }

/** What happens, what is loaded in place of what, and the questions that only a person can answer. */
export function Check({
  look,
  old,
  number,
  device,
  answers,
  onAnswer,
  tried,
}: {
  look: LoadLook
  /** The program that runs now, read from the version that holds it. */
  old: LoadProgram | null | undefined
  number: number
  device: string
  answers: Answers
  onAnswer: (change: Partial<Answers>) => void
  /** What is missing is named only after somebody wanted to go on. */
  tried: boolean
}) {
  const { t } = useI18n()
  const { program, can_return } = look
  return (
    <>
      <Compared look={look} old={old} number={number} />
      {look.doubts.length > 0 ? (
        <div role="status" className="rounded-xl bg-warn-soft px-4 py-3.5">
          <p className="flex items-center gap-2.5 font-semibold">
            <Mark c="warning" size={16} />
            {t('load_blocked_version')}
          </p>
          <Doubts list={look.doubts} className="mt-1.5 pl-[26px]" />
        </div>
      ) : (
        <>
          {/* A program for an ESP8266 has no name of its own, only that of its file. */}
          {old && program && can_return && old.project !== program.project && (
            <Caution>{t('load_other_project', { a: old.project, b: program.project })}</Caution>
          )}
          <section>
            <h3 className="mb-3 font-semibold">{t('load_will')}</h3>
            <Todo steps={[t('load_will_1'), t('load_will_2'), t(can_return ? 'load_will_3' : 'load_will_3_final')]} />
          </section>
          {!can_return && (
            <Caution title={t('load_final')}>
              {t('load_final_p', { chip: chipName(program?.chip ?? '') })}
              <Answer
                label={t('load_final_yes')}
                missing={tried && !answers.final && t('card_tick_needed')}
                checked={answers.final}
                onChange={(final) => onAnswer({ final })}
              />
            </Caution>
          )}
          <section>
            <h3 className="font-semibold">{t('load_safe')}</h3>
            <p className="mt-1 max-w-prose text-ink-2">{t('load_safe_p')}</p>
            <Answer
              label={t('load_safety')}
              missing={tried && !answers.safety && t('err_load_safety_needed')}
              checked={answers.safety}
              onChange={(safety) => onAnswer({ safety })}
            />
          </section>
          <Field
            label={t('card_type_name', { name: device })}
            error={tried && answers.name.trim() !== device ? t('err_load_name_mismatch') : undefined}
          >
            <Input
              value={answers.name}
              autoComplete="off"
              spellCheck={false}
              onChange={(e) => onAnswer({ name: e.target.value })}
            />
          </Field>
        </>
      )}
    </>
  )
}

function Answer({
  label,
  missing,
  checked,
  onChange,
}: {
  label: string
  missing: string | false
  checked: boolean
  onChange: (on: boolean) => void
}) {
  return (
    <>
      <Tick
        className="mt-3 max-w-prose font-medium"
        label={label}
        checked={checked}
        aria-invalid={!!missing}
        onChange={(e) => onChange(e.target.checked)}
      />
      {missing && (
        <p role="alert" className="mt-1 pl-7 text-[13px] text-fault">
          {missing}
        </p>
      )}
    </>
  )
}

const Caution = ({ title, children }: { title?: string; children: ReactNode }) => (
  <div className="flex items-start gap-3 rounded-xl bg-warn-soft px-4 py-3.5">
    <Mark c="warning" size={18} className="mt-0.5" />
    <div className="min-w-0 max-w-prose flex-1">
      {title && <p className="mb-1 font-semibold">{title}</p>}
      {children}
    </div>
  </div>
)

/** The program in the board beside the one that would take its place. What differs stands out. */
function Compared({ look, old, number }: { look: LoadLook; old: LoadProgram | null | undefined; number: number }) {
  const { t, locale } = useI18n()
  const { program: next, board, running, can_return } = look
  const chip = (name: string, revision: string) => [chipName(name), revision].filter(Boolean).join(' ')
  /** The server decides whether the chip fits; the two are never written alike. */
  const chipRow = t('load_chip')
  type Row = [string, string | undefined, string | undefined]
  const named: Row[] = can_return
    ? [
        [t('load_project'), old?.project, next?.project],
        [t('load_version'), old?.version, next?.version],
      ]
    : [[t('load_file'), old?.project, next?.project]]
  const rows: Row[] = [
    [
      t('load_stored'),
      running?.number ? `v${running.number}` : board ? t('load_stored_none') : undefined,
      `v${number}`,
    ],
    ...named,
    [t('load_size'), old ? fileSize(old.size, locale) : undefined, next ? fileSize(next.size, locale) : undefined],
    [
      chipRow,
      board ? chip(board.chip, board.revision === null ? '' : revisionName(board.revision)) : undefined,
      next ? chip(next.chip, revisionsOf(next)) : undefined,
    ],
    [t('load_mark'), board?.elf.slice(0, 8), next?.elf.slice(0, 8)],
  ]
  return (
    <table className="w-full table-fixed border-collapse text-left">
      <thead>
        <tr className="align-bottom text-[13px]">
          <td className="w-[27%]" />
          <th scope="col" className="pr-3 pb-2 font-medium text-ink-2">
            {t('load_running')}
          </th>
          <th scope="col" className="pb-2 font-semibold">
            {t('load_next')}
          </th>
        </tr>
      </thead>
      <tbody className="divide-y divide-line border-y border-line">
        {rows.map(([name, a, b]) => (
          <tr key={name} className="align-top">
            <th scope="row" className="py-2 pr-3 font-normal text-ink-3">
              {name}
            </th>
            <td className="py-2 pr-3 break-words text-ink-2 tabular-nums">{a || '–'}</td>
            <td className={cx('py-2 break-words tabular-nums', a !== b && name !== chipRow && 'font-semibold')}>
              {b || '–'}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}

/** The way out of these is in the settings of the server. */
const NETWORK = ['load_network_off', 'load_network_down', 'load_no_address']

/** Reasons not to load, each with what to do about it. */
export function Doubts({ list, className }: { list: LoadDoubt[]; className?: string }) {
  const { t, error } = useI18n()
  const admin = useCan('admin')
  return (
    <ul className={cx('flex max-w-prose flex-col gap-1.5', className)}>
      {list.map((d) => (
        <li key={d.code} className="[overflow-wrap:anywhere]">
          {error(new ApiError(409, d.code, d.detail))}{' '}
          {admin && NETWORK.includes(d.code) && (
            <Link to="/ayarlar#ag" className="font-medium text-accent hover:underline">
              {t('load_to_network')}
            </Link>
          )}
        </li>
      ))}
    </ul>
  )
}
