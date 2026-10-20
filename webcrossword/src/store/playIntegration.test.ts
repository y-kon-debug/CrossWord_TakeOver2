import { describe, it, expect, beforeEach } from 'vitest';
import { useCrosswordStore } from './crosswordStore';
import { buildProgressRecord, clueKey } from '../utils/recordPlay';
import type { Cell, CrosswordPuzzle } from '../types/crossword';

// (0,0) で交差する ヨコ「データ」/ タテ「デンワ」の 3x3 パズルを作る。
function makePuzzle(): CrosswordPuzzle {
  const B: Cell = { isBlocked: true };
  const c = (letter: string, number?: number): Cell => ({ isBlocked: false, letter, number });
  const grid: Cell[][] = [
    [c('デ', 1), c('ー'), c('タ')],
    [c('ン'), B, B],
    [c('ワ'), B, B],
  ];
  return {
    id: 'itest',
    title: '統合テスト回',
    size: { width: 3, height: 3 },
    grid,
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: 'ヨコ', answer: 'データ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'across' },
      ],
      down: [
        { number: 2, text: 'タテ', answer: 'デンワ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'down' },
      ],
    },
  };
}

const store = () => useCrosswordStore.getState();

describe('プレイ計測 → 記録の統合', () => {
  beforeEach(() => {
    store().setPuzzle(makePuzzle());
  });

  it('誤答→修正→完成で、ワード単位のミスと完成が記録される', () => {
    // ヨコを正しく埋める
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'タ');
    // タテを一旦まちがえて全埋め（(0,0)は共有済み）
    store().updateCell(0, 1, 'ミ'); // 誤り（正: ン）
    store().updateCell(0, 2, 'ワ');

    // チェック: 未完成。タテがミス1回。
    expect(store().checkCompletion(true)).toBe(false);
    expect(store().wordMistakes[clueKey('down', 2)]).toBe(1);
    expect(store().wordMistakes[clueKey('across', 1)]).toBeUndefined();

    // 修正して完成
    store().updateCell(0, 1, 'ン');
    expect(store().checkCompletion(true)).toBe(true);
    expect(store().isCompleted).toBe(true);

    // 最初の入力時刻が両ワードに記録されている
    expect(store().wordFirstInputAt[clueKey('across', 1)]).toBeGreaterThan(0);
    expect(store().wordFirstInputAt[clueKey('down', 2)]).toBeGreaterThan(0);

    // 記録を組み立てて検証（完成＝全マス入力済みなので両ワードが候補になる）
    const s = store();
    const rec = buildProgressRecord(s.puzzle!, {
      wordMistakes: s.wordMistakes,
      additionalHintUsed: s.additionalHintUsed,
      revealedClues: s.revealedClues,
      wordFirstInputAt: s.wordFirstInputAt,
      completedAt: s.endTime ?? Date.now(),
    });
    const across = rec.items.find((i) => i.input.conceptId.endsWith('across-1'))!.input;
    const down = rec.items.find((i) => i.input.conceptId.endsWith('down-2'))!.input;
    expect(across.mistakeCount).toBe(0);
    expect(down.mistakeCount).toBe(1);
    expect(across.correct && down.correct).toBe(true);
    expect(across.solveTimeMs).toBeGreaterThanOrEqual(0);
  });

  it('答えを表示すると未完成ワードだけ revealed になる', () => {
    // ヨコだけ自力で正解、タテは空のまま
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'タ');

    store().toggleShowAnswers();

    // 完成済みの across は revealed でない、未完成の down は revealed
    expect(store().revealedClues[clueKey('across', 1)]).toBeUndefined();
    expect(store().revealedClues[clueKey('down', 2)]).toBe(true);
  });
});
