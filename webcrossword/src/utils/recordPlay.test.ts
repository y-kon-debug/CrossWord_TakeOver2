import { describe, it, expect } from 'vitest';
import { buildPlayRecord, clueKey, lectureIdForPuzzle } from './recordPlay';
import type { PlayInstrumentation } from './recordPlay';
import type { CrosswordPuzzle } from '../types/crossword';
import { scoreAttempt } from './mastery';

function makePuzzle(): CrosswordPuzzle {
  return {
    id: 'p1',
    title: '第1回テスト',
    size: { width: 5, height: 5 },
    grid: [],
    language: 'ja',
    clues: {
      across: [
        {
          number: 1,
          text: 'ヨコ1',
          answer: 'データ',
          startPosition: { x: 0, y: 0 },
          length: 3,
          direction: 'across',
        },
      ],
      down: [
        {
          number: 2,
          text: 'タテ2',
          answer: 'ビット',
          startPosition: { x: 0, y: 0 },
          length: 3,
          direction: 'down',
        },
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

describe('buildPlayRecord', () => {
  it('全ワードから Concept と Attempt を作る', () => {
    const rec = buildPlayRecord(makePuzzle(), emptyInstr(1000));
    expect(rec.lectureId).toBe(lectureIdForPuzzle('p1'));
    expect(rec.concepts).toHaveLength(2);
    expect(rec.attempts).toHaveLength(2);
    // 全ワード correct=true
    expect(rec.attempts.every((a) => a.correct)).toBe(true);
  });

  it('計測シグナルが Attempt に反映される', () => {
    const instr = emptyInstr(5000);
    instr.wordMistakes[clueKey('across', 1)] = 2;
    instr.additionalHintUsed[clueKey('across', 1)] = true;
    instr.revealedClues[clueKey('down', 2)] = true;
    instr.wordFirstInputAt[clueKey('across', 1)] = 2000;

    const rec = buildPlayRecord(makePuzzle(), instr);
    const across = rec.attempts.find((a) => a.conceptId.endsWith('across-1'))!;
    const down = rec.attempts.find((a) => a.conceptId.endsWith('down-2'))!;

    expect(across.mistakeCount).toBe(2);
    expect(across.usedAdditionalHint).toBe(true);
    expect(across.solveTimeMs).toBe(3000); // 5000 - 2000
    expect(down.revealedAnswer).toBe(true);
  });

  it('答えを表示したワードは mastery が未知(0)になる', () => {
    const instr = emptyInstr(1000);
    instr.revealedClues[clueKey('down', 2)] = true;
    const rec = buildPlayRecord(makePuzzle(), instr);
    const down = rec.attempts.find((a) => a.conceptId.endsWith('down-2'))!;
    // scoreAttempt は Attempt 全体を要求するので id/userId を補う
    const score = scoreAttempt(
      { ...down, id: 'x', userId: 'local' },
      down.conceptId.length,
    );
    expect(score).toBe(0);
  });

  it('未入力ワードの solveTimeMs は undefined', () => {
    const rec = buildPlayRecord(makePuzzle(), emptyInstr(1000));
    expect(rec.attempts[0].solveTimeMs).toBeUndefined();
  });
});
