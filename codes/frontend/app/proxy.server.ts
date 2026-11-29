const MAX_BODY_BYTES = 8 * 1024;
const TIMEOUT_MS = 10_000;

function json(status: number, code: string): Response {
  return new Response(JSON.stringify({ error: { code } }), {
    status,
    headers: { "content-type": "application/json" },
  });
}

/**
 * Forwards /api/* to the backend over the internal network.
 * Only the method, path, query and a small JSON body are forwarded.
 * Cookies and authorization headers are never forwarded.
 */
export async function forwardToBackend(request: Request): Promise<Response> {
  const base = process.env.BACKEND_URL;
  if (!base) {
    console.error("proxy: environment variable BACKEND_URL is not set");
    return json(500, "proxy_not_configured");
  }
  if (request.method !== "GET" && request.method !== "POST") {
    return json(405, "method_not_allowed");
  }

  const incoming = new URL(request.url);
  const target = new URL(incoming.pathname + incoming.search, base);

  let body: string | undefined;
  if (request.method === "POST") {
    body = await request.text();
    if (new TextEncoder().encode(body).length > MAX_BODY_BYTES) {
      return json(413, "input_too_large");
    }
  }

  try {
    const upstream = await fetch(target, {
      method: request.method,
      headers: { accept: "application/json", ...(body !== undefined ? { "content-type": "application/json" } : {}) },
      body,
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    return new Response(upstream.body, {
      status: upstream.status,
      headers: { "content-type": upstream.headers.get("content-type") ?? "application/json", "cache-control": "no-store" },
    });
  } catch (error) {
    console.error("proxy: backend request failed", { path: incoming.pathname, error: String(error) });
    return json(502, "backend_unreachable");
  }
}