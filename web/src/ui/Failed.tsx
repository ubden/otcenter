import { RotateCw } from 'lucide-react'
import { useI18n } from '../i18n'
import { Button, cx } from './base'

/** A page that could not be read at all. A part of a page says so with `ErrorNote`. */
export function Failed({ error, onRetry, className }: { error: unknown; onRetry: () => void; className?: string }) {
  const i18n = useI18n()
  return (
    <div
      role="alert"
      className={cx('grid min-h-[70dvh] place-content-center justify-items-center px-5 text-center', className)}
    >
      <h1 className="text-2xl font-[620] tracking-[-0.02em] [font-stretch:112%]">{i18n.t('page_failed_h')}</h1>
      <p className="mt-2 max-w-md text-ink-2">{i18n.error(error)}</p>
      <Button
        className="mt-5"
        onClick={(e) => {
          // The button goes away with the error; the keyboard stays on the page.
          e.currentTarget.closest('main')?.focus()
          onRetry()
        }}
      >
        <RotateCw size={15} />
        {i18n.t('retry')}
      </Button>
    </div>
  )
}
