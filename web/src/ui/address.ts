import { useEffect, useRef, useState } from 'react'
import { type NavigateOptions, useSearchParams } from 'react-router'

/** Changes single values in the address; an empty one disappears from it. */
export function useAddress() {
  const [params, setParams] = useSearchParams()
  const change = (values: Record<string, string>, options: NavigateOptions = { replace: true }) =>
    setParams((old) => {
      const next = new URLSearchParams(old)
      for (const [key, value] of Object.entries(values)) value ? next.set(key, value) : next.delete(key)
      return next
    }, options)
  return [params, change] as const
}

/** A text in the address, such as a search. The field answers at once, the address a moment later. */
export function useTypedText(key: string) {
  const [params, change] = useAddress()
  const there = params.get(key) ?? ''
  const [text, setText] = useState(there)
  const [seen, setSeen] = useState(there)
  const written = useRef(there)
  if (there !== seen) {
    setSeen(there)
    // Not our own writing coming back: a link was followed, or a step back.
    if (there !== written.current) setText(there)
  }
  useEffect(() => {
    if (text === there) return
    const timer = setTimeout(() => {
      written.current = text
      change({ [key]: text })
    }, 250)
    return () => clearTimeout(timer)
  })
  return [text, setText] as const
}
