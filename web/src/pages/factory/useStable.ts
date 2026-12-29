import { useCallback, useLayoutEffect, useRef } from 'react'

/**
 * A function that stays the same while what it does follows the last render. With a new
 * function React Flow would draw all devices again.
 */
export function useStable<In extends unknown[], Out>(run: (...input: In) => Out) {
  const latest = useRef(run)
  useLayoutEffect(() => {
    latest.current = run
  })
  return useCallback((...input: In) => latest.current(...input), [])
}
