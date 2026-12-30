import { Plus } from 'lucide-react'
import { useState } from 'react'
import { useCopies } from '../../api/copies'
import { useCan } from '../../api/queries'
import type { CopyTarget } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button } from '../../ui/base'
import { StageSurface } from '../../ui/stage'
import { Target } from '../copies/Target'
import { TargetForm } from '../copies/TargetForm'
import { Way } from '../copies/Way'
import { Ready, Typed } from './parts'

/** Where the backups lie a second time. */
export const Copies = () => <Ready query={useCopies()}>{(targets) => <List targets={targets} />}</Ready>

function List({ targets }: { targets: CopyTarget[] }) {
  const { t } = useI18n()
  const admin = useCan('admin')
  const [form, setForm] = useState<{ target?: CopyTarget }>()
  const add = admin && (
    <Button variant={targets.length ? 'plain' : 'primary'} onClick={() => setForm({})}>
      <Plus size={16} />
      {t(targets.length ? 'copy_add_more' : 'copy_add')}
    </Button>
  )
  return (
    <div className="max-w-3xl">
      {targets.length ? (
        <div className="flex flex-col items-start gap-6 *:w-full">
          {targets.map((v) => (
            <Target key={v.id} target={v} onEdit={() => setForm({ target: v })} />
          ))}
          <div className="border-l-2 border-line-strong pl-4 text-[13px]">
            <p className="font-medium">{t('copy_advice_h')}</p>
            <p className="max-w-prose text-ink-2">{t('copy_advice_p')}</p>
          </div>
          {add && <div>{add}</div>}
        </div>
      ) : (
        <div className="overflow-hidden rounded-2xl border border-line bg-panel shadow-panel">
          <StageSurface morph={false} className="px-4 pt-6 pb-4 sm:px-7">
            <div className="relative z-2">
              <Way
                from={{ place: 'here', name: t('copy_from'), on: true }}
                to={{ place: 'nas', name: t('copy_none_place'), on: false }}
                wire="none"
              />
            </div>
          </StageSurface>
          <div className="flex flex-col items-start gap-4 px-5 py-5 sm:px-7 sm:py-6">
            <div>
              <h2 className="text-lg font-semibold">{t('copy_none_h')}</h2>
              <p className="mt-1 max-w-prose text-ink-2">{t('copy_none_p')}</p>
            </div>
            {add || <p className="text-[13px] text-ink-2">{t('copy_role')}</p>}
          </div>
        </div>
      )}
      {form && (
        <Typed id="ikinci-kopya">
          <TargetForm target={form.target} onClose={() => setForm(undefined)} />
        </Typed>
      )}
    </div>
  )
}
