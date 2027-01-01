import { fold, matches } from '../../../text'

/** Codes written as a range, such as "2100–2128" or "0x3051–0x305B". */
const RANGE = /\b(?:0x)?([0-9a-f]{2,8})\s?[–-]\s?(?:0x)?([0-9a-f]{2,8})\b/gi

/** Whether the sign names a range in which this code lies. */
export function inRange(sign: string, word: string) {
  const code = /^(?:0x)?([0-9a-f]{2,8})h?$/i.exec(word)?.[1]?.toUpperCase()
  if (!code) return false
  return [...sign.matchAll(RANGE)].some(([, from, to]) => {
    // Codes of the same length stand in the order of their letters, also hexadecimal ones.
    const [a, b] = [from!.toUpperCase(), to!.toUpperCase()]
    return a.length === code.length && b.length === code.length && a <= code && code <= b
  })
}

/** Faults that contain every word. Those whose sign or code is meant come first. */
export function findFaults<T extends { sign: string }>(list: T[], query: string, textOf: (f: T) => string): T[] {
  const words = fold(query).split(/\s+/).filter(Boolean)
  if (!words.length) return list
  const bySign = (f: T, word: string) => matches(word, f.sign) || inRange(f.sign, word)
  const found = list.filter((f) => words.every((w) => bySign(f, w) || matches(w, textOf(f))))
  const first = found.filter((f) => words.every((w) => bySign(f, w)))
  return [...first, ...found.filter((f) => !first.includes(f))]
}
