import { matchRoutes, type RouteObject } from "react-router";
import { describe, expect, it } from "vitest";
import routes, { LANG_PAGES } from "./routes";

type Config = { path?: string; index?: boolean; file: string; children?: Config[] };

function toObjects(config: Config[]): RouteObject[] {
  return config.map((r) => ({ path: r.path, index: r.index, handle: r.file, children: r.children ? toObjects(r.children) : undefined }) as RouteObject);
}

const tree = toObjects(routes as unknown as Config[]);
const fileOf = (path: string) => matchRoutes(tree, path)?.at(-1)?.route.handle as string | undefined;

describe("routes", () => {
  it("sends every backend path to the proxy, also when a page has the same name", () => {
    const apiPaths = [
      "/api/health",
      "/api/encode",
      "/api/decode",
      "/api/feedback",
      "/api/manuscript",
      "/api/manuscript/pages/nbg188-part1-p001",
      "/api/manuscript/pages/nbg188-part1-p001/text",
      "/api/manuscript/pages/nbg188-part1-p001/image",
      ...LANG_PAGES.map((page) => `/api/${page}`),
    ];
    for (const path of apiPaths) expect(fileOf(path), path).toBe("routes/api-proxy.tsx");
  });

  it("serves the pages in both languages", () => {
    for (const lang of ["en", "id"]) {
      expect(fileOf(`/${lang}`)).toBe("routes/home.tsx");
      for (const page of LANG_PAGES) expect(fileOf(`/${lang}/${page}`), page).toBe(`routes/${page}.tsx`);
    }
  });
});
