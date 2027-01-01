import { LIBRARY } from './ui'

/** What the address of the library page can hold; the page of the program reads the same names. */
interface Asked {
  marka?: string
  tur?: string
  ara?: string
  model?: string
  /** The side that fills the screen. */
  incele?: string
}

export function libraryLink(asked: Asked = {}): string {
  const query = new URLSearchParams(Object.entries(asked).filter(([, value]) => value)).toString()
  return query ? `${LIBRARY}?${query}` : LIBRARY
}

/** Who comes for a maker or with a search wants the shelves, not the greeting above them. */
export function wantsShelves(search: string): boolean {
  const asked = new URLSearchParams(search)
  return !asked.get('model') && ['marka', 'tur', 'ara'].some((key) => asked.get(key))
}
