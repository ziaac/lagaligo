/**
 * The arithmetic of the thin scroll indicator that replaces the native scrollbar. Pure, so that it is tested without a
 * browser. Sizes are in CSS pixels along one axis.
 */

/** The thumb is never shorter than this, so that it can always be seen and grabbed. */
export const MIN_THUMB = 28;
/** The pointer must move this far before a press on the viewer becomes a drag, so that a click still selects a word. */
export const DRAG_THRESHOLD = 5;
/** How long the indicator stays after the last scroll or pointer move, in milliseconds. */
export const HIDE_AFTER_MS = 1100;

export interface Thumb {
  size: number;
  offset: number;
}

function clamp(value: number, low: number, high: number): number {
  return Math.min(Math.max(value, low), high);
}

/** The thumb of an axis, or null when the content fits (nothing to scroll, so nothing is drawn). */
export function thumbOf(viewport: number, content: number, scroll: number, track: number): Thumb | null {
  if (!(track > 0) || !(viewport > 0) || content <= viewport + 1) return null;
  const size = clamp(Math.round((track * viewport) / content), Math.min(MIN_THUMB, track), track);
  const maxScroll = content - viewport;
  const ratio = clamp(scroll / maxScroll, 0, 1);
  return { size, offset: Math.round((track - size) * ratio) };
}

/** The scroll position after the thumb was dragged by `delta` pixels from the position `start`. */
export function scrollAfterDrag(start: number, delta: number, viewport: number, content: number, track: number, thumbSize: number): number {
  const maxScroll = Math.max(0, content - viewport);
  const room = track - thumbSize;
  if (room <= 0 || maxScroll === 0) return start;
  return clamp(start + (delta * maxScroll) / room, 0, maxScroll);
}

/** Whether an element scrolls along an axis: its overflow allows it and its content is larger than its box. */
export function scrollsAlong(overflow: string, client: number, scrollSize: number): boolean {
  return (overflow === "auto" || overflow === "scroll") && scrollSize > client + 1;
}

/** The box of the indicator track for an element: its visible part in the viewport, inset by a small margin. */
export function visibleBox(rect: { left: number; top: number; right: number; bottom: number }, viewportWidth: number, viewportHeight: number) {
  const left = Math.max(rect.left, 0);
  const top = Math.max(rect.top, 0);
  const right = Math.min(rect.right, viewportWidth);
  const bottom = Math.min(rect.bottom, viewportHeight);
  return { left, top, right, bottom, width: Math.max(0, right - left), height: Math.max(0, bottom - top) };
}

/**
 * Whether a scroller is behind the layer of an open menu or dialog (the dimmed backdrop). Such a scroller still scrolls, but its
 * indicator is not drawn, because it would be drawn in front of the menu. `layer` is the backdrop, or null when none is open.
 */
export function coveredByLayer(layer: { contains(node: unknown): boolean } | null, element: unknown): boolean {
  return layer !== null && !layer.contains(element);
}