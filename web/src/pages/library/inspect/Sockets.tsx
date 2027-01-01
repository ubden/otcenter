import { ArrowLeft, Cable, ChevronRight, Lightbulb, Network } from 'lucide-react'
import { type ReactNode, useEffect, useRef } from 'react'
import { knowsPlaces } from '../../../drawings'
import { type Key, useI18n } from '../../../i18n'
import { type Connection, type Contact, isPart, isRow, roleOf, type Technical } from '../../../technical/resolve'
import { FACES } from '../../../technical/types'
import { cx } from '../../../ui/base'
import { still } from '../../../ui/scroll'
import type { Chosen } from './Canvas'
import { useConnectionName, useKindName, useLabel } from './names'
import { Sources } from './Sources'
import { firstSentence } from './sentence'

/** Everything that can be connected, side by side of the device. */
export function SocketList({
  technical,
  generic,
  onChoose,
}: {
  technical: Technical
  generic: boolean
  onChoose: (c: Chosen) => void
}) {
  const { t, text } = useI18n()
  const kindOf = useKindName()
  const labelOf = useLabel()
  const { connections, documented } = technical
  if (documented && !connections.length) return <Note>{t('insp_no_sockets')}</Note>
  const groups = [...FACES, undefined].flatMap((face) => {
    const list = connections.filter((c) => c.face === face)
    return list.length ? [{ face, list }] : []
  })
  return (
    <>
      {!documented && (
        <Note>{t(generic ? 'insp_generic' : connections.length ? 'insp_undocumented' : 'insp_nothing')}</Note>
      )}
      {groups.map(({ face, list }) => (
        <section key={face ?? 'none'} className="mt-5 first:mt-0">
          <h3 className="mb-1.5 text-[13px] font-medium text-ink-3">
            {t(face ? `face_long_${face}` : 'face_unknown')}
          </h3>
          <ul className="-mx-2.5">
            {list.map((c) => {
              const kind = kindOf(c)
              const label = labelOf(c)
              const contacts = c.rows.flat().length
              // Tells sockets apart on which the maker prints no name.
              const says = c.label ? kind : c.purpose && firstSentence(text(c.purpose))
              return (
                <li key={c.id}>
                  <button
                    type="button"
                    onClick={() => onChoose({ id: c.id })}
                    className="group flex w-full items-center gap-3 rounded-xl px-2.5 py-2 text-left transition-colors hover:bg-raised"
                  >
                    <span className="min-w-0 flex-1">
                      <span className="block truncate font-medium">{label || kind}</span>
                      <span className="block truncate text-[13px] text-ink-2">
                        {[says !== (label || kind) && says, contacts > 0 && t('insp_contacts', { n: contacts })]
                          .filter(Boolean)
                          .join(' · ') || t(`socket_${c.socket}`)}
                      </span>
                    </span>
                    <ChevronRight
                      size={16}
                      className="shrink-0 text-ink-3 transition-transform group-hover:translate-x-0.5"
                    />
                  </button>
                </li>
              )
            })}
          </ul>
        </section>
      ))}
    </>
  )
}

