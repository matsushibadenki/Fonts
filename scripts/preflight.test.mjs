import assert from 'node:assert/strict';
import test from 'node:test';
import {collectGlyphIssues, filterGlyphIssues, preflightLabels} from '../src/preflight.ts';

const glyph = (id, codepoints, fields = {}) => ({
  id, codepoints, name: `glyph${id}`, cid: null,
  character: codepoints.length ? String.fromCodePoint(codepoints[0]) : '',
  reviewed: false, has_outline: false, has_open_contour: false,
  ...fields,
});

test('preflight flags missing visible outlines and keeps open and unreviewed glyphs distinct', () => {
  const issues = collectGlyphIssues([
    glyph(0, []),
    glyph(1, [0x41]),
    glyph(2, [0x20, 0x3000, 0x2800, 0xfe0f], {reviewed: true}),
    glyph(3, [0x20000], {has_outline: true, has_open_contour: true, reviewed: true}),
    glyph(4, [0x301], {reviewed: true}),
  ]);
  assert.deepEqual(issues.open.map(row => row.id), [3]);
  assert.deepEqual(issues.empty.map(row => row.id), [1, 4]);
  assert.deepEqual(issues.review.map(row => row.id), [1]);
});

test('preflight search accepts aliases, Unicode, names, CID and exact glyph IDs', () => {
  const rows = [glyph(2, [0x41, 0x20000], {name: 'sample', cid: 41}), glyph(20, [0x42])];
  for (const query of ['𠀀', 'U+20000', ' Sample ', 'CID 41', '#2']) {
    assert.deepEqual(filterGlyphIssues(rows, query), [rows[0]], query);
  }
  assert.deepEqual(filterGlyphIssues(rows, 'unknown'), []);
  assert.deepEqual(filterGlyphIssues(rows, ' '), rows);
});

test('preflight labels cover all three locales with the same keys', () => {
  assert.deepEqual(Object.keys(preflightLabels).sort(), ['en', 'ja', 'zh_cn']);
  const keys = Object.keys(preflightLabels.en).sort();
  for (const labels of Object.values(preflightLabels)) {
    assert.deepEqual(Object.keys(labels).sort(), keys);
    assert.ok(Object.values(labels).every(value => typeof value === 'function' || value.trim()));
  }
});
