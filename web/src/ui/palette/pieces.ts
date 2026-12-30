import { fold } from '../../text'

export interface Piece {
  text: string
  hit: boolean
}

/** Cuts a text into the parts that match what was typed and the parts between them. */
export function pieces(text: string, query: string): Piece[] {
  const letters = [...text]
  // Folding may drop a letter or make two of one, so every folded letter knows where it comes from.
  let folded = ''
  const origin: number[] = []
  for (const [i, letter] of letters.entries()) {
    const f = fold(letter)
    folded += f
    for (let k = 0; k < f.length; k++) origin.push(i)
  }
  const hits = new Set<number>()
  for (const word of fold(query).split(/\s+/).filter(Boolean))
    for (let at = folded.indexOf(word); at >= 0; at = folded.indexOf(word, at + word.length))
      for (let k = at; k < at + word.length; k++) hits.add(origin[k]!)

  const out: Piece[] = []
  for (const [i, letter] of letters.entries()) {
    const last = out.at(-1)
    if (last && last.hit === hits.has(i)) last.text += letter
    else out.push({ text: letter, hit: hits.has(i) })
  }
  return out
}

/** Whether a page is meant: by its name, or by other words that begin with what was typed. */
export function isMeant(query: string, name: string, words = ''): boolean {
  const title = fold(name)
  const others = fold(words).split(/\s+/)
  return fold(query)
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => title.includes(w) || others.some((x) => x.startsWith(w)))
}

/** Better matches first: the name begins with it, a word of the name does, or it stands somewhere else. */
export function closeness(name: string, query: string): number {
  const [n, q] = [fold(name), fold(query).trim()]
  return n.startsWith(q) ? 0 : n.includes(` ${q}`) ? 1 : n.includes(q) ? 2 : 3
}
