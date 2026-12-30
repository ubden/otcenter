import type { QueryClient } from '@tanstack/react-query'
import type { Live } from './types'

/** Names what marks events as seen. */
export const MARKING = ['events', 'ack']

/**
 * Leaves out that events were seen while this window marks some itself. It asks for them again when their
 * lines have folded away, and an earlier answer would take the lines away at once.
 */
export const fromOthers = (client: QueryClient, messages: Live[]) =>
  client.isMutating({ mutationKey: MARKING }) ? messages.filter((m) => m.type !== 'seen') : messages
