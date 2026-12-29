import { expect, test } from 'vitest'
import type { VendorFile } from '../../api/types'
import { DEVICES } from './devices'

const files = import.meta.glob<VendorFile>('../../../../library/*.json', { eager: true, import: 'default' })
const library = new Map(
  Object.values(files)
    .flatMap((f) => f.families)
    .flatMap((f) => f.models.map((m) => [m.id, m])),
)

test('the devices of the entry are those of the library', () => {
  for (const device of Object.values(DEVICES)) {
    // A note and the addresses of the terminals are not part of a picture.
    const { note: _, io: __, ...original } = library.get(device.id) ?? { id: 'missing' }
    expect(device).toMatchObject(original)
  }
})
