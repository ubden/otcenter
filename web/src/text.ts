/** Folds case and Turkish letters, so that "dolum hatti" finds "Dolum hattı". */
export const fold = (s: string) =>
  s
    .toLocaleLowerCase('tr')
    .replaceAll('ı', 'i')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')

export const matches = (query: string, ...fields: (string | null | undefined)[]) => {
  const hay = fold(fields.filter(Boolean).join(' '))
  return fold(query)
    .split(/\s+/)
    .every((word) => hay.includes(word))
}
