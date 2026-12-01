/** Tests of the thin scroll indicator: its arithmetic and the rules of the style sheet that hide the native scrollbars. */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DRAG_THRESHOLD, MIN_THUMB, coveredByLayer, scrollAfterDrag, scrollsAlong, thumbOf, visibleBox } from "./scrollbar";

const css = readFileSync(new URL("../app.css", import.meta.url), "utf8");

describe("the thumb", () => {
  it("is drawn only when the content is larger than the box", () => {
    expect(thumbOf(500, 500, 0, 480)).toBeNull();
    expect(thumbOf(500, 400, 0, 480)).toBeNull();
    expect(thumbOf(500, 1000, 0, 480)).not.toBeNull();
    expect(thumbOf(0, 1000, 0, 480)).toBeNull();
    expect(thumbOf(500, 1000, 0, 0)).toBeNull();
  });

  it("has the share of the box in the content, and never less than the minimum", () => {
    expect(thumbOf(500, 1000, 0, 400)).toEqual({ size: 200, offset: 0 });
    expect(thumbOf(500, 100000, 0, 400)?.size).toBe(MIN_THUMB);
  });

  it("moves along the track with the scroll position, from the start to the end", () => {
    expect(thumbOf(500, 1000, 0, 400)?.offset).toBe(0);
    expect(thumbOf(500, 1000, 250, 400)?.offset).toBe(100);
    expect(thumbOf(500, 1000, 500, 400)?.offset).toBe(200);
    // an overscroll (a rubber band) does not push the thumb out of the track
    expect(thumbOf(500, 1000, 700, 400)?.offset).toBe(200);
    expect(thumbOf(500, 1000, -30, 400)?.offset).toBe(0);
  });

  it("is never larger than a short track", () => {
    expect(thumbOf(500, 100000, 0, 10)?.size).toBe(10);
  });
});

describe("dragging the thumb", () => {
  it("scrolls by the same share of the content, and stays inside the content", () => {
    // the track is 400, the thumb 200, so 200 px of drag cover the 500 px of scroll that the content has
    expect(scrollAfterDrag(0, 100, 500, 1000, 400, 200)).toBe(250);
    expect(scrollAfterDrag(0, 200, 500, 1000, 400, 200)).toBe(500);
    expect(scrollAfterDrag(0, 900, 500, 1000, 400, 200)).toBe(500);
    expect(scrollAfterDrag(300, -900, 500, 1000, 400, 200)).toBe(0);
  });

  it("keeps the position when nothing can move", () => {
    expect(scrollAfterDrag(40, 50, 500, 500, 400, 200)).toBe(40);
    expect(scrollAfterDrag(40, 50, 500, 1000, 200, 200)).toBe(40);
  });

  it("is the inverse of the thumb position", () => {
    const thumb = thumbOf(500, 1000, 250, 400)!;
    expect(scrollAfterDrag(250, 0, 500, 1000, 400, thumb.size)).toBe(250);
    const dragged = scrollAfterDrag(250, 50, 500, 1000, 400, thumb.size);
    expect(thumbOf(500, 1000, dragged, 400)?.offset).toBe(thumb.offset + 50);
  });
});

describe("what scrolls", () => {
  it("is an element whose overflow allows it and whose content is larger", () => {
    expect(scrollsAlong("auto", 100, 300)).toBe(true);
    expect(scrollsAlong("scroll", 100, 300)).toBe(true);
    expect(scrollsAlong("hidden", 100, 300)).toBe(false);
    expect(scrollsAlong("visible", 100, 300)).toBe(false);
    expect(scrollsAlong("auto", 100, 100)).toBe(false);
  });

  it("has a box that is cut at the edges of the window", () => {
    expect(visibleBox({ left: -50, top: -20, right: 300, bottom: 900 }, 400, 800)).toEqual({ left: 0, top: 0, right: 300, bottom: 800, width: 300, height: 800 });
    expect(visibleBox({ left: 500, top: 0, right: 600, bottom: 10 }, 400, 800).width).toBe(0);
  });

  it("needs a movement of a few pixels before a press on the viewer is a drag", () => {
    expect(DRAG_THRESHOLD).toBeGreaterThanOrEqual(3);
  });
});

