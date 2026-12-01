import { Link } from "react-router";
import { useLang, useT } from "~/i18n/context";

/** The logo, served from public/. A test checks that it equals assets/logo/la-galigo-logo.svg. */
export const LOGO_PATH = "/logo/la-galigo-logo.svg";

/** The home page: the logo in the centre, one sentence with its source, and two ways in. */
export default function Home() {
  const t = useT();
  const lang = useLang();
  return (
    <section className="home" aria-labelledby="home-title">
      <h1 id="home-title" className="home-logo">
        <img src={LOGO_PATH} alt={t("home.logo.alt")} width={480} height={128} />
      </h1>
      <p className="home-claim">{t("home.claim")}</p>
      <p className="home-source t-detail">{t("home.claim_source")}</p>
      <div className="home-actions">
        <Link className="primary-button" to={`/${lang}/letters`}>
          {t("home.letters")}
        </Link>
        <Link className="primary-button" to={`/${lang}/read`}>
          {t("home.reader")}
        </Link>
        <Link className="primary-button" to={`/${lang}/manuscript`}>
          {t("home.learn")}
        </Link>
      </div>
    </section>
  );
}
