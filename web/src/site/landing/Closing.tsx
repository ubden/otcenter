import { ArrowUpRight, Check, Copy } from 'lucide-react'
import { useState } from 'react'
import tried from '../data/evidence.json'
import { cx, doc, EDGE, LEAD, SMALL, TITLE } from '../ui'
import { useWords } from '../words'

type Evidence = keyof typeof tried.evidence
const STEPS: Evidence[] = ['unverified', 'documented', 'simulated', 'field_verified']
const ALL = STEPS.reduce((sum, e) => sum + tried.evidence[e], 0)

/** How far the abilities were tried: one socket for each, and the row of the field is empty. */
export function HonestScene() {
  const w = useWords()
  const h = w.honest
  return (
    <section id="durum" aria-labelledby="durum-baslik" className="scroll-mt-6 py-20 sm:py-28 xl:py-32">
      <div className={cx(EDGE, 'grid gap-x-20 gap-y-16 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]')}>
        <div>
          <h2 id="durum-baslik" className={TITLE}>
            {h.title}
          </h2>
          <p className={cx(LEAD, 'mt-6 max-w-[62ch]')}>{h.lead}</p>
          <h3 className="mt-12 text-[17px] font-semibold">{h.bar(ALL, tried.drivers)}</h3>
          <dl className="mt-4 border-t border-line-strong">
            {STEPS.map((step) => {
              const n = tried.evidence[step]
              return (
                <div
                  key={step}
                  className="grid gap-x-8 gap-y-2.5 border-b border-line py-4.5 sm:grid-cols-[190px_minmax(0,1fr)]"
                >
                  <dt className="font-medium">
                    {h.labels[step]}
                    <span className="ml-2 text-ink-3 tabular-nums">{n}</span>
                  </dt>
                  <dd>
                    <span aria-hidden="true" className="site-sockets">
                      {Array.from({ length: ALL }, (_, i) => (
                        <i key={i} data-on={i < n} />
                      ))}
                    </span>
                    <span className="mt-2.5 block text-sm text-ink-2">{h.means[step]}</span>
                  </dd>
                </div>
              )
            })}
          </dl>
        </div>
        <div className="lg:pt-3">
          <h3 className="text-[22px] font-semibold tracking-[-0.015em]">{h.rules}</h3>
          <ul className="mt-6 flex flex-col gap-7">
            {h.list.map(([rule, more]) => (
              <li key={rule}>
                <p className="text-[17px] leading-snug font-semibold">{rule}</p>
                <p className="mt-1 text-ink-2">{more}</p>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </section>
  )
}

const COMMANDS = [
  'git clone https://github.com/ubden/otcenter',
  'cd otcenter/web',
  'pnpm install',
  'pnpm build',
  'cd ..',
  'cargo run --release -p otc-server',
]

export function RunScene() {
  const w = useWords().run
  const [copied, setCopied] = useState(false)
  const copy = () =>
    navigator.clipboard?.writeText(COMMANDS.join('\n')).then(
      () => {
        setCopied(true)
        setTimeout(() => setCopied(false), 2400)
      },
      () => undefined,
    )
  return (
    <section aria-labelledby="calistir" className="bg-panel py-20 sm:py-28">
      <div className={cx(EDGE, 'grid gap-x-20 gap-y-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.35fr)]')}>
        <div>
          <h2 id="calistir" className={TITLE}>
            {w.title}
          </h2>
          <p className={cx(LEAD, 'mt-6')}>{w.lead}</p>
          <h3 className="mt-10 text-[17px] font-semibold">{w.docs}</h3>
          <ul className="mt-2">
            {w.links.map(([name, path]) => (
              <li key={path}>
                <a
                  href={doc(path)}
                  className="group inline-flex items-center gap-1.5 py-1.5 text-accent hover:underline"
                >
                  {name}
                  <ArrowUpRight size={15} />
                </a>
              </li>
            ))}
          </ul>
        </div>
        <div className="min-w-0 self-start lg:pt-2.5">
          <div data-theme="dark" className="rounded-2xl bg-[oklch(0.2_0.018_236)] text-ink">
            <div className="flex justify-end px-3 pt-3">
              <button type="button" onClick={copy} className={SMALL}>
                {copied ? <Check size={16} /> : <Copy size={16} />}
                <span aria-live="polite">{copied ? w.copied : w.copy}</span>
              </button>
            </div>
            <pre className="overflow-x-auto px-4 pt-2 pb-7 font-mono text-[12px] leading-[1.9] sm:px-6 sm:text-[15px]">
              {COMMANDS.map((c) => (
                <code key={c} className="block">
                  {c}
                </code>
              ))}
            </pre>
          </div>
          <p className="mt-5 max-w-[68ch] text-ink-2">{w.after}</p>
        </div>
      </div>
    </section>
  )
}
