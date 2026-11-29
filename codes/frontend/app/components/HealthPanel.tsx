import { useEffect, useState } from "react";
import { InfoTip } from "~/components/InfoTip";
import { SkeletonRows } from "~/components/Skeleton";
import { useT } from "~/i18n/context";

type Health = {
  status: string;
  service_version: string;
  engine_version: string;
  build_id: string;
  schema_version: string | null;
  db: string;
  lexicon?: { entries: number; readings: number } | null;
};

type State = { kind: "loading" } | { kind: "done"; health: Health } | { kind: "error" };

export function HealthPanel() {
  const t = useT();
  const [state, setState] = useState<State>({ kind: "loading" });

  useEffect(() => {
    const controller = new AbortController();
    fetch("/api/health", { signal: controller.signal, headers: { accept: "application/json" } })
      .then(async (response) => {
        // The backend answers 503 with a JSON body when the database is down. Read it as well.
        const health = (await response.json()) as Health;
        if (typeof health.status !== "string") throw new Error("unexpected body");
        setState({ kind: "done", health });
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("health request failed", error);
        setState({ kind: "error" });
      });
    return () => controller.abort();
  }, []);

  return (
    <section className="panel" aria-live="polite">
      <h2>
        {t("status.title")} <InfoTip text={t("status.tip")} />
      </h2>
      {state.kind === "loading" && <SkeletonRows rows={5} />}
      {state.kind === "error" && <p className="status status-bad">{t("status.error")}</p>}
      {state.kind === "done" && (
        <>
          <p className={state.health.status === "ok" ? "status status-ok" : "status status-bad"}>
            {state.health.status === "ok" ? t("status.ok") : t("status.db_unavailable")}
          </p>
          <dl className="facts">
            <dt>{t("status.field.backend")}</dt>
            <dd>{state.health.service_version}</dd>
            <dt>{t("status.field.engine")}</dt>
            <dd>{state.health.engine_version}</dd>
            <dt>{t("status.field.build")}</dt>
            <dd>{state.health.build_id}</dd>
            <dt>{t("status.field.schema")}</dt>
            <dd>{state.health.schema_version ?? t("status.value.none")}</dd>
            <dt>{t("status.field.lexicon")}</dt>
            <dd>
              {state.health.lexicon && state.health.lexicon.entries > 0
                ? t("status.value.lexicon", { entries: state.health.lexicon.entries, readings: state.health.lexicon.readings })
                : t("status.value.lexicon_empty")}
            </dd>
            <dt>{t("status.field.database")}</dt>
            <dd>{state.health.db === "ok" ? t("status.value.db_ok") : t("status.value.db_down")}</dd>
          </dl>
        </>
      )}
    </section>
  );
}