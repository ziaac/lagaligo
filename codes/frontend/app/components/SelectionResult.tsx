import { useEffect, useState } from "react";
import { Link } from "react-router";
import { LontaraText } from "~/components/LontaraText";
import { OutOfScopeNotice } from "~/components/OutOfScopeNotice";
import { ReadingList } from "~/components/ReadingList";
import { SkeletonRows } from "~/components/Skeleton";
import { useLang, useT } from "~/i18n/context";
import { ApiError, decodeText, type DecodeWord } from "~/lib/api";
import { decodeTexts, readerHref, type ViewerWord } from "~/lib/viewer";


type State = { kind: "loading" } | { kind: "ok"; words: DecodeWord[] } | { kind: "error"; code: string };

/** Reads the Engine answer for the words of a selection, with the same endpoint as the Words and sentences page. */
export function useSelectionDecode(words: ViewerWord[]): { state: State; retry: () => void } {
  const texts = decodeTexts(words);
  const key = texts.join(" ");
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<State>({ kind: "loading" });
  useEffect(() => {
    if (!key) {
      setState({ kind: "ok", words: [] });
      return;
    }
    setState({ kind: "loading" });
    const controller = new AbortController();
    decodeText(key, controller.signal)
      .then((answer) => setState({ kind: "ok", words: answer.words }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        console.error("decode for the menu failed", error);
        setState({ kind: "error", code: error instanceof ApiError ? error.code : "network" });
      });
    return () => controller.abort();
  }, [key, attempt]);
  return { state, retry: () => setAttempt((n) => n + 1) };
}

/** The Engine readings of one word of the selection, shown with the components of the Words and sentences page. */
export function WordResult({ word, decoded }: { word: ViewerWord; decoded: DecodeWord | undefined }) {
  const t = useT();
  const lang = useLang();
  const reading = word.reading;
  if (word.kind === "mark") return <p className="muted">{t("viewer.mark.no_reading")}</p>;
  if (!reading?.decoded_text) return <p className="notice notice-oos">{t("viewer.reason.not_transcribed")}</p>;
  if (!decoded) return <p className="notice notice-warn">{t("viewer.result.missing")}</p>;
  const href = readerHref(lang, [word]);
  return (
    <div className="word-result">
      {reading.joined_with ? (
        <p className="split-note">
          <span className="field-label">{t("viewer.split.whole")}</span>
          <LontaraText text={reading.decoded_text} />
        </p>
      ) : null}
      {decoded.reason ? (
        <OutOfScopeNotice reason={decoded.reason} />
      ) : (
        <>
          <p className={decoded.order_is_fixed_rule_only ? "notice notice-fixed" : "notice notice-evidence"} role="note">
            {decoded.order_is_fixed_rule_only ? t("viewer.order.fixed") : t("viewer.order.evidence")}
          </p>
          <ReadingList word={decoded} />
          {href ? (
            <p className="muted">
              <Link to={href}>{t("viewer.result.full")}</Link>
            </p>
          ) : null}
        </>
      )}
    </div>
  );
}

export function SelectionSkeleton() {
  return <SkeletonRows rows={4} />;
}
