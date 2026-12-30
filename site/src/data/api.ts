/** `status` is 0 when the server did not answer at all. */
export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

async function request<T>(url: string, init: RequestInit): Promise<T> {
  // The demonstration has no server. The test is written here in full so that the
  // normal build drops it, and what it imports.
  if (import.meta.env.MODE === "demo") {
    const { answer } = await import("./demo");
    return (await answer(url)) as T;
  }
  let response: Response;
  try {
    response = await fetch(url, init);
  } catch {
    throw new ApiError("Il server non è raggiungibile.", 0);
  }
  // Nothing to say back: only answers to writes are like this.
  if (response.status === 204) return undefined as T;
  // A proxy in front of a server that is down can answer with a page.
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok || body === null) {
    const said = (body as { error?: unknown } | null)?.error;
    const text = typeof said === "string" ? said : `Il server non risponde (${response.status}).`;
    throw new ApiError(text, response.status);
  }
  return body as T;
}

export const getJson = <T>(url: string, signal?: AbortSignal) => request<T>(url, { signal });

/** The server takes writes only as JSON from its own pages. The cookie goes with them by itself. */
export const postJson = <T>(url: string, body: object = {}) =>
  request<T>(url, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });

export const asApiError = (problem: unknown) =>
  problem instanceof ApiError ? problem : new ApiError("Qualcosa è andato storto.", 0);