/** One socket or strip: what it is for, how to connect it and what each contact carries. */
export function SocketDetails({
  connection: c,
  technical,
  contact,
  onContact,
  onBack,
}: {
  connection: Connection
  technical: Technical
  contact?: number
  onContact: (i: number | undefined) => void
  onBack: () => void
}) {
  const { t, text } = useI18n()
  const nameOf = useConnectionName()
  const contacts = c.rows.flat()
  const unknown = contacts.filter((x) => !x.known && !x.pin).length
  const marks: Key[] = [
    ...(c.covered ? (['insp_covered'] as const) : []),
    ...(c.optional ? (['insp_optional'] as const) : []),
    // Boards and what the front shows already stand where the drawing has them.
    ...(c.face && !c.placed && !isPart(c.at) && !isRow(c) ? (['insp_about_here'] as const) : []),
  ]
  let count = 0
  return (
    <article key={c.id} className="look-arrives">
      <button
        type="button"
        onClick={onBack}
        className="-ml-2 inline-flex h-8 items-center gap-1.5 rounded-lg px-2 text-[13px] text-ink-2 transition-colors hover:bg-raised hover:text-ink"
      >
        <ArrowLeft size={15} />
        {t('insp_all')}
      </button>
      <h2 className="mt-2 text-lg leading-snug font-semibold break-words">{nameOf(c)}</h2>
      <p className="mt-0.5 text-[13px] text-ink-2">
        {[
          t(`socket_${c.socket}`),
          t(c.face ? `face_long_${c.face}` : 'face_unknown'),
          contacts.length > 0 && t('insp_contacts', { n: contacts.length }),
        ]
          .filter(Boolean)
          .join(' · ')}
      </p>
      {marks.length > 0 && <p className="mt-1 text-[13px] text-ink-3">{marks.map((k) => t(k)).join(' ')}</p>}
      {c.purpose && <p className="mt-4 leading-relaxed">{text(c.purpose)}</p>}
      {c.level && (
        <p className="mt-3 rounded-xl bg-raised px-3.5 py-2.5 text-ink">
          <span className="block text-[13px] text-ink-2">{t('insp_level')}</span>
          {text(c.level)}
        </p>
      )}
      {(c.cable || c.is === 'ethernet') && (
        <dl className="mt-4 flex flex-col gap-3.5">
          {c.cable && (
            <Row icon={<Cable size={16} />} name={t('insp_cable')}>
              {text(c.cable)}
            </Row>
          )}
          {c.is === 'ethernet' && (
            <Row icon={<Network size={16} />} name={t('insp_switch')}>
              <SwitchAnswer c={c} technical={technical} />
            </Row>
          )}
        </dl>
      )}
      {contacts.length > 0 && (
        <section className="mt-6">
          <h3 className="font-semibold">{t(c.socket === 'terminals' ? 'insp_order_terminals' : 'insp_order')}</h3>
          <p className="mt-0.5 mb-2 text-[13px] text-ink-3">{t(orderOf(c))}</p>
          {c.rows.map((row, r) => (
            <div key={r}>
              {c.rows.length > 1 && (
                <p className="mt-3 mb-1 text-[13px] font-medium text-ink-2">{t('insp_row', { n: r + 1 })}</p>
              )}
              <ol className="divide-y divide-line border-y border-line">
                {row.map((x) => {
                  const i = count++
                  return (
                    <ContactRow
                      key={i}
                      contact={x}
                      open={contact === i}
                      onToggle={() => onContact(contact === i ? undefined : i)}
                    />
                  )
                })}
              </ol>
            </div>
          ))}
          {unknown > 0 && (
            <p className="mt-2 text-[13px] text-ink-3">
              {t(unknown === contacts.length ? 'insp_unknown_all' : 'insp_unknown_some', { n: unknown })}
            </p>
          )}
        </section>
      )}
      <Tips title={t('insp_tips')} list={[...c.tips, ...c.usualTips]} />
      <Sources maker={c.sources} standard={c.standard} />
    </article>
  )
}

/** How the list lies beside the drawing: a strip as it is seen, a socket by its numbers. */
function orderOf(c: Connection): Key {
  if (!knowsPlaces(c)) return 'insp_order_unseen'
  if (c.socket === 'terminals' || c.socket === 'header' || c.socket === 'mini_din') return 'insp_order_p'
  if (['db9_female', 'db15_female', 'db25_female', 'vga'].includes(c.socket)) return 'insp_order_female'
  return 'insp_order_numbers'
}

function SwitchAnswer({ c, technical }: { c: Connection; technical: Technical }) {
  const { t } = useI18n()
  if (c.switched !== undefined) return t(c.switched ? 'insp_switch_yes' : 'insp_switch_no')
  const ports = technical.connections.filter((x) => x.is === 'ethernet').length
  return t(ports === 1 ? 'insp_switch_one' : 'insp_switch_unknown')
}

