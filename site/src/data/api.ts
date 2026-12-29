/** `status` is 0 when the server did not answer at all. */
export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

export async function getJson<T>(url: string, signal?: AbortSignal): Promise<T> {
  let response: Response;
  try {
    response = await fetch(url, { signal });
  } catch {
    throw new ApiError("Il server non è raggiungibile.", 0);
  }
  // A proxy in front of a server that is down can answer with a page.
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok || body === null) {
    const said = (body as { error?: unknown } | null)?.error;
    const text = typeof said === "string" ? said : `Il server non risponde (${response.status}).`;
    throw new ApiError(text, response.status);
  }
  return body as T;
}
