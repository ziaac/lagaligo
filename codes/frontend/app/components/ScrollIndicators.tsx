import { useEffect, useRef } from "react";
import { HIDE_AFTER_MS, coveredByLayer, scrollAfterDrag, scrollsAlong, thumbOf, visibleBox } from "~/lib/scrollbar";

type Axis = "x" | "y";

/** What the indicator needs to know about a scroller: the page itself or one element. */
interface Scroller {
  element: HTMLElement;
  isRoot: boolean;
}

/** The width of the track, which is also the grab area of the thumb. The bar inside it is 4 px. */
const TRACK = 12;
const INSET = 2;

/** The dimmed backdrop of an open menu or dialog, or null. While it is open only the indicator of what is inside it is drawn. */
function openLayer(): Element | null {
  return document.querySelector(".menu-backdrop");
}

function rootScroller(): Scroller {
  return { element: (document.scrollingElement ?? document.documentElement) as HTMLElement, isRoot: true };
}

/** The nearest element under the pointer that scrolls, or the page when it scrolls and none does. */
function scrollerUnder(target: EventTarget | null): Scroller | null {
  let node = target instanceof Element ? target : null;
  while (node && node !== document.body && node !== document.documentElement) {
    if (node instanceof HTMLElement) {
      const style = getComputedStyle(node);
      if (scrollsAlong(style.overflowY, node.clientHeight, node.scrollHeight) || scrollsAlong(style.overflowX, node.clientWidth, node.scrollWidth)) {
        return { element: node, isRoot: false };
      }
    }
    node = node.parentElement;
  }
  const root = rootScroller();
  return root.element.scrollHeight > root.element.clientHeight + 1 || root.element.scrollWidth > root.element.clientWidth + 1 ? root : null;
}

function measure(scroller: Scroller, axis: Axis) {
  const el = scroller.element;
  const rect = scroller.isRoot
    ? { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight }
    : el.getBoundingClientRect();
  const box = visibleBox(rect, window.innerWidth, window.innerHeight);
  const vertical = axis === "y";
  return {
    box,
    viewport: vertical ? el.clientHeight : el.clientWidth,
    content: vertical ? el.scrollHeight : el.scrollWidth,
    scroll: vertical ? el.scrollTop : el.scrollLeft,
    // The track runs along the edge of the visible part, and leaves room for the other track in the corner.
    track: (vertical ? box.height : box.width) - INSET * 2 - TRACK,
  };
}

/**
 * The thin scroll indicator that replaces the native scrollbar everywhere (the native one is hidden in the style sheet).
 * One layer for the whole app: it shows a 4 px bar at the edge of whatever scrolled or is under the mouse, fades after a
 * moment, and can be dragged. Wheel, touchpad, touch and keyboard scrolling are the browser's own and are not touched.
 * With reduced motion it appears and disappears without a fade (style sheet).
 */
