import { Breadcrumbs } from "~/components/Breadcrumbs";
import { HealthPanel } from "~/components/HealthPanel";
import { useT } from "~/i18n/context";

export default function Home() {
  const t = useT();
  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home") }]} />
      <h1>{t("home.title")}</h1>
      <HealthPanel />
    </>
  );
}