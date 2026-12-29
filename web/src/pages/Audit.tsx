import { useAudit, useAuditCheck } from '../api/queries'
import { useI18n } from '../i18n'
import { Panel } from '../ui/base'
import { Mark } from '../ui/device'
import { PageHead } from '../ui/Shell'

export function AuditPage() {
  const { t, when } = useI18n()
  const list = useAudit().data ?? []
  const check = useAuditCheck().data
  return (
    <>
      <PageHead
        title={t('nav_audit')}
        sub={
          check && (
            <span className="inline-flex items-center gap-1.5">
              <Mark c={check.broken_at === null ? 'ok' : 'fault'} />
              {check.broken_at === null ? t('audit_intact') : t('audit_broken', { id: check.broken_at })}
            </span>
          )
        }
      />
      <div className="px-5 pb-6">
        <Panel className="overflow-x-auto">
          <table className="w-full text-left">
            <thead className="text-[13px] text-ink-3">
              <tr className="border-b border-line">
                {(['when', 'who', 'action', 'target'] as const).map((k) => (
                  <th key={k} className="px-4 py-2 font-medium">
                    {t(k)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="divide-y divide-line">
              {list.map((a) => (
                <tr key={a.id}>
                  <td className="px-4 py-2 whitespace-nowrap tabular-nums">{when(a.at)}</td>
                  <td className="px-4 py-2">{a.actor}</td>
                  <td className="px-4 py-2 font-mono text-[13px]">{a.action}</td>
                  <td className="px-4 py-2" title={JSON.stringify(a.detail)}>
                    {a.target}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </Panel>
      </div>
    </>
  )
}
