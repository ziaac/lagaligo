import { useState, type CSSProperties, type KeyboardEvent } from "react";
import { WordButton } from "~/components/WordButton";
import { useLang, useT } from "~/i18n/context";
import { boxStyle, orderedLines, type ViewerLine, type ViewerPage, type ViewerWord } from "~/lib/viewer";

export type ViewProps = {
  page: ViewerPage;
  showText: boolean;
  selectedIds: string[];
  activeId: string | undefined;
  onOpen: (word: ViewerWord) => void;
  onSelectLine: (line: ViewerLine) => void;
  onKeyDown: (event: KeyboardEvent<HTMLButtonElement>, word: ViewerWord) => void;
};

/**
 * The page image with every word placed on its box. Positions are percentages of the image, so the layer scales with
 * the zoom without a script. The frame scrolls inside itself, so the page never scrolls sideways.
 */
export function PageViewer({ page, imageUrl, zoom, onImageError, ...view }: ViewProps & { imageUrl: string; zoom: number; onImageError: () => void }) {
  const t = useT();
  const lang = useLang();
  const [loaded, setLoaded] = useState(false);
  const canvasStyle = { width: `${zoom}%`, aspectRatio: `${page.image.width} / ${page.image.height}` } as CSSProperties;
  return (
    <div className="ms-frame" role="group" aria-label={t("viewer.image.label")}>
      <div className={loaded ? "ms-canvas" : "ms-canvas is-loading"} style={canvasStyle}>
        <img
          className="ms-image"
          src={imageUrl}
          alt={page.image.alt[lang]}
          width={page.image.width}
          height={page.image.height}
          decoding="async"
          onLoad={() => setLoaded(true)}
          onError={() => {
            console.error("the page image could not be loaded", imageUrl);
            onImageError();
          }}
        />
        {orderedLines(page).map((line) => (
          <div key={line.id} className="ms-line">
            <button
              type="button"
              className="line-button"
              tabIndex={-1}
              style={{ left: `${(line.box[0] / page.image.width) * 100}%`, top: `${((line.box[1] + line.box[3] / 2) / page.image.height) * 100}%` }}
              aria-label={t("viewer.line.select", { line: line.number })}
              onClick={() => view.onSelectLine(line)}
            >
              {line.number}
            </button>
            {line.words.map((word, index) => (
              <WordButton
                key={word.id}
                word={word}
                line={line}
                index={index}
                variant="box"
                style={boxStyle(word.box, page) as CSSProperties}
                showText={view.showText}
                focusable={view.activeId === word.id}
                selected={view.selectedIds.includes(word.id)}
                onOpen={view.onOpen}
                onKeyDown={view.onKeyDown}
              />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}

/** The same lines and words as a list with large targets, for touch screens and small zoom levels. Same menu. */
export function ListView(view: ViewProps) {
  const t = useT();
  return (
    <ol className="ms-list" aria-label={t("viewer.list.label")}>
      {orderedLines(view.page).map((line) => (
        <li key={line.id} className="ms-list-line">
          <button type="button" className="line-button list-line-button" onClick={() => view.onSelectLine(line)} aria-label={t("viewer.line.select", { line: line.number })}>
            {line.number}
          </button>
          <div className="ms-list-words">
            {line.words.map((word, index) => (
              <WordButton
                key={word.id}
                word={word}
                line={line}
                index={index}
                variant="list"
                showText
                focusable={view.activeId === word.id}
                selected={view.selectedIds.includes(word.id)}
                onOpen={view.onOpen}
                onKeyDown={view.onKeyDown}
              />
            ))}
          </div>
        </li>
      ))}
    </ol>
  );
}