function ContactRow({ contact: x, open, onToggle }: { contact: Contact; open: boolean; onToggle: () => void }) {
  const { t, text } = useI18n()
  const row = useRef<HTMLLIElement>(null)
  useEffect(() => {
    if (open) row.current?.scrollIntoView({ block: 'nearest', behavior: still() ? 'auto' : 'smooth' })
  }, [open])
  const role = roleOf(x)
  const { known, pin } = x
  const cautious = pin?.caution
  return (
    <li ref={row} className={cx('scroll-my-3', open && 'bg-raised')}>
      <button
        type="button"
        aria-expanded={open}
        onClick={onToggle}
        className="flex w-full items-baseline gap-2.5 px-2 py-2 text-left transition-colors hover:bg-raised"
      >
        <span className="min-w-9 shrink-0 font-mono text-[13px] font-semibold">{x.name}</span>
        <span className="min-w-0 flex-1">
          {known?.signal && <span className="mr-2 font-mono text-[13px]">{known.signal}</span>}
          <span className="inline-flex items-baseline gap-1.5 text-[13px] text-ink-2">
            {role && <span aria-hidden="true" data-role={role} className="look-role translate-y-px" />}
            {role ? t(`role_${role}`) : t('role_unknown')}
          </span>
        </span>
        {known?.level && (
          <span className="max-w-[45%] shrink-0 truncate text-right text-[13px] text-ink-2 tabular-nums">
            {text(known.level)}
          </span>
        )}
      </button>
      {open && (
        <div className="look-arrives flex flex-col gap-2 px-2 pb-3 pl-[54px] leading-relaxed">
          {known ? (
            <p>{text(known.what)}</p>
          ) : (
            // The library says of a pin at least what kind it is.
            !pin && <p className="text-ink-2">{t('insp_unknown_one')}</p>
          )}
          {known?.level && (
            <p className="text-[13px] text-ink-2">
              {t('insp_level')}: {text(known.level)}
            </p>
          )}
          {cautious && <p className="font-medium">{t(`pin_caution_${cautious}`)}</p>}
          {pin && pin.functions.length > 0 && (
            <p className="text-[13px] text-ink-2">
              {t('insp_functions')}: {pin.functions.join(', ')}
            </p>
          )}
          {known?.tip && (
            <p className="flex gap-2">
              <Lightbulb size={16} aria-hidden="true" className="mt-1 shrink-0 text-ink-3" />
              <span>{text(known.tip)}</span>
            </p>
          )}
          {known && (
            <p className="text-[13px] text-ink-3">{t(known.by === 'maker' ? 'insp_by_maker' : 'insp_by_standard')}</p>
          )}
        </div>
      )}
    </li>
  )
}

function Row({ icon, name, children }: { icon: ReactNode; name: string; children: ReactNode }) {
  return (
    <div className="flex gap-3">
      <span aria-hidden="true" className="mt-0.5 shrink-0 text-ink-3">
        {icon}
      </span>
      <div className="min-w-0">
        <dt className="text-[13px] text-ink-2">{name}</dt>
        <dd className="leading-relaxed">{children}</dd>
      </div>
    </div>
  )
}

export function Tips({ title, list }: { title: string; list: Technical['tips'] }) {
  const { text } = useI18n()
  if (!list.length) return null
  // The maker sometimes says the same as the general advice.
  const tips = [...new Map(list.map((tip) => [tip.en, tip])).values()]
  return (
    <section className="mt-6">
      <h3 className="font-semibold">{title}</h3>
      <ul className="mt-2 flex flex-col gap-2.5">
        {tips.map((tip) => (
          <li key={tip.en} className="flex gap-2.5 leading-relaxed">
            <Lightbulb size={16} aria-hidden="true" className="mt-1 shrink-0 text-ink-3" />
            <span>{text(tip)}</span>
          </li>
        ))}
      </ul>
    </section>
  )
}

export function Note({ children }: { children: ReactNode }) {
  return <p className="mb-5 rounded-xl bg-raised px-3.5 py-2.5 text-[13px] leading-relaxed text-ink-2">{children}</p>
}
