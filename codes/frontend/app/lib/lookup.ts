/** Words of the affix cuts of a typed Latin word (learning-path, Requirement 5). Pure, so that each rule is tested. */
import type { Lang } from "~/i18n";
import type { AffixPiece } from "./api";

/** The piece as it is written: a prefix with a hyphen after it (ma-), a tail with a hyphen before it (-ka). */
export function pieceText(piece: AffixPiece): string {
  return piece.position === "prefix" ? `${piece.form}-` : `-${piece.form}`;
}

/**
 * The meaning of a piece in the selected language. The finder cannot tell some forms apart (ma- and maq-, -i of a suffix and
 * -i of a clitic), so the distinct meanings of all rules of the form are given, joined by " / ".
 */
export function pieceMeaning(lang: Lang, piece: AffixPiece): string {
  const meanings = piece.rules.map((r) => (lang === "id" ? r.meaning_id : r.meaning_en));
  return [...new Set(meanings)].join(" / ");
}
