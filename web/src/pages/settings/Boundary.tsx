import { RotateCw } from 'lucide-react'
import { Component, type ReactNode } from 'react'
import { useI18n } from '../../i18n'
import { Button } from '../../ui/base'

/**
 * Around a page that is loaded when it is opened. After an update the server no longer has the
 * files of the program that is still open in this window; only loading it anew helps then.
 */
export class Boundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  override state = { failed: false }
  static getDerivedStateFromError() {
    return { failed: true }
  }
  override render() {
    return this.state.failed ? <Anew /> : this.props.children
  }
}

export function Anew() {
  const { t } = useI18n()
  return (
    <div role="alert" className="flex flex-col items-start gap-4">
      <div>
        <h2 className="text-lg font-semibold">{t('page_failed_h')}</h2>
        <p className="mt-1 max-w-prose text-ink-2">{t('set_reload_p')}</p>
      </div>
      <Button onClick={() => location.reload()}>
        <RotateCw size={15} />
        {t('set_reload')}
      </Button>
    </div>
  )
}
