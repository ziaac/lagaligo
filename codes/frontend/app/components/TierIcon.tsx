import { useId, useState, type FocusEvent, type KeyboardEvent, type PointerEvent } from "react";
import { useT } from "~/i18n/context";
import type { Tier } from "~/lib/api";
import { tierKey, tierTipKey } from "~/lib/reasons";

/**
 * The tier of a result as a small icon. Its meaning (the tier name and the explanation, plus an optional note) shows
 * on hover (a mouse), on keyboard focus, and on a tap (which toggles it), and is the accessible name of the button.
 * Escape closes it. All of it is one state, so a tap on an open icon closes it. It shows the tier it receives and
 * never computes one. The shapes are the same as on the manuscript page (`WordMarker`).
 */
export function TierIcon({ tier, note }: { tier: Tier; note?: string }) {
  const t = useT();
  const id = useId();
  const [open, setOpen] = useState(false);
  const text = [`${t(tierKey(tier))}: ${t(tierTipKey(tier))}`, note].filter(Boolean).join(" ");
  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    if (event.key === "Escape") setOpen(false);
  };
  // A touch tap also sends mouse events. Only a real mouse opens the meaning by hovering.
  const onPointerEnter = (event: PointerEvent<HTMLElement>) => {
    if (event.pointerType === "mouse") setOpen(true);
  };
  const onPointerLeave = (event: PointerEvent<HTMLElement>) => {
    if (event.pointerType === "mouse") setOpen(false);
  };
  // Keyboard focus opens it. A focus that comes from a mouse click or a tap does not (the click toggles it).
  const onFocus = (event: FocusEvent<HTMLButtonElement>) => {
    if (event.currentTarget.matches(":focus-visible")) setOpen(true);
  };
  return (
    <span className={open ? "tier-icon is-open" : "tier-icon"} onPointerEnter={onPointerEnter} onPointerLeave={onPointerLeave}>
      <button
        type="button"
        className={`tier-icon-button tier-${tier}`}
        data-tier={tier}
        aria-label={text}
        aria-describedby={id}
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        onFocus={onFocus}
        onBlur={() => setOpen(false)}
        onKeyDown={onKeyDown}
      >
        <span className="tier-mark" aria-hidden="true" />
      </button>
      <span role="tooltip" id={id} className="info-tip-body tier-icon-body">
        {text}
      </span>
    </span>
  );
}
