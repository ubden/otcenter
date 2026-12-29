import { KeyRound, ShieldAlert } from 'lucide-react'
import { useState } from 'react'
import { useI18n } from '../../i18n'
import { Button, CopyButton, Tick } from '../../ui/base'

const LOOK = 'ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub'

/** Asks a person to compare the key with the one on the device before any password is sent. */
export function HostKey({ seen, changed, onAccept }: { seen: string; changed: boolean; onAccept: () => void }) {
  const { t } = useI18n()
  const [sure, setSure] = useState(false)
  const Icon = changed ? ShieldAlert : KeyRound
  return (
    <div className="border-t border-ink/12 pt-4">
      <div className="flex items-start gap-2.5">
        <Icon size={18} className={changed ? 'mt-0.5 shrink-0 text-fault' : 'mt-0.5 shrink-0'} aria-hidden="true" />
        <div className="min-w-0">
          <p className="font-medium">{t(changed ? 'key_changed' : 'key_new')}</p>
          <p className="mt-0.5 text-[13px] text-ink-2">{t(changed ? 'key_changed_text' : 'key_new_text')}</p>
          <p className="mt-2.5 font-mono text-[13px] break-all">{seen}</p>
          <div className="mt-2.5 flex items-start gap-2 text-[13px] text-ink-2">
            <span className="min-w-0">
              {t('key_compare')} <code className="font-mono break-all text-ink">{LOOK}</code>
            </span>
            <CopyButton text={LOOK} />
          </div>
          {changed && (
            <Tick
              label={t('key_reinstalled')}
              checked={sure}
              onChange={(e) => setSure(e.target.checked)}
              className="mt-3 text-[13px]"
            />
          )}
          <Button small variant="primary" className="mt-3" disabled={changed && !sure} onClick={onAccept}>
            {t('key_accept')}
          </Button>
        </div>
      </div>
    </div>
  )
}
