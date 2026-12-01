import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CLIENT_ADDR_HEADER, clientAddress, forwardToBackend, isAudioPath, isImagePath } from "~/proxy.server";

type Call = { url: string; init: RequestInit };

let calls: Call[] = [];
let answer: () => Response = () => new Response("{}", { headers: { "content-type": "application/json" } });

beforeEach(() => {
  calls = [];
  process.env.BACKEND_URL = "http://backend.test:8080";
  vi.stubGlobal("fetch", async (url: URL | string, init: RequestInit) => {
    calls.push({ url: String(url), init });
    return answer();
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
  answer = () => new Response("{}", { headers: { "content-type": "application/json" } });
});

function sent(): Record<string, string> {
  expect(calls).toHaveLength(1);
  return calls[0].init.headers as Record<string, string>;
}

describe("clientAddress", () => {
  it("takes the last entry of X-Forwarded-For, the one the reverse proxy added", () => {
    expect(clientAddress(new Headers({ "x-forwarded-for": "1.2.3.4, 203.0.113.7" }))).toBe("203.0.113.7");
    expect(clientAddress(new Headers({ "x-forwarded-for": "203.0.113.7" }))).toBe("203.0.113.7");
    expect(clientAddress(new Headers({ "x-forwarded-for": "evil, 2001:db8::1 " }))).toBe("2001:db8::1");
  });

  it("gives nothing for a missing header or a value that is not an address", () => {
    expect(clientAddress(new Headers())).toBeUndefined();
    expect(clientAddress(new Headers({ "x-forwarded-for": "" }))).toBeUndefined();
    expect(clientAddress(new Headers({ "x-forwarded-for": "1.2.3.4, not-an-address" }))).toBeUndefined();
    expect(clientAddress(new Headers({ "x-forwarded-for": "999.1.1.1" }))).toBeUndefined();
    expect(clientAddress(new Headers({ "x-forwarded-for": "1.2.3.4,," }))).toBe("1.2.3.4");
  });
});

describe("forwardToBackend", () => {
  it("sends the client address from X-Forwarded-For and never the client's own x-client-addr", async () => {
    await forwardToBackend(
      new Request("http://site.test/api/feedback", {
        method: "POST",
        body: "{}",
        headers: { "x-forwarded-for": "10.0.0.1, 203.0.113.7", [CLIENT_ADDR_HEADER]: "198.51.100.1", cookie: "a=b" },
      }),
    );
    const headers = sent();
    expect(headers[CLIENT_ADDR_HEADER]).toBe("203.0.113.7");
    expect(headers.cookie).toBeUndefined();
    expect(Object.keys(headers).sort()).toEqual(["accept", "content-type", CLIENT_ADDR_HEADER].sort());
  });

  it("sends no address header when no address is known, even if the client sent one", async () => {
    await forwardToBackend(new Request("http://site.test/api/health", { headers: { [CLIENT_ADDR_HEADER]: "198.51.100.1" } }));
    expect(sent()[CLIENT_ADDR_HEADER]).toBeUndefined();
  });

  it("keeps JSON answers uncached", async () => {
    answer = () => new Response("{}", { headers: { "content-type": "application/json", "cache-control": "public, max-age=999", etag: '"x"' } });
    const response = await forwardToBackend(new Request("http://site.test/api/manuscript/pages/p1"));
    expect(sent().accept).toBe("application/json");
    expect(response.headers.get("cache-control")).toBe("no-store");
    expect(response.headers.get("etag")).toBeNull();
  });

  it("passes the image with its type, etag and cache headers, and forwards If-None-Match", async () => {
    answer = () =>
      new Response(new Uint8Array([0xff, 0xd8, 0xff]), {
        headers: { "content-type": "image/jpeg", etag: '"abc"', "cache-control": "public, max-age=86400" },
      });
    const response = await forwardToBackend(
      new Request("http://site.test/api/manuscript/pages/nbg188-part1-p001/image?v=b595b29e5066", { headers: { "if-none-match": '"abc"' } }),
    );
    const headers = sent();
    expect(calls[0].url).toBe("http://backend.test:8080/api/manuscript/pages/nbg188-part1-p001/image?v=b595b29e5066");
    expect(headers.accept).not.toContain("json");
    expect(headers["if-none-match"]).toBe('"abc"');
    expect(response.status).toBe(200);
    expect(response.headers.get("content-type")).toBe("image/jpeg");
    expect(response.headers.get("etag")).toBe('"abc"');
    expect(response.headers.get("cache-control")).toBe("public, max-age=86400");
    expect(new Uint8Array(await response.arrayBuffer())).toEqual(new Uint8Array([0xff, 0xd8, 0xff]));
  });

  it("answers 304 for the image without a body", async () => {
    answer = () => new Response(null, { status: 304, headers: { etag: '"abc"', "cache-control": "public, max-age=86400" } });
    const response = await forwardToBackend(new Request("http://site.test/api/manuscript/pages/p1/image"));
    expect(response.status).toBe(304);
    expect(response.headers.get("etag")).toBe('"abc"');
    expect(await response.text()).toBe("");
  });

  it("does not forward If-None-Match for other paths", async () => {
    await forwardToBackend(new Request("http://site.test/api/health", { headers: { "if-none-match": '"abc"' } }));
    expect(sent()["if-none-match"]).toBeUndefined();
  });

  it("passes a clip as audio with its etag and cache headers, and forwards If-None-Match and Range", async () => {
    answer = () =>
      new Response(new Uint8Array([1, 2, 3]), {
        status: 206,
        headers: { "content-type": "audio/wav", etag: '"abc"', "cache-control": "public, max-age=86400", "content-range": "bytes 0-2/10", "accept-ranges": "bytes" },
      });
    const response = await forwardToBackend(
      new Request("http://site.test/api/letters/audio/ka_ae", { headers: { "if-none-match": '"abc"', range: "bytes=0-2", cookie: "lang=id" } }),
    );
    expect(calls[0].url).toBe("http://backend.test:8080/api/letters/audio/ka_ae");
    expect(sent()["if-none-match"]).toBe('"abc"');
    expect(sent()["range"]).toBe("bytes=0-2");
    expect(sent()["accept"]).toBe("audio/wav");
    expect(sent()["cookie"]).toBeUndefined();
    expect(response.status).toBe(206);
    expect(response.headers.get("content-type")).toBe("audio/wav");
    expect(response.headers.get("etag")).toBe('"abc"');
    expect(response.headers.get("cache-control")).toBe("public, max-age=86400");
    expect(response.headers.get("content-range")).toBe("bytes 0-2/10");
    expect(response.headers.get("accept-ranges")).toBe("bytes");
  });

  it("answers 304 for a clip without a body, and does not forward Range for other paths", async () => {
    answer = () => new Response(null, { status: 304, headers: { etag: '"abc"' } });
    const response = await forwardToBackend(new Request("http://site.test/api/letters/audio/ka_a"));
    expect(response.status).toBe(304);
    calls = [];
    await forwardToBackend(new Request("http://site.test/api/letters", { headers: { range: "bytes=0-2" } }));
    expect(sent()["range"]).toBeUndefined();
  });

  it("refuses a body over 8192 bytes before calling the backend", async () => {
    const response = await forwardToBackend(new Request("http://site.test/api/feedback", { method: "POST", body: "x".repeat(8193) }));
    expect(response.status).toBe(413);
    expect(calls).toHaveLength(0);
  });
});

describe("isImagePath", () => {
  it("matches only the image path of a page", () => {
    expect(isImagePath("/api/manuscript/pages/nbg188-part1-p001/image")).toBe(true);
    expect(isImagePath("/api/manuscript/pages/nbg188-part1-p001")).toBe(false);
    expect(isImagePath("/api/manuscript/pages/../image")).toBe(false);
    expect(isImagePath("/api/manuscript/pages/a/b/image")).toBe(false);
  });
});
describe("isAudioPath", () => {
  it("matches only the clip of a key, never a path with a slash, a dot or a capital", () => {
    expect(isAudioPath("/api/letters/audio/ka_ae")).toBe(true);
    expect(isAudioPath("/api/letters/audio/ngka_a")).toBe(true);
    for (const bad of ["/api/letters/audio/", "/api/letters/audio/..", "/api/letters/audio/ka_a.wav", "/api/letters/audio/KA_A", "/api/letters/audio/ka_a/x", "/api/letters", "/api/letters/audio/%2e%2e"]) {
      expect(isAudioPath(bad), bad).toBe(false);
    }
  });
});