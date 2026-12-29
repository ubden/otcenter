import type { Role } from '../../api/types'

/** From the least to the most. */
export const ROLES: Role[] = ['viewer', 'operator', 'engineer', 'admin']

export interface UserChange {
  id: string
  role: Role
  disabled: boolean
}
