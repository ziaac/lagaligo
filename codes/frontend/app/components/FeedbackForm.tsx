import { useId, useState, type FormEvent } from "react";
import { CharCounter } from "~/components/CharCounter";
import { ContextChip } from "~/components/ContextChip";
import { InfoTip } from "~/components/InfoTip";
import { KindSwitch } from "~/components/KindSwitch";
import { useLang, useT } from "~/i18n/context";
import type { MessageKey } from "~/i18n";
import {
  buildFeedbackRequest,
  checkForm,
  sendFeedback,
  type ContextSummary,
  type FeedbackContext,
  type FeedbackErrorCode,
  type FeedbackKind,
} from "~/lib/feedback";
import { CONTACT_MAX_CHARS, MESSAGE_MAX_CHARS, MESSAGE_MIN_CHARS } from "~/lib/limits";

/** What the form knows about the place an entry refers to. */
export type ContextState =
  | { kind: "none" }
  | { kind: "loading" }
  | { kind: "ok"; context: FeedbackContext; summary: ContextSummary }
  | { kind: "missing" }
  | { kind: "unavailable" };

type Status = { kind: "editing" } | { kind: "sending" } | { kind: "done" } | { kind: "error"; code: FeedbackErrorCode; retryAfterSeconds?: number };

const MESSAGE_FIELD_CODES: FeedbackErrorCode[] = ["message_too_short", "message_too_long", "invalid_message"];

function errorText(t: ReturnType<typeof useT>, code: FeedbackErrorCode, retryAfterSeconds?: number): string {
  const key = `feedback.error.${code}` as MessageKey;
  return t(key, {
    min: MESSAGE_MIN_CHARS,
    max: code === "invalid_contact" ? CONTACT_MAX_CHARS : MESSAGE_MAX_CHARS,
    minutes: Math.max(1, Math.ceil((retryAfterSeconds ?? 0) / 60)),
  });
}

/**
 * The one feedback form. It sends kind, text, an optional contact, the language and an optional context (ids only),
 * plus a hidden honeypot. The typed text stays when sending fails. Nothing goes into the URL.
 */
export function FeedbackForm({ initialKind, contextState }: { initialKind: FeedbackKind; contextState: ContextState }) {
  const t = useT();
  const lang = useLang();
  const ids = { kind: useId(), message: useId(), counter: useId(), contact: useId(), error: useId() };
  const [kind, setKind] = useState<FeedbackKind>(initialKind);
  const [message, setMessage] = useState("");
  const [contact, setContact] = useState("");
  const [website, setWebsite] = useState("");
  const [contextRemoved, setContextRemoved] = useState(false);
  const [status, setStatus] = useState<Status>({ kind: "editing" });

  const context = contextState.kind === "ok" && !contextRemoved ? contextState.context : undefined;
  const count = [...message.trim()].length;
  const error = status.kind === "error" ? status : undefined;
  const messageInvalid = !!error && MESSAGE_FIELD_CODES.includes(error.code);
  const contactInvalid = error?.code === "invalid_contact";

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (status.kind === "sending") return;
    const form = { kind, message, contact, lang, context, website };
    const problem = checkForm(form);
    if (problem) {
      setStatus({ kind: "error", code: problem });
      return;
    }
    setStatus({ kind: "sending" });
    const result = await sendFeedback(buildFeedbackRequest(form));
    if (result.kind === "received") {
      setMessage("");
      setContact("");
      setWebsite("");
      setContextRemoved(true);
      setStatus({ kind: "done" });
    } else {
      setStatus({ kind: "error", code: result.code, retryAfterSeconds: result.retryAfterSeconds });
    }
  };

  if (status.kind === "done") {
    return (
      <div className="feedback-form">
        <p className="notice notice-evidence" role="status">
          {t("feedback.done.title")}
        </p>
        <div className="form-row">
          <button type="button" className="primary-button" onClick={() => setStatus({ kind: "editing" })}>
            {t("feedback.done.again")}
          </button>
        </div>
      </div>
    );
  }

  return (
    <form className="feedback-form" onSubmit={submit} noValidate>
      <span className="field-label" id={ids.kind}>
        {t("feedback.kind.label")} <InfoTip text={t("feedback.kind.tip")} />
      </span>
      <KindSwitch kind={kind} onChange={setKind} labelId={ids.kind} />

      {contextState.kind !== "none" ? (
        <div className="feedback-field">
          <span className="field-label">{t("feedback.context.label")}</span>
          {contextState.kind === "loading" ? <span className="skeleton-bar skeleton-chip" aria-hidden="true" /> : null}
          {contextState.kind === "ok" && !contextRemoved ? (
            <ContextChip summary={contextState.summary} onRemove={() => setContextRemoved(true)} />
          ) : null}
          {contextState.kind === "ok" && contextRemoved ? <p className="muted">{t("feedback.context.removed")}</p> : null}
          {contextState.kind === "missing" ? <p className="notice notice-warn">{t("feedback.context.missing")}</p> : null}
          {contextState.kind === "unavailable" ? <p className="notice notice-warn">{t("feedback.context.unavailable")}</p> : null}
        </div>
      ) : null}

      <div className="feedback-field">
        <label className="field-label" htmlFor={ids.message}>
          {t("feedback.message.label")} <InfoTip text={t("feedback.message.tip", { min: MESSAGE_MIN_CHARS, max: MESSAGE_MAX_CHARS })} />
        </label>
        <textarea
          id={ids.message}
          className="text-input"
          rows={6}
          value={message}
          maxLength={MESSAGE_MAX_CHARS}
          aria-invalid={messageInvalid || undefined}
          aria-describedby={messageInvalid ? `${ids.counter} ${ids.error}` : ids.counter}
          onChange={(event) => setMessage(event.target.value)}
        />
        <CharCounter id={ids.counter} count={count} min={MESSAGE_MIN_CHARS} max={MESSAGE_MAX_CHARS} />
      </div>

      <div className="feedback-field">
        <label className="field-label" htmlFor={ids.contact}>
          {t("feedback.contact.label")} <InfoTip text={t("feedback.contact.tip", { max: CONTACT_MAX_CHARS })} />
        </label>
        <input
          id={ids.contact}
          className="text-input"
          type="text"
          autoComplete="off"
          maxLength={CONTACT_MAX_CHARS}
          value={contact}
          aria-invalid={contactInvalid || undefined}
          aria-describedby={contactInvalid ? ids.error : undefined}
          onChange={(event) => setContact(event.target.value)}
        />
      </div>

      {/* The honeypot: hidden from sight, from the keyboard and from screen readers. */}
      <div className="hp-field" aria-hidden="true">
        <label htmlFor="feedback-website">{t("feedback.honeypot.label")}</label>
        <input id="feedback-website" name="website" type="text" tabIndex={-1} autoComplete="off" value={website} onChange={(event) => setWebsite(event.target.value)} />
      </div>

      {error ? (
        <div className="notice notice-oos" role="alert" id={ids.error}>
          <strong>{t("feedback.error.title")}</strong>
          <p className="notice-text">{errorText(t, error.code, error.retryAfterSeconds)}</p>
        </div>
      ) : null}

      <div className="form-row">
        <button
          type="submit"
          className="primary-button"
          disabled={status.kind === "sending"}
          aria-busy={status.kind === "sending" || undefined}
          aria-label={status.kind === "sending" ? t("feedback.submit") : undefined}
        >
          {status.kind === "sending" ? <span className="skeleton-bar button-skeleton" aria-hidden="true" /> : t("feedback.submit")}
        </button>
      </div>
    </form>
  );
}
