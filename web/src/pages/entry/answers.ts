import type { SetupInput } from '../../api/types'

export type Answers = SetupInput & { again: string }

export const STEPS = ['plant', 'admin', 'storage', 'first'] as const
export type Step = (typeof STEPS)[number]

/** The step whose answer the server refused. */
export const STEP_OF: Record<string, Step> = {
  invalid_name: 'plant',
  invalid_username: 'admin',
  invalid_password_too_short: 'admin',
  invalid_storage: 'storage',
}

export const areasOf = (a: Answers) => a.areas.map((x) => x.trim()).filter(Boolean)
