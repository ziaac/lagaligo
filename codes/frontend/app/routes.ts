import { type RouteConfig, index, route } from "@react-router/dev/routes";

export default [
  index("routes/root-redirect.tsx"),
  route("api/*", "routes/api-proxy.tsx"),
  route(":lang", "routes/lang-layout.tsx", [index("routes/home.tsx"), route("translate", "routes/translate.tsx")]),
] satisfies RouteConfig;