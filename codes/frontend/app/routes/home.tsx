import { Link } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { HealthPanel } from "~/components/HealthPanel";
import { useLang, useT } from "~/i18n/context";

export default function Home() {
  const t = useT();
  const lang = useLang();
  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home") }]} />
      <h1>{t("home.title")}</h1>
      <div className="form-row">
        <Link className="primary-button" to={`/${lang}/manuscript`}>
          {t("home.viewer")}
        </Link>
        <Link className="primary-button" to={`/${lang}/translate`}>
          {t("home.cta")}
        </Link>
      </div>
      <HealthPanel />
    </>
  );
}