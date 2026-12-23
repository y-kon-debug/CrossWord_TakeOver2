import { describe, it, expect } from 'vitest';
import { buildProgressRecord, clueKey, conceptIdFor, lectureIdForPuzzle } from './recordPlay';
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
    const keys = rec.items.map((i) => i.clueKey);
    expect(keys).toContain(clueKey('across', 1));
    // タテは (0,1),(0,2) が未入力なので記録されない
    expect(keys).not.toContain(clueKey('down', 2));
  });

  it('正しく埋めたワードは correct=true、間違いは correct=false', () => {
    const ok = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(1000));
    expect(ok.items.find((i) => i.clueKey === clueKey('across', 1))!.input.correct).toBe(true);

    const wrong = buildProgressRecord(makePuzzle(['デ', 'ー', 'ネ']), emptyInstr(1000));
    expect(wrong.items.find((i) => i.clueKey === clueKey('across', 1))!.input.correct).toBe(false);
  });

  it('計測シグナルが反映される', () => {
    const instr = emptyInstr(5000);
    instr.wordMistakes[clueKey('across', 1)] = 2;
    instr.additionalHintUsed[clueKey('across', 1)] = true;
    instr.wordFirstInputAt[clueKey('across', 1)] = 2000;

    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), instr);
    const across = rec.items.find((i) => i.clueKey === clueKey('across', 1))!.input;
    expect(across.mistakeCount).toBe(2);
    expect(across.usedAdditionalHint).toBe(true);
    expect(across.solveTimeMs).toBe(3000);
  });

  it('時間は、その語の全マスが埋まった時刻までで測る（埋めた後に他の語を解いていた時間は数えない）', () => {
    const instr = emptyInstr(60000);
    instr.wordFirstInputAt[clueKey('across', 1)] = 2000;
    instr.wordFilledAt = { [clueKey('across', 1)]: 5000 };
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), instr);
    expect(rec.items.find((i) => i.clueKey === clueKey('across', 1))!.input.solveTimeMs).toBe(3000);
  });

  it('答えを表示したワードは mastery が未知(0)になる', () => {
    const instr = emptyInstr(1000);
    instr.revealedClues[clueKey('across', 1)] = true;
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), instr);
    const across = rec.items.find((i) => i.clueKey === clueKey('across', 1))!.input;
    const score = scoreAttempt({ ...across, id: 'x', userId: 'local' }, 3);
    expect(score).toBe(0);
  });

  it('概念IDは盤面の位置ではなく「単元＋語」で決まる', () => {
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'タ']), emptyInstr(1000), 'u1');
    const item = rec.items.find((i) => i.clueKey === clueKey('across', 1))!;
    expect(item.input.conceptId).toBe(conceptIdFor('u1', 'データ'));
    expect(rec.concepts.map((c) => c.id)).toEqual([conceptIdFor('u1', 'データ'), conceptIdFor('u1', 'デンワ')]);
    // 表記ゆれ（全角半角・大文字小文字・前後の空白）は同じ概念
    expect(conceptIdFor('u1', ' ｄａｔａ ')).toBe(conceptIdFor('u1', 'DATA'));
  });

  it('記録候補に語のキーと埋まっている内容が付く（重複排除の鍵）', () => {
    const rec = buildProgressRecord(makePuzzle(['デ', 'ー', 'ネ']), emptyInstr(1000));
    const item = rec.items.find((i) => i.clueKey === clueKey('across', 1))!;
    expect(item.clueKey).toBe(clueKey('across', 1));
    expect(item.content).toBe('デーネ');
  });
});
