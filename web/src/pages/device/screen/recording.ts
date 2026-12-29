/** What a panel sent at one moment of a recorded session. */
export interface Piece {
  /** Milliseconds from the start of the recording. */
  at: number
  data: ArrayBuffer
}

/**
 * Pieces arrive a little later than they should, so the times come out too long. A
 * recording never plays longer than its session was.
 */
export function straighten(pieces: Piece[], session: number | undefined): Piece[] {
  const end = pieces.at(-1)?.at ?? 0
  return session && end > session ? pieces.map((p) => ({ ...p, at: (p.at * session) / end })) : pieces
}

/** How much of the picture changed over time, each between 0 and 1. The first whole picture does not count. */
export function changes(pieces: Piece[], end: number, count: number): number[] {
  const out = Array<number>(count).fill(0)
  if (!end) return out
  for (const p of pieces) {
    if (p.at < end * 0.01) continue
    const i = Math.min(count - 1, Math.floor((p.at / end) * count))
    out[i] = (out[i] ?? 0) + p.data.byteLength
  }
  // One large change must not make all the others invisible.
  const usual = out.filter(Boolean).sort((a, b) => a - b)
  const top = usual[Math.floor(usual.length * 0.95)] ?? 1
  return out.map((x) => Math.min(1, Math.sqrt(x / top)))
}
