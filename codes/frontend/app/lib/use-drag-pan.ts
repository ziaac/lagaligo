import { type RefObject, useEffect } from "react";
import { DRAG_THRESHOLD } from "./scrollbar";

/**
 * Lets a mouse or pen move a scrolling frame by dragging it (the cursor is a hand, a closed hand while dragging). A press that
 * moves less than a few pixels is still a click, so a word can be selected. A drag that ended on a word does not click it.
 * Touch is left to the browser, which already pans a scrolling frame with a finger. The wheel, the touchpad and the keyboard
 * scroll the frame as they always did.
 */
export function useDragPan(frame: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const el = frame.current;
    if (!el) return;
    let press: { pointer: number; x: number; y: number; left: number; top: number } | null = null;
    let dragging = false;
    const stopClick = (event: Event) => {
      event.preventDefault();
      event.stopPropagation();
    };
    const onDown = (event: PointerEvent) => {
      if (event.pointerType === "touch" || event.button !== 0) return;
      press = { pointer: event.pointerId, x: event.clientX, y: event.clientY, left: el.scrollLeft, top: el.scrollTop };
      dragging = false;
    };
    const onMove = (event: PointerEvent) => {
      if (!press || event.pointerId !== press.pointer) return;
      const dx = event.clientX - press.x;
      const dy = event.clientY - press.y;
      if (!dragging) {
        if (Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
        dragging = true;
        el.setPointerCapture(event.pointerId);
        el.classList.add("is-grabbing");
      }
      el.scrollLeft = press.left - dx;
      el.scrollTop = press.top - dy;
    };
    const onUp = (event: PointerEvent) => {
      if (!press || event.pointerId !== press.pointer) return;
      const was = dragging;
      press = null;
      dragging = false;
      el.classList.remove("is-grabbing");
      if (el.hasPointerCapture(event.pointerId)) el.releasePointerCapture(event.pointerId);
      if (was) {
        // The click that follows a drag is not a click on a word.
        el.addEventListener("click", stopClick, { capture: true, once: true });
        window.setTimeout(() => el.removeEventListener("click", stopClick, { capture: true }), 0);
      }
    };
    // The browser would start dragging the picture itself, which cancels the pointer and pans nothing.
    const noNativeDrag = (event: Event) => event.preventDefault();
    el.addEventListener("dragstart", noNativeDrag);
    const noSelect = (event: Event) => {
      if (dragging) event.preventDefault();
    };
    el.addEventListener("selectstart", noSelect);
    el.addEventListener("pointerdown", onDown);
    el.addEventListener("pointermove", onMove);
    el.addEventListener("pointerup", onUp);
    el.addEventListener("pointercancel", onUp);
    return () => {
      el.removeEventListener("dragstart", noNativeDrag);
      el.removeEventListener("selectstart", noSelect);
      el.removeEventListener("pointerdown", onDown);
      el.removeEventListener("pointermove", onMove);
      el.removeEventListener("pointerup", onUp);
      el.removeEventListener("pointercancel", onUp);
    };
  }, [frame]);
}
