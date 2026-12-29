import { useEffect, useState } from 'react'
import { create } from 'zustand'

/** The sections that hold something typed and not saved, by the id they have in the address. */
export const useUnsaved = create<{ ids: string[]; mark: (id: string, on: boolean) => void }>((set) => ({
  ids: [],
  mark: (id, on) =>
    set(({ ids }) => (ids.includes(id) === on ? {} : { ids: on ? [...ids, id] : ids.filter((x) => x !== id) })),
}))

/** Tells the page that leaving it now would lose something. */
export function useMarkUnsaved(id: string, on: boolean) {
  const mark = useUnsaved((s) => s.mark)
  useEffect(() => {
    mark(id, on)
    return () => mark(id, false)
  }, [id, on, mark])
}

/** What is typed on top of what is saved. Values that others save meanwhile do not erase it. */
export function useDraft<T extends object>(id: string, saved: T) {
  const [typed, setTyped] = useState<Partial<T>>({})
  const changed = (Object.keys(typed) as (keyof T)[]).some((key) => typed[key] !== saved[key])
  useMarkUnsaved(id, changed)
  return {
    draft: { ...saved, ...typed },
    change: (values: Partial<T>) => setTyped((old) => ({ ...old, ...values })),
    changed,
    reset: () => setTyped({}),
  }
}
