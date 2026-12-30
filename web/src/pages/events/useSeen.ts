import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { api } from '../../api/client'

/** The time a line needs to fold away, see `.seen-line`. */
const FOLD = 260

/** Marks events as seen. `leaving` are the ones that are on their way out. */
export function useSeen() {
  const client = useQueryClient()
  const [leaving, setLeaving] = useState<ReadonlySet<number>>(new Set())
  const mark = useMutation({
    mutationFn: async (ids: number[]) => {
      setLeaving((old) => new Set([...old, ...ids]))
      const folded = new Promise((done) => setTimeout(done, FOLD))
      try {
        await api('POST', '/events/ack', ids)
      } catch (e) {
        const failed = new Set(ids)
        setLeaving((old) => new Set([...old].filter((id) => !failed.has(id))))
        throw e
      }
      await folded
    },
    onSettled: () => client.invalidateQueries({ queryKey: ['events'] }),
  })
  return { leaving, error: mark.error, seen: mark.mutate }
}
