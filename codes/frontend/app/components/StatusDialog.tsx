import { useEffect, useId, useRef, type KeyboardEvent } from "react";
import { HealthPanel } from "~/components/HealthPanel";
import { InfoTip } from "~/components/InfoTip";
import { useT } from "~/i18n/context";

const FOCUSABLE = "a[href], button:not([disabled]), [tabindex]:not([tabindex='-1'])";

/**
 * The status of the service in a dialog, opened from the footer. It reads /api/health only while open. Escape and the
 * close button close it; the caller gives the focus back to the opener. The focus stays inside while it is open.
 */
export function StatusDialog({ onClose }: { onClose: () => void }) {
  const t = useT();
  const titleId = useId();
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    panel.current?.querySelector<HTMLElement>(".dialog-close")?.focus();
  }, []);
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key !== "Tab" || !panel.current) return;
    const items = [...panel.current.querySelectorAll<HTMLElement>(FOCUSABLE)];
    if (items.length === 0) return;
    const [first, last] = [items[0], items[items.length - 1]];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };
  return (
    <div className="menu-backdrop" onClick={onClose}>
      <div
        ref={panel}
        className="status-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={onKeyDown}
        onClick={(event) => event.stopPropagation()}
      >
        <header className="menu-head">
          <h2 id={titleId}>
            {t("status.title")} <InfoTip text={t("status.tip")} />
          </h2>
          <button type="button" className="dialog-close link-button" onClick={onClose}>
            {t("viewer.menu.close")}
          </button>
        </header>
        <HealthPanel />
      </div>
    </div>
  );
}
