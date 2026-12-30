import type { RestoreFound } from '../../api/types'

/**
 * The installation that was chosen. Its folder is an empty text when somebody pointed right at
 * it, so only the list can tell whether something is chosen.
 */
export const chosenOf = (list: RestoreFound[], folder: string | undefined) => list.find((f) => f.folder === folder)

/** Where a new attempt begins. A page that was opened again knows the installation no more. */
export const againAt = (pick: RestoreFound | undefined) => (pick ? 'code' : 'folder')
