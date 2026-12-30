/** An answer the server refused; `code` is translated, `detail` is technical. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly detail: string,
  ) {
    super(detail ? `${code}: ${detail}` : code)
  }
}

async function send(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<Response> {
  const raw = body instanceof Blob || body instanceof FormData
  let res: Response
  try {
    res = await fetch(`/api/v1${path}`, {
      method,
      headers: { 'X-OTC': '1', ...(body === undefined || raw ? {} : { 'Content-Type': 'application/json' }) },
      body: body === undefined ? undefined : raw ? body : JSON.stringify(body),
      signal,
    })
  } catch (e) {
    throw new ApiError(0, 'server_unreachable', String(e))
  }
  if (!res.ok) {
    const error = await res.json().catch(() => ({}))
    throw new ApiError(res.status, error.code ?? 'internal', error.detail ?? '')
  }
  return res
}

export async function api<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const res = await send(method, path, body, signal)
  return res.status === 204 ? (undefined as T) : res.json()
}

/** For an answer that is a file and not JSON. */
export const apiFile = async (path: string) => (await send('GET', path)).blob()
