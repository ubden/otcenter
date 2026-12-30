import type { CopyTargetInput, SetupInput } from '../../api/types'
import type { Kind } from '../copies/state'

export type Answers = SetupInput & {
  again: string
  /** A second copy, which can also wait. */
  copy: CopyTargetInput & { kind: Kind; wanted: boolean }
}

export const STEPS = ['plant', 'admin', 'storage', 'copy', 'first'] as const
export type Step = (typeof STEPS)[number]

/** The step whose answer the server refused. */
export const STEP_OF: Record<string, Step> = {
  invalid_name: 'plant',
  invalid_username: 'admin',
  invalid_password_too_short: 'admin',
  invalid_storage: 'storage',
  storage_rights: 'storage',
}

export const areasOf = (a: Answers) => a.areas.map((x) => x.trim()).filter(Boolean)

/** What the server takes; the second copy follows on its own, as the new administrator. */
export const setupOf = ({ again: _, copy: __, ...input }: Answers): SetupInput => input
