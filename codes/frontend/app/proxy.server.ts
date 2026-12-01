const MAX_BODY_BYTES = 8 * 1024;
const TIMEOUT_MS = 10_000;

/** The header the backend reads as the client address (only when it is told to trust it). */
export const CLIENT_ADDR_HEADER = "x-client-addr";

/** The only path whose answer is not JSON: the image of a manuscript page. */
const IMAGE_PATH = /^\/api\/manuscript\/pages\/[a-z0-9-]{1,40}\/image$/;

const IPV4 = /^(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}$/;
const IPV6 = /^[0-9a-f:.]{2,45}$/i;

function json(status: number, code: string): Response {
  return new Response(JSON.stringify({ error: { code } }), {
    status,
    headers: { "content-type": "application/json" },
  });
}

/**
 * The client address as the reverse proxy in front of this server saw it.
 * The reverse proxy appends the address it saw to X-Forwarded-For, so the last entry is the only one that the
 * client cannot choose. Earlier entries are ignored. A value that is not an address gives undefined.
 */
export function clientAddress(headers: Headers): string | undefined {
  const forwarded = headers.get("x-forwarded-for");
  if (!forwarded) {
    return undefined;
  }
  const last = forwarded.split(",").map((part) => part.trim()).filter((part) => part.length > 0).pop();
  if (!last) {
    return undefined;
  }
  return IPV4.test(last) || (last.includes(":") && IPV6.test(last)) ? last : undefined;
}

export function isImagePath(pathname: string): boolean {
  return IMAGE_PATH.test(pathname);
}

/** The other path whose answer is not JSON: the clip of a syllable. The key is lower case letters and an underscore. */
const AUDIO_PATH = /^\/api\/letters\/audio\/[a-z_]{1,16}$/;

export function isAudioPath(pathname: string): boolean {
  return AUDIO_PATH.test(pathname);
}

/**
 * Forwards /api/* to the backend over the internal network.
 * Only the method, path, query, a small JSON body, and the client address (from X-Forwarded-For, see
 * clientAddress) are forwarded. Cookies, authorization headers, and any client value of x-client-addr are never
 * forwarded. The image path also forwards If-None-Match and returns the cache headers of the backend.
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
  const audio = request.method === "GET" && isAudioPath(incoming.pathname);
  const image = request.method === "GET" && isImagePath(incoming.pathname);
  const binary = image || audio;

  let body: string | undefined;
  if (request.method === "POST") {
    body = await request.text();
    if (new TextEncoder().encode(body).length > MAX_BODY_BYTES) {
      return json(413, "input_too_large");
    }
  }

  const headers: Record<string, string> = { accept: image ? "image/jpeg, image/png, image/webp" : audio ? "audio/wav" : "application/json" };
  if (body !== undefined) {
    headers["content-type"] = "application/json";
  }
  const address = clientAddress(request.headers);
  if (address) {
    headers[CLIENT_ADDR_HEADER] = address;
  }
  if (binary) {
    const etag = request.headers.get("if-none-match");
    if (etag) {
      headers["if-none-match"] = etag;
    }
  }
  if (audio) {
    // A browser may ask for a part of a clip.
    const range = request.headers.get("range");
    if (range) {
      headers["range"] = range;
    }
  }

  try {
    const upstream = await fetch(target, {
      method: request.method,
      headers,
      body,
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    const out = new Headers({ "cache-control": "no-store" });
    const type = upstream.headers.get("content-type");
    out.set("content-type", type ?? "application/json");
    if (binary) {
      for (const name of audio ? ["cache-control", "etag", "content-range", "accept-ranges"] : ["cache-control", "etag"]) {
        const value = upstream.headers.get(name);
        if (value) {
          out.set(name, value);
        }
      }
      if (upstream.status === 304) {
        out.delete("content-type");
        return new Response(null, { status: 304, headers: out });
      }
    }
    return new Response(upstream.body, { status: upstream.status, headers: out });
  } catch (error) {
    console.error("proxy: backend request failed", { path: incoming.pathname, error: String(error) });
    return json(502, "backend_unreachable");
  }
}
