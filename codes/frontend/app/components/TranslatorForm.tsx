import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { InfoTip } from "~/components/InfoTip";
import { ModeSwitch } from "~/components/ModeSwitch";
import { useT } from "~/i18n/context";
import { MAX_CHARS, MAX_WORDS, type Mode, type Query, suggestedMode } from "~/lib/translate";

/** Real words of the lexicon, written with escapes so that no file encoding can change them. */
export const EXAMPLES: Record<Mode, string[]> = {
  latin: ["l\u00ea\u00f1ro\u00f1g", "b\u00f4ene", "w\u00e5rroe\u00f1g", "g\u00e2m\u0303p\u00e5"],
  lontara: ["\u1a12\u1a19\u1a0b\u1a1a", "\u1a05\u1a18\u1a0a\u1a19", "\u1a13\u1a1b\u1a11\u1a18", "\u1a01\u1a07\u1a1b"],
};

/**
 * The input of the translator: the direction, the text, examples, and a hint when the text does not fit the
 * direction. It does not run anything itself. It hands the query to the page, which puts it in the URL.
 */
export function TranslatorForm({ query, onSubmit }: { query: Query; onSubmit: (query: Query) => void }) {
  const t = useT();
  const [mode, setMode] = useState<Mode>(query.mode);
  const [text, setText] = useState(query.text);

  // The URL is the source of truth: a shared link or the back button replaces what is typed.
  useEffect(() => {
    setMode(query.mode);
    setText(query.text);
  }, [query.mode, query.text]);

  const hint = suggestedMode({ mode, text });
  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit({ mode, text });
  };

  return (
    <form className="translator-form" onSubmit={submit}>
      <ModeSwitch mode={mode} onChange={setMode} />
      <label className="field-label" htmlFor="translator-text">
        {t("translate.input.label")} <InfoTip text={t("translate.input.tip", { words: MAX_WORDS, chars: MAX_CHARS })} />
      </label>
      <textarea
        id="translator-text"
        className={mode === "lontara" ? "text-input lontara" : "text-input"}
        lang={mode === "lontara" ? "bug" : undefined}
        rows={3}
        value={text}
        spellCheck={false}
        autoComplete="off"
        placeholder={t(mode === "lontara" ? "translate.input.placeholder.lontara" : "translate.input.placeholder.latin")}
        onChange={(event) => setText(event.target.value)}
      />
      {hint ? (
        <p className="notice notice-warn" role="note">
          {t(hint === "lontara" ? "translate.hint.use_lontara" : "translate.hint.use_latin")}{" "}
          <button type="button" className="link-button" onClick={() => setMode(hint)}>
            {t("translate.hint.switch")}
          </button>
        </p>
      ) : null}
      <div className="form-row">
        <button type="submit" className="primary-button">
          {t("translate.submit")}
        </button>
        <span className="field-label">{t("translate.examples")}</span>
        <ul className="example-list">
          {EXAMPLES[mode].map((example) => (
            <li key={example}>
              <button
                type="button"
                className={mode === "lontara" ? "example-button lontara" : "example-button latin-chip"}
                lang={mode === "lontara" ? "bug" : undefined}
                onClick={() => onSubmit({ mode, text: example })}
              >
                {example}
              </button>
            </li>
          ))}
        </ul>
      </div>
    </form>
  );
}
