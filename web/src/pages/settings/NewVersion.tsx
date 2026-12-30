import { X } from 'lucide-react'
import { type RefObject, useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { useLocation } from 'react-router'
import { bornWith, useAppState } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, IconButton } from '../../ui/base'
import { useUnsaved } from './draft'
import { isHeld, isNewer, isOutdated, mayReload, nextStage, type Stage } from './restart'

/**
 * Tells in every page that the server has another version than this window, and loads the window
 * again when nobody works in it.
 */
export function NewVersion() {
  const { pathname } = useLocation()
  const typed = useTyped(pathname)
  /** The version whose notice was closed, and the page where that happened. It returns on the next one. */
  const [put, setPut] = useState<{ version: string; pathname: string }>()
  const born = bornWith()
  const runs = useAppState().data?.version
  // At the end of the document: there it stays in reach while a panel fills the whole window.
  return createPortal(
    <div role="status" className="pointer-events-none fixed inset-x-0 bottom-18 z-50 flex justify-center px-4">
      {born && runs && isOutdated(born, runs) && !(put?.version === runs && put.pathname === pathname) && (
        <Notice
          key={runs}
          from={born}
          to={runs}
          typed={typed}
          isKnown={put?.version === runs}
          onPut={() => setPut({ version: runs, pathname })}
        />
      )}
    </div>,
    document.body,
  )
}

/** Whether somebody has typed something since this page was opened. */
function useTyped(pathname: string) {
  const typed = useRef(false)
  useEffect(() => {
    typed.current = false
  }, [pathname])
  useEffect(() => {
    const note = ({ target }: Event) => {
      if (!(target instanceof Element)) return
      // Searching and filtering is no work that could be lost.
      if (target.closest('form') || target.matches('textarea, input:not([type=search], [type=checkbox], [type=radio])'))
        typed.current = true
    }
    addEventListener('input', note, true)
    return () => removeEventListener('input', note, true)
  }, [])
  return typed
}

/** When this window has loaded itself again. */
const TIMES = 'otcenter-reloads'
function timesOf(): number[] {
  try {
    const times: unknown = JSON.parse(sessionStorage.getItem(TIMES) ?? '[]')
    return Array.isArray(times) ? times.filter((x) => typeof x === 'number') : []
  } catch {
    return []
  }
}
function reload() {
  try {
    sessionStorage.setItem(TIMES, JSON.stringify([...timesOf(), Date.now()].slice(-5)))
  } catch {
    // A browser that keeps nothing only cannot count them.
  }
  location.reload()
}

function Notice({
  from,
  to,
  typed,
  isKnown,
  onPut,
}: {
  from: string
  to: string
  typed: RefObject<boolean>
  /** Somebody has closed it before and works on. */
  isKnown: boolean
  onPut: () => void
}) {
  const { t } = useI18n()
  const [often] = useState(() => !mayReload(timesOf(), Date.now()))
  const [stage, setStage] = useState<Stage>(isKnown || often ? 'offers' : 'says')
  useEffect(() => {
    if (stage === 'reloads') return reload()
    if (stage === 'offers') return
    const since = performance.now()
    const look = () => {
      const held = isHeld({
        unsaved: useUnsaved.getState().ids.length > 0,
        typed: typed.current,
        dialog: !!document.querySelector('dialog[open]'),
        pathname: location.pathname,
        search: location.search,
      })
      setStage((s) => nextStage(s, held, performance.now() - since))
    }
    look()
    const timer = setInterval(look, 200)
    return () => clearInterval(timer)
  }, [stage, typed])
  const offers = stage === 'offers'
  return (
    <div className="toast-in pointer-events-auto flex w-full max-w-lg flex-wrap items-center gap-x-4 gap-y-2.5 rounded-2xl border border-line bg-panel py-3 pr-3 pl-5 shadow-pop">
      <div className="min-w-0 flex-1 basis-60">
        <p className="font-semibold">
          {t(isNewer(to, from) ? 'updated_h' : 'updated_other')}{' '}
          <span className="font-normal whitespace-nowrap text-ink-2 tabular-nums">
            {from} → {to}
          </span>
        </p>
        <p className="text-[13px] text-ink-2">
          {t(often ? 'updated_often' : offers ? 'updated_offer' : 'updated_soon')}
        </p>
      </div>
      {offers && (
        <span className="flex items-center gap-1 max-sm:ml-auto">
          <Button variant="primary" small onClick={() => location.reload()}>
            {t('set_reload')}
          </Button>
          <IconButton label={t('close')} onClick={onPut}>
            <X size={16} />
          </IconButton>
        </span>
      )}
    </div>
  )
}