describe("the style sheet", () => {
  it("hides the native scrollbar everywhere, in both ways that browsers know", () => {
    expect(css).toMatch(/html, body, \* \{ scrollbar-width: none; \}/);
    expect(css).toMatch(/\*::-webkit-scrollbar \{ display: none;/);
  });

  it("draws a bar of 4 px with rounded corners in the muted colour", () => {
    expect(css).toMatch(/\.sb-y \.sb-bar \{[^}]*width: 4px;/);
    expect(css).toMatch(/\.sb-x \.sb-bar \{[^}]*height: 4px;/);
    expect(css).toMatch(/\.sb-bar \{[^}]*border-radius: 2px;/);
    expect(css).toMatch(/--sb-bar: var\(--muted\)/);
  });

  it("fades, and does not fade when the person asks for reduced motion", () => {
    expect(css).toMatch(/\.sb-track \{[^}]*transition: opacity/);
    expect(css).toMatch(/prefers-reduced-motion: reduce\) \{\s*\.sb-track, \.sb-layer\.is-visible \.sb-track \{ transition: none; \}/);
  });

  it("gives the viewer a hand cursor and a closed hand while it is dragged, and keeps the focus ring", () => {
    expect(css).toMatch(/\.ms-frame \{ cursor: grab;/);
    expect(css).toMatch(/\.ms-frame\.is-grabbing \{ cursor: grabbing;/);
    expect(css).toMatch(/\.ms-frame:focus-visible \{ outline: 2px solid var\(--accent\)/);
    expect(css).toMatch(/:focus-visible \{ outline: 2px solid var\(--accent\)/);
  });

  it("never turns the focus outline off for the scroll areas", () => {
    expect(css).not.toMatch(/\.ms-frame[^{]*\{[^}]*outline: none/);
    expect(css).not.toMatch(/\.reading-menu[^{]*\{[^}]*outline: none/);
  });
});

describe("the indicator behind an open menu", () => {
  const layer = { contains: (node: unknown) => node === "inside" };

  it("is not drawn for a scroller that is outside the layer of an open menu, and is drawn for one inside it", () => {
    expect(coveredByLayer(layer, "frame")).toBe(true);
    expect(coveredByLayer(layer, "inside")).toBe(false);
  });

  it("is drawn for every scroller when no menu is open", () => {
    expect(coveredByLayer(null, "frame")).toBe(false);
  });

  it("is checked where the indicator is shown and placed, so that scrolling itself is not touched", () => {
    const source = readFileSync(new URL("../components/ScrollIndicators.tsx", import.meta.url), "utf8");
    expect(source.match(/coveredByLayer\(openLayer\(\)/g)?.length).toBe(2);
    expect(source).not.toMatch(/preventDefault\(\);\s*\n\s*current/);
  });
});

describe("the viewer that pans by dragging", () => {
  const viewer = readFileSync(new URL("../components/PageViewer.tsx", import.meta.url), "utf8");
  const pan = readFileSync(new URL("./use-drag-pan.ts", import.meta.url), "utf8");

  it("does not let the browser drag the picture, which would cancel the pointer and pan nothing", () => {
    expect(viewer).toContain("draggable={false}");
    expect(css).toMatch(/\.ms-image \{ -webkit-user-drag: none;/);
    expect(pan).toContain('"dragstart"');
  });

  it("leaves touch to the browser and starts a drag only for a mouse or a pen with the main button", () => {
    expect(pan).toMatch(/pointerType === "touch"/);
    expect(pan).toMatch(/event\.button !== 0/);
  });

  it("makes a drag that ended on a word not a click on it, and removes its listeners", () => {
    expect(pan).toMatch(/capture: true, once: true/);
    for (const name of ["pointerdown", "pointermove", "pointerup", "pointercancel", "dragstart", "selectstart"]) {
      expect(pan, name).toContain(`addEventListener("${name}"`);
      expect(pan, name).toContain(`removeEventListener("${name}"`);
    }
  });

  it("can be reached and scrolled with the keyboard", () => {
    expect(viewer).toMatch(/className="ms-frame"[^>]*tabIndex=\{0\}/);
  });
});

describe("scrolling while the menu of a word is open", () => {
  const menu = readFileSync(new URL("../components/ReadingMenu.tsx", import.meta.url), "utf8");
  const dialog = readFileSync(new URL("../components/StatusDialog.tsx", import.meta.url), "utf8");

  it("lets the wheel, the touch and the drag through the dimmed backdrop to the manuscript, and only the panel takes events", () => {
    expect(css).toMatch(/\.menu-backdrop\.is-passive \{ pointer-events: none; \}/);
    expect(css).toMatch(/\.menu-backdrop\.is-passive \.reading-menu \{ pointer-events: auto; \}/);
    expect(menu).toContain('className="menu-backdrop is-passive"');
  });

  it("closes the menu by a click on empty space, not by a click on a control, and cleans up its listener", () => {
    expect(menu).toContain('document.addEventListener("click", onDocumentClick)');
    expect(menu).toContain('document.removeEventListener("click", onDocumentClick)');
    expect(menu).toMatch(/target\.closest\(OWN_CLICK\)/);
    expect(menu).not.toMatch(/menu-backdrop[^>]*onClick/);
  });

  it("moves the focus into the menu again when another word is shown, so that Escape reaches the menu", () => {
    expect(menu).toMatch(/contains\(document\.activeElement\)\) panel\.current\?\.querySelector<HTMLElement>\("\.menu-close"\)\?\.focus\(\);\s*\}, \[selection\]\)/);
  });

  it("stops the wheel at the ends of the menu, because a browser may pass it to the page", () => {
    expect(menu).toContain('addEventListener("wheel", onWheel, { passive: false })');
    expect(menu).toContain('removeEventListener("wheel", onWheel)');
  });

  it("keeps the panel scrolling inside itself without handing the scroll to the page", () => {
    expect(css).toMatch(/\.reading-menu \{[^}]*overflow: auto; overscroll-behavior: contain;/);
  });

  it("keeps the status dialog blocking, as a dialog that asks for an answer", () => {
    expect(dialog).toContain('className="menu-backdrop"');
    expect(dialog).not.toContain("is-passive");
  });
});