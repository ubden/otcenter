import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { askAgain } from '../../api/again'
import { api } from '../../api/client'
import { MARKING } from '../../api/marking'

/** The time a line needs to fold away, see `.seen-line`. */
const FOLD = 260

export type Seen = ReturnType<typeof useSeen>

/** Marks events as seen. `leaving` are the ones that are on their way out. */
export function useSeen() {
  const client = useQueryClient()
  const [leaving, setLeaving] = useState<ReadonlySet<number>>(new Set())
  const mark = useMutation({
    mutationKey: MARKING,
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
    onSettled: () => {
      // This one still counts. While other lines fold away, the answer would take them out at once.
      if (client.isMutating({ mutationKey: MARKING }) > 1) return
      // An older page that somebody waits for still comes. Nothing waits for the answer here: until then this
      // window would not hear of others, and what they mark may come too late for that answer.
      askAgain(client, ['events'])
    },
  })
  return { leaving, error: mark.error, seen: mark.mutate }
}
