export type Values = Record<string, string | number>

/** Puts the values in their places. `{n|device|devices}` takes its word by the number `n`. */
export const fill = (words: string, values: Values) =>
  words.replace(/\{(\w+)(?:\|([^|}]*)\|([^}]*))?\}/g, (_, k, one, many) =>
    many === undefined ? String(values[k] ?? '') : Number(values[k]) === 1 ? one : many,
  )
