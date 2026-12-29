import { KeyRound, ShieldAlert } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { useI18n } from '../../i18n'
import { Button, CopyButton, Tick } from '../../ui/base'

const LOOK = 'ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub'

interface Seen {
  /** What the device presented. */
  seen: string
  /** Something else was confirmed before. */
  changed: boolean
  onAccept: () => void
}

/** Asks a person to compare what a device presented before any password is sent. */
function Compare({
  seen,
  changed,
  onAccept,
  title,
  text,
  renewed,
  children,
}: Seen & {
  title: string
  text: string
  /** What somebody has to know before a changed value is accepted. */
  renewed: string
  /** Where the value can be compared. */
  children: ReactNode
}) {
  const { t } = useI18n()
  const [sure, setSure] = useState(false)
  const Icon = changed ? ShieldAlert : KeyRound
  return (
    <div className="border-t border-ink/12 pt-4">
      <div className="flex items-start gap-2.5">
        <Icon size={18} className={changed ? 'mt-0.5 shrink-0 text-fault' : 'mt-0.5 shrink-0'} aria-hidden="true" />
        <div className="min-w-0">
          <p className="font-medium">{title}</p>
          <p className="mt-0.5 text-[13px] text-ink-2">{text}</p>
          <p className="mt-2.5 font-mono text-[13px] break-all">{seen}</p>
          <div className="mt-2.5 flex items-start gap-2 text-[13px] text-ink-2">{children}</div>
          {changed && (
            <Tick
              label={renewed}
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

/** The key of a computer that is reached over SSH. */
export function HostKey(props: Seen) {
  const { t } = useI18n()
  return (
    <Compare
      {...props}
      title={t(props.changed ? 'key_changed' : 'key_new')}
      text={t(props.changed ? 'key_changed_text' : 'key_new_text')}
      renewed={t('key_reinstalled')}
    >
      <span className="min-w-0">
        {t('key_compare')} <code className="font-mono break-all text-ink">{LOOK}</code>
      </span>
      <CopyButton text={LOOK} />
    </Compare>
  )
}

/** The certificate of a controller, which no authority vouches for. */
export function DeviceCertificate(props: Seen) {
  const { t } = useI18n()
  return (
    <Compare
      {...props}
      title={t(props.changed ? 'cert_changed' : 'cert_new')}
      text={t(props.changed ? 'cert_changed_text' : 'cert_new_text')}
      renewed={t('cert_renewed')}
    >
      {t('cert_compare')}
    </Compare>
  )
}
