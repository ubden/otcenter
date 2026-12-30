import { useEffect, useRef, useState } from 'react'

export const two = (n: number) => String(n).padStart(2, '0')

/** Minutes since midnight as a time of day. */
export const timeOfDay = (minutes: number) => `${two(Math.floor(minutes / 60))}:${two(minutes % 60)}`

/** A length of time as on a stop watch. */
export function clock(ms: number) {
  const s = Math.max(0, Math.floor(ms / 1000))
  const [h, m] = [Math.floor(s / 3600), Math.floor(s / 60) % 60]
  return `${h ? `${h}:${two(m)}` : two(m)}:${two(s % 60)}`
}

/** Draws again from time to time, so that "10 s ago" does not stay there while nothing else happens. */
export function useAging() {
  const [, setTimes] = useState(0)
  useEffect(() => {
    const timer = setInterval(() => setTimes((n) => n + 1), 15_000)
    return () => clearInterval(timer)
  }, [])
}

/** Runs `tell` once a second. */
export function useSeconds(tell: () => void) {
  const latest = useRef(tell)
  latest.current = tell
  useEffect(() => {
    const timer = setInterval(() => latest.current(), 1000)
    return () => clearInterval(timer)
  }, [])
}
