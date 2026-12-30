import { api } from '../../api/client'
import { useChange } from '../../api/queries'
import { useI18n } from '../../i18n'
import { useToasts } from '../../ui/Toasts'
import { useDraft } from './draft'
import type { PageId } from './pages'

/** The rules are always sent as a whole: a switch sends the saved ones, the form its draft. */
export function useRules<T extends object>(id: PageId, path: string, key: string, saved: T) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const form = useDraft(id, saved)
  const save = useChange((p: T) => api('PUT', path, p), key)
  const flip = useChange((p: T) => api('PUT', path, p), key)
  return {
    ...form,
    flip,
    form: {
      changed: form.changed,
      busy: save.isPending,
      error: save.error ?? flip.error,
      onReset: () => {
        form.reset()
        save.reset()
      },
      onSave: () =>
        save.mutate(form.draft, {
          onSuccess: () => {
            form.reset()
            toast({ text: t('saved') })
          },
        }),
    },
  }
}
