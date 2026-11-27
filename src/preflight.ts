import {matchesGlyph} from './unicode.ts';
import type {Snapshot} from './types';

export const preflightLabels = {
  en: {previous:'Previous page',next:'Next page',title:'Before export', search:'Search glyphs', noMatches:'No matching glyph issues.', back:'Back to checklist', exportSettings:'Export settings', reviewNext:'Mark reviewed and continue', reviewBack:'Mark reviewed and return', advance:'Next issue', previousIssue:'Previous issue', remaining:(n:number)=>`${n.toLocaleString('en')} remaining`, resolved:'Current glyph cleared', inspect:'Review glyph issues', open:'Open contours', closeContour:'Close contour', review:'Awaiting review', empty:'Missing outlines', clear:'No glyph issues found.', locked:'Finish the current edit before opening a glyph.'},
  ja: {previous:'前のページ',next:'次のページ',title:'書き出し前チェック', search:'指摘された字形を検索', noMatches:'検索に一致する指摘はありません。', back:'チェック一覧に戻る', exportSettings:'書き出し設定', reviewNext:'確認済みにして次へ', reviewBack:'確認済みにして一覧へ', advance:'次の指摘へ', previousIssue:'前の指摘へ', remaining:(n:number)=>`残り ${n.toLocaleString('ja')} 件`, resolved:'この字形は解消済み', inspect:'指摘された字形を確認', open:'閉じていない輪郭', closeContour:'輪郭を閉じる', review:'未確認の字形', empty:'輪郭のない文字', clear:'点検項目はありません。', locked:'字形へ移動する前に、現在の編集を確定または取り消してください。'},
  zh_cn: {previous:'上一页',next:'下一页',title:'导出前检查', search:'搜索有问题的字形', noMatches:'没有匹配的字形问题。', back:'返回检查列表', exportSettings:'导出设置', reviewNext:'标记为已确认并继续', reviewBack:'标记为已确认并返回', advance:'下一项问题', previousIssue:'上一项问题', remaining:(n:number)=>`剩余 ${n.toLocaleString('zh-CN')} 项`, resolved:'当前字形问题已解决', inspect:'查看字形问题', open:'未闭合轮廓', closeContour:'闭合轮廓', review:'待检查字形', empty:'缺少轮廓的字符', clear:'未发现字形问题。', locked:'请先完成或取消当前编辑，再打开字形。'},
};

export const preflightFilters = ['open', 'empty', 'review'] as const;
const visibleCharacter = /[\p{L}\p{M}\p{N}\p{P}\p{S}]/u;
const defaultIgnorable = /\p{Default_Ignorable_Code_Point}/u;

function expectsOutline(codepoint: number) {
  const character = String.fromCodePoint(codepoint);
  return visibleCharacter.test(character) && !defaultIgnorable.test(character)
    && codepoint !== 0x2800; // BRAILLE PATTERN BLANK is classified as a symbol.
}

export type PreflightFilter = (typeof preflightFilters)[number];

export const preflightPageSize = 20;
export type PreflightPosition = {filter:PreflightFilter;page:number;query:string};
export type PreflightRequest = PreflightPosition & {sequence:number};

export function collectGlyphIssues(glyphs: Snapshot['glyphs']) {
  return {
    open: glyphs.filter(glyph => glyph.has_open_contour),
    empty: glyphs.filter(glyph => !glyph.has_outline && glyph.codepoints.some(expectsOutline)),
    review: glyphs.filter(glyph => glyph.id !== 0 && !glyph.reviewed),
  };
}

export function filterGlyphIssues(rows: Snapshot['glyphs'], query: string) {
  const term = query.trim();
  if (!term) return rows;
  if (/^#\d+$/.test(term)) return rows.filter(glyph => glyph.id === Number(term.slice(1)));
  return rows.filter(glyph => matchesGlyph(glyph, term)
    || glyph.codepoints.some(codepoint => String.fromCodePoint(codepoint) === term));
}
