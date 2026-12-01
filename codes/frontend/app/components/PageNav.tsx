import { useEffect, useId, useState, type FormEvent } from "react";
import { Link } from "react-router";
import { InfoTip } from "~/components/InfoTip";
import { useLang, useT } from "~/i18n/context";
import { neighbours, pageHref, typedPage } from "~/lib/volume";

/**
 * The way through the pages of the volume: the page before, the number of this page that can be changed, and the page after.
 * A number outside the volume is refused with a short line, not with a dialog. The arrow keys are explained in the (i).
 */
export function PageNav({ n, total, onGo }: { n: number; total: number; onGo: (n: number) => void }) {
  const t = useT();
  const lang = useLang();
  const inputId = useId();
  const [text, setText] = useState(String(n));
  const [wrong, setWrong] = useState(false);
  useEffect(() => {
    setText(String(n));
    setWrong(false);
  }, [n]);
  const { previous, next } = neighbours(n, total);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    const to = typedPage(text, total);
    if (to === null) {
      setWrong(true);
      return;
    }
    setWrong(false);
    if (to !== n) onGo(to);
  };
  return (
    <nav className="page-nav" aria-label={t("viewer.nav.label")}>
      {previous !== null ? (
        <Link className="mode-option page-nav-step" to={pageHref(lang, previous)} rel="prev">
          {t("viewer.nav.previous")}
        </Link>
      ) : (
        <span className="mode-option page-nav-step is-disabled" aria-disabled="true">
          {t("viewer.nav.previous")}
        </span>
      )}
      <form className="page-nav-form" onSubmit={submit}>
        <label className="field-label" htmlFor={inputId}>
          {t("viewer.nav.number")}
        </label>
        <input
          id={inputId}
          className="text-input page-nav-input"
          inputMode="numeric"
          autoComplete="off"
          value={text}
          aria-invalid={wrong}
          aria-describedby={wrong ? `${inputId}-wrong` : undefined}
          onChange={(event) => setText(event.target.value)}
        />
        <span className="t-detail">{t("viewer.nav.of_total", { total })}</span>
        <button type="submit" className="mode-option">
          {t("viewer.nav.go")}
        </button>
      </form>
      {next !== null ? (
        <Link className="mode-option page-nav-step" to={pageHref(lang, next)} rel="next">
          {t("viewer.nav.next")}
        </Link>
      ) : (
        <span className="mode-option page-nav-step is-disabled" aria-disabled="true">
          {t("viewer.nav.next")}
        </span>
      )}
      <InfoTip text={t("viewer.nav.tip")} />
      {wrong ? (
        <p id={`${inputId}-wrong`} className="t-detail page-nav-wrong" role="status">
          {t("viewer.nav.invalid", { total })}
        </p>
      ) : null}
    </nav>
  );
}
