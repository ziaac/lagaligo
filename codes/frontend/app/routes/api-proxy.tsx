import { forwardToBackend } from "~/proxy.server";
import type { Route } from "./+types/api-proxy";

export async function loader({ request }: Route.LoaderArgs) {
  return forwardToBackend(request);
}

export async function action({ request }: Route.ActionArgs) {
  return forwardToBackend(request);
}