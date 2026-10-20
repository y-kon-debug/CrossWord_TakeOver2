import { describe, it, expect } from 'vitest';
import { buildProgressRecord, clueKey, lectureIdForPuzzle } from './recordPlay';
import type { PlayInstrumentation } from './recordPlay';
import type { Cell, CrosswordPuzzle } from '../types/crossword';
import { scoreAttempt } from './mastery';

// (0,0)で交差する ヨコ「データ」/ タテ「デンワ」の 3x3 パズル。
// across セルの userInput を渡して「入力済み/正誤」を作り分ける。
function makePuzzle(acrossInput?: string[], downInput?: string[]): CrosswordPuzzle {
  const B: Cell = { isBlocked: true };
  const c = (letter: string, userInput?: string): Cell => ({ isBlocked: false, letter, userInput });
  const a = acrossInput ?? [];
  const d = downInput ?? [];
  const grid: Cell[][] = [
    [c('デ', a[0]), c('ー', a[1]), c('タ', a[2])],
    [c('ン', d[1]), B, B],
    [c('ワ', d[2]), B, B],
  ];
  // (0,0) はヨコ・タテ共有。across が入っていればそれを優先的に反映。
  if (a[0]) grid[0][0].userInput = a[0];
  else if (d[0]) grid[0][0].userInput = d[0];
  return {
    id: 'p1',
    title: '第1回テスト',
    size: { width: 3, height: 3 },
    grid,
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: 'ヨコ1', answer: 'データ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'across' },
      ],
      down: [
        { number: 2, text: 'タテ2', answer: 'デンワ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'down' },
      ],
    },
  };
}

const emptyInstr = (completedAt: number): PlayInstrumentation => ({
  wordMistakes: {},
  additionalHintUsed: {},
  revealedClues: {},
  wordFirstInputAt: {},
  completedAt,
});

describe('buildProgressRecord', () => {
  it('全マス入力済みのワードだけを記録候補にする', () => {
    // ヨコだけ全部入力、タテは未入力（(0,0)のみ共有で埋まる）
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(1000));
    expect(rec.lectureId).toBe(lectureIdForPuzzle('p1'));
    const ids = rec.items.map((i) => i.input.conceptId);
    expect(ids.some((id) => id.endsWith('across-1'))).toBe(true);
    // タテは (0,1),(0,2) が未入力なので記録されない
    expect(ids.some((id) => id.endsWith('down-2'))).toBe(false);
  });

  it('正しく埋めたワードは correct=true、間違いは correct=false', () => {
    const ok = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(1000));
    expect(ok.items.find((i) => i.input.conceptId.endsWith('across-1'))!.input.correct).toBe(true);

    const wrong = buildProgressRecord(makePuzzle(['デ', 'ー', 'ネ']), emptyInstr(1000));
    expect(wrong.items.find((i) => i.input.conceptId.endsWith('across-1'))!.input.correct).toBe(false);
  });

  it('計測シグナルが反映される', () => {
    const instr = emptyInstr(5000);
    instr.wordMistakes[clueKey('across', 1)] = 2;
    instr.additionalHintUsed[clueKey('across', 1)] = true;
    instr.wordFirstInputAt[clueKey('across', 1)] = 2000;

    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), instr);
    const across = rec.items.find((i) => i.input.conceptId.endsWith('across-1'))!.input;
    expect(across.mistakeCount).toBe(2);
    expect(across.usedAdditionalHint).toBe(true);
    expect(across.solveTimeMs).toBe(3000);
  });

  it('答えを表示したワードは mastery が未知(0)になる', () => {
    const instr = emptyInstr(1000);
    instr.revealedClues[clueKey('across', 1)] = true;
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), instr);
    const across = rec.items.find((i) => i.input.conceptId.endsWith('across-1'))!.input;
    const score = scoreAttempt({ ...across, id: 'x', userId: 'local' }, 3);
    expect(score).toBe(0);
  });

  it('同一内容は同じ signature になる（重複排除の鍵）', () => {
    const a = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(1000));
    const b = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(2000));
    const sigA = a.items.find((i) => i.input.conceptId.endsWith('across-1'))!.signature;
    const sigB = b.items.find((i) => i.input.conceptId.endsWith('across-1'))!.signature;
    expect(sigA).toBe(sigB);
  });
});
