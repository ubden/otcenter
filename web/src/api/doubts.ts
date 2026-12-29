import type { LoadDoubt } from './types'

/** These lie in the stored file. Every other reason is the same for all versions of a device. */
const IN_THE_FILE = new Set([
  'load_no_program',
  'load_several_programs',
  'load_too_large',
  'load_damaged',
  'load_unnamed',
  'load_chip',
  'load_revision',
  'load_same_program',
  'file_damaged',
])

export const isInTheFile = (d: LoadDoubt) => IN_THE_FILE.has(d.code)
