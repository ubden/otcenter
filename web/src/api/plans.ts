/** Where the drawing of a floor is fetched from. The demo on the web keeps drawings in the page and changes this. */
export const plans = {
  url: (hash: string) => `/api/v1/plans/${hash}`,
}
