import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { ApiError, api } from '../../api/client'

/** The time a line needs to fold away, see `.seen-line`. */
const FOLD = 260

/** Marks events as seen, one call for each. `leaving` are the ones that are on their way out. */
export function useSeen() {
  const client = useQueryClient()
  const [leaving, setLeaving] = useState<ReadonlySet<number>>(new Set())
  const mark = useMutation({
    mutationFn: async (ids: number[]) => {
      setLeaving((old) => new Set([...old, ...ids]))
      const folded = new Promise((done) => setTimeout(done, FOLD))
      const failed: number[] = []
      let reason: unknown
      for (const id of ids) {
        try {
          await api('POST', `/events/${id}/ack`)
        } catch (e) {
          // Somebody else was faster.
          if (e instanceof ApiError && e.status === 404) continue
          failed.push(id)
          reason = e
        }
      }
      if (failed.length) {
        setLeaving((old) => new Set([...old].filter((id) => !failed.includes(id))))
        throw reason
      }
      await folded
    },
    onSettled: () => client.invalidateQueries({ queryKey: ['events'] }),
  })
  return { leaving, error: mark.error, seen: (ids: number[]) => mark.mutate(ids) }
}