export function ScrollIndicators() {
  const layer = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const root = layer.current;
    if (!root) return;
    const tracks: Record<Axis, HTMLElement> = { x: root.querySelector<HTMLElement>(".sb-x")!, y: root.querySelector<HTMLElement>(".sb-y")! };
    const thumbs: Record<Axis, HTMLElement> = { x: tracks.x.querySelector<HTMLElement>(".sb-thumb")!, y: tracks.y.querySelector<HTMLElement>(".sb-thumb")! };
    let current: Scroller | null = null;
    let timer: number | undefined;
    let frame = 0;
    // Dragging a thumb scrolls its scroller by the same share of its content.
    let drag: { axis: Axis; pointer: number; from: number; start: number; scroller: Scroller } | null = null;
    // The indicator stays while a thumb is dragged or under the mouse.
    const held = () => drag !== null || thumbs.x.matches(":hover") || thumbs.y.matches(":hover");

    const hide = () => {
      root.classList.remove("is-visible");
      current = null;
    };
    const schedule = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        if (held()) schedule();
        else hide();
      }, HIDE_AFTER_MS);
    };
    const place = () => {
      if (!current) return;
      // The manuscript behind an open menu still scrolls, but its indicator would be drawn in front of the menu.
      if (coveredByLayer(openLayer(), current.element)) {
        hide();
        return;
      }
      let any = false;
      for (const axis of ["x", "y"] as const) {
        const m = measure(current, axis);
        const thumb = thumbOf(m.viewport, m.content, m.scroll, m.track);
        const track = tracks[axis];
        const element = thumbs[axis];
        track.hidden = thumb === null;
        if (!thumb) continue;
        any = true;
        if (axis === "y") {
          track.style.left = `${m.box.right - TRACK - INSET}px`;
          track.style.top = `${m.box.top + INSET}px`;
          track.style.height = `${m.track}px`;
          element.style.height = `${thumb.size}px`;
          element.style.transform = `translateY(${thumb.offset}px)`;
        } else {
          track.style.left = `${m.box.left + INSET}px`;
          track.style.top = `${m.box.bottom - TRACK - INSET}px`;
          track.style.width = `${m.track}px`;
          element.style.width = `${thumb.size}px`;
          element.style.transform = `translateX(${thumb.offset}px)`;
        }
      }
      root.classList.toggle("is-visible", any);
    };
    const show = (scroller: Scroller) => {
      if (coveredByLayer(openLayer(), scroller.element)) {
        if (current) hide();
        return;
      }
      current = scroller;
      place();
      schedule();
    };

    // A scroll event does not bubble, so it is caught on the way down. `target` is the document for the page itself.
    const onScroll = (event: Event) => {
      const target = event.target;
      if (current && !drag) {
        const sameElement = target === current.element || (current.isRoot && target === document);
        if (sameElement) {
          place();
          schedule();
          return;
        }
      }
      if (drag) return;
      if (target === document) show(rootScroller());
      else if (target instanceof HTMLElement) show({ element: target, isRoot: false });
    };
    const onMove = (event: PointerEvent) => {
      if (event.pointerType !== "mouse" || drag) return;
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const found = scrollerUnder(event.target);
        if (found) show(found);
      });
    };
    const onResize = () => place();

    const onDown = (axis: Axis) => (event: PointerEvent) => {
      if (!current || event.button !== 0) return;
      event.preventDefault();
      const el = current.element;
      drag = { axis, pointer: axis === "y" ? event.clientY : event.clientX, from: event.pointerId, start: axis === "y" ? el.scrollTop : el.scrollLeft, scroller: current };
      (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
      root.classList.add("is-dragging");
    };
    const onDrag = (event: PointerEvent) => {
      if (!drag || event.pointerId !== drag.from) return;
      const m = measure(drag.scroller, drag.axis);
      const thumb = thumbOf(m.viewport, m.content, m.scroll, m.track);
      if (!thumb) return;
      const delta = (drag.axis === "y" ? event.clientY : event.clientX) - drag.pointer;
      const next = scrollAfterDrag(drag.start, delta, m.viewport, m.content, m.track, thumb.size);
      if (drag.axis === "y") drag.scroller.element.scrollTop = next;
      else drag.scroller.element.scrollLeft = next;
      current = drag.scroller;
      place();
    };
    const onUp = (event: PointerEvent) => {
      if (!drag || event.pointerId !== drag.from) return;
      drag = null;
      root.classList.remove("is-dragging");
      schedule();
    };
    const leave = () => schedule();

    const handlers: Array<[HTMLElement, string, EventListener]> = [];
    for (const axis of ["x", "y"] as const) {
      handlers.push([thumbs[axis], "pointerdown", onDown(axis) as EventListener]);
      handlers.push([thumbs[axis], "pointermove", onDrag as EventListener]);
      handlers.push([thumbs[axis], "pointerup", onUp as EventListener]);
      handlers.push([thumbs[axis], "pointercancel", onUp as EventListener]);
      handlers.push([thumbs[axis], "pointerleave", leave]);
    }
    for (const [element, name, handler] of handlers) element.addEventListener(name, handler);
    document.addEventListener("scroll", onScroll, { capture: true, passive: true });
    document.addEventListener("pointermove", onMove, { passive: true });
    window.addEventListener("resize", onResize);
    return () => {
      for (const [element, name, handler] of handlers) element.removeEventListener(name, handler);
      document.removeEventListener("scroll", onScroll, { capture: true });
      document.removeEventListener("pointermove", onMove);
      window.removeEventListener("resize", onResize);
      window.clearTimeout(timer);
      cancelAnimationFrame(frame);
    };
  }, []);
  return (
    <div ref={layer} className="sb-layer" aria-hidden="true">
      <div className="sb-track sb-y" hidden>
        <div className="sb-thumb">
          <span className="sb-bar" />
        </div>
      </div>
      <div className="sb-track sb-x" hidden>
        <div className="sb-thumb">
          <span className="sb-bar" />
        </div>
      </div>
    </div>
  );
}
