/** An answer that is not the one that was hoped for, with the words of the server. */
export class Refusal extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly detail = '',
  ) {
    super(code)
  }
}

export const missing = (what: string) => new Refusal(404, 'not_found', what)
export const invalid = (what: string) => new Refusal(422, `invalid_${what}`)
/** For everything that needs a real server. */
export const demoOnly = () => new Refusal(403, 'demo_only')
