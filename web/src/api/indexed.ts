/** A list by its ids. Hundreds of rows ask for the same one, so it is built once for each answer. */
export function indexed<T>(id: (x: T) => string) {
  let last: T[] | undefined
  let index = new Map<string, T>()
  return (list: T[] | undefined) => {
    if (list !== last) index = new Map(list?.map((x) => [id(x), x]))
    last = list
    return index
  }
}
