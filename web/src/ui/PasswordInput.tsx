import { Eye, EyeOff } from 'lucide-react'
import { type ComponentProps, type KeyboardEvent, useState } from 'react'
import { useI18n } from '../i18n'
import { cx, IconButton, Input } from './base'

/** A password that can be looked at, and a word about the key that spoils most of them. */
export function PasswordInput({ className, ...rest }: Omit<ComponentProps<typeof Input>, 'type'>) {
  const { t } = useI18n()
  const [seen, setSeen] = useState(false)
  const [caps, setCaps] = useState(false)
  const look = (e: KeyboardEvent) => setCaps(e.getModifierState('CapsLock'))
  return (
    <div className="flex flex-col gap-1">
      <div className="relative">
        <Input
          {...rest}
          type={seen ? 'text' : 'password'}
          onKeyDown={look}
          onKeyUp={look}
          onBlur={() => setCaps(false)}
          spellCheck={false}
          autoCapitalize="none"
          className={cx('pr-11', className)}
        />
        <IconButton
          label={t(seen ? 'password_hide' : 'password_show')}
          aria-pressed={seen}
          onClick={() => setSeen(!seen)}
          className="absolute inset-y-0 right-1 my-auto"
        >
          {seen ? <EyeOff size={17} /> : <Eye size={17} />}
        </IconButton>
      </div>
      {caps && (
        <p role="status" className="text-[13px] text-warn">
          {t('caps_lock')}
        </p>
      )}
    </div>
  )
}
