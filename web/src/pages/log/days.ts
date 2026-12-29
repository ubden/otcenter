export const DAY = 86_400_000

export const startOfDay = (at: number) => new Date(at).setHours(0, 0, 0, 0)

/** Whole days between a moment and today. */
export const daysAgo = (at: number) => Math.round((startOfDay(Date.now()) - startOfDay(at)) / DAY)

/** Splits a list that is sorted by time into its days. */
export function byDay<T>(list: T[], at: (x: T) => number): [number, T[]][] {
  const days = new Map<number, T[]>()
  for (const x of list) {
    const day = startOfDay(at(x))
    const own = days.get(day)
    if (own) own.push(x)
    else days.set(day, [x])
  }
  return [...days]
}
