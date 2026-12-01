import { type RouteConfig, index, route } from "@react-router/dev/routes";

const PROXY = "routes/api-proxy.tsx";

/** The pages under /:lang. Used below and by the route test. */
export const LANG_PAGES = ["read", "letters", "manuscript", "disclaimer", "privacy", "feedback"] as const;
/** Pages that were renamed. Each answers with a permanent redirect to the new page and keeps the query (shared links). */
export const RETIRED_PAGES = { translate: "read" } as const;

/**
 * Without a static route, a path such as /api/feedback would match /:lang/feedback (with lang = "api"), because
 * React Router ranks a dynamic plus a static segment above a splat. So every page name gets a static /api/<name>
 * route to the proxy. "manuscript" is an API path that the viewer page will share. The route test checks this.
 */
export const API_NAMES_SHARED_WITH_PAGES = [...new Set([...LANG_PAGES, ...Object.keys(RETIRED_PAGES), "manuscript"])];

export default [
  index("routes/root-redirect.tsx"),
  route("api/*", PROXY),
  ...API_NAMES_SHARED_WITH_PAGES.map((name) => route(`api/${name}`, PROXY, { id: `api-${name}` })),
  route(":lang", "routes/lang-layout.tsx", [index("routes/home.tsx"), ...LANG_PAGES.map((page) => route(page, `routes/${page}.tsx`)),
    // One page of the manuscript volume. /:lang/manuscript is page 1.
    route("manuscript/:n", "routes/manuscript.tsx", { id: "manuscript-page" }),
    route("translate", "routes/translate-redirect.tsx"),
  ]),
] satisfies RouteConfig;
