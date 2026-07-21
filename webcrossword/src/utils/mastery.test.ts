import { describe, it, expect } from 'vitest';
import {
  MASTERY_CONFIG,
  scoreAttempt,
  classifyZone,
  timePenalty,
  reduceMastery,
  computeMasteryStates,
  zoneCounts,
} from './mastery';
import type { Attempt } from '../types/learning';

// テスト用の Attempt を作るヘルパー。既定は「一発正解・足場なし」。
function makeAttempt(overrides: Partial<Attempt> = {}): Attempt {
  return {
    id: 'a1',
    userId: 'local',
    conceptId: 'c1',
    lectureId: 'lec-01',
    timestamp: 1000,
    correct: true,
    mistakeCount: 0,
    usedAdditionalHint: false,
    revealedAnswer: false,
    ...overrides,
  };
}

describe('classifyZone', () => {
  it('しきい値で3領域に分類する（境界値）', () => {
    expect(classifyZone(1)).toBe('known');
    expect(classifyZone(MASTERY_CONFIG.knownThreshold)).toBe('known'); // 0.75 は既知
    expect(classifyZone(MASTERY_CONFIG.knownThreshold - 0.001)).toBe('boundary');
    expect(classifyZone(MASTERY_CONFIG.boundaryThreshold)).toBe('boundary'); // 0.35 は境界
    expect(classifyZone(MASTERY_CONFIG.boundaryThreshold - 0.001)).toBe('unknown');
    expect(classifyZone(0)).toBe('unknown');
  });
});

describe('scoreAttempt', () => {
  it('一発正解・足場なしは満点(=既知)', () => {
    const s = scoreAttempt(makeAttempt(), 4);
    expect(s).toBe(1);
    expect(classifyZone(s)).toBe('known');
  });

  it('未正解は0(=未知)', () => {
    expect(scoreAttempt(makeAttempt({ correct: false }), 4)).toBe(0);
  });

  it('答え表示に頼ったら0(=未知)', () => {
    expect(scoreAttempt(makeAttempt({ revealedAnswer: true }), 4)).toBe(0);
  });

  it('追加ヒント使用は減点され境界に落ちる', () => {
    const s = scoreAttempt(makeAttempt({ usedAdditionalHint: true }), 4);
    expect(s).toBeCloseTo(1 - MASTERY_CONFIG.hintPenalty); // 0.65
    expect(classifyZone(s)).toBe('boundary');
  });

  it('誤答は上限までしか減点しない', () => {
    const many = scoreAttempt(makeAttempt({ mistakeCount: 10 }), 4);
    const capped = scoreAttempt(makeAttempt({ mistakeCount: MASTERY_CONFIG.maxCountedMistakes }), 4);
    expect(many).toBe(capped);
    expect(many).toBeCloseTo(
      1 - MASTERY_CONFIG.maxCountedMistakes * MASTERY_CONFIG.mistakePenalty,
    ); // 0.55
  });

  it('交差依存(=1)は crossingWeight ぶん減点', () => {
    const s = scoreAttempt(makeAttempt({ crossingRatio: 1 }), 4);
    expect(s).toBeCloseTo(1 - MASTERY_CONFIG.crossingWeight); // 0.7
  });

  it('スコアは0未満にならない', () => {
    const s = scoreAttempt(
      makeAttempt({ usedAdditionalHint: true, mistakeCount: 3, crossingRatio: 1 }),
      4,
    );
    expect(s).toBeGreaterThanOrEqual(0);
  });
});

describe('timePenalty', () => {
  it('時間未計測ならペナルティなし', () => {
    expect(timePenalty(undefined, 4)).toBe(0);
  });

  it('妥当な時間内ならペナルティなし', () => {
    const budget = 4 * MASTERY_CONFIG.msPerCharBudget;
    expect(timePenalty(budget, 4)).toBe(0);
  });

  it('大幅超過で最大ペナルティに張り付く', () => {
    const budget = 4 * MASTERY_CONFIG.msPerCharBudget;
    expect(timePenalty(budget * 10, 4)).toBe(MASTERY_CONFIG.maxTimePenalty);
  });
});

describe('reduceMastery（復習による成長）', () => {
  const wordLen = () => 4;

  it('未知→既知に解き直すとスコアが上がる', () => {
    const attempts: Attempt[] = [
      makeAttempt({ id: 'a1', timestamp: 1, correct: false }), // 最初は未知
      makeAttempt({ id: 'a2', timestamp: 2, usedAdditionalHint: true }), // 境界
      makeAttempt({ id: 'a3', timestamp: 3 }), // 一発正解
    ];
    const m = reduceMastery(attempts, wordLen);
    // 直近が満点なので EMA は境界より上に来る
    expect(m).toBeGreaterThan(MASTERY_CONFIG.boundaryThreshold);
  });

  it('直近の失敗は直近成功より低いスコアになる', () => {
    const improving = reduceMastery(
      [makeAttempt({ timestamp: 1, correct: false }), makeAttempt({ timestamp: 2 })],
      wordLen,
    );
    const regressing = reduceMastery(
      [makeAttempt({ timestamp: 1 }), makeAttempt({ timestamp: 2, correct: false })],
      wordLen,
    );
    expect(improving).toBeGreaterThan(regressing);
  });

  it('空配列は0', () => {
    expect(reduceMastery([], wordLen)).toBe(0);
  });
});

describe('computeMasteryStates / zoneCounts', () => {
  it('concept ごとに集約し領域を数える', () => {
    const attempts: Attempt[] = [
      makeAttempt({ id: 'a1', conceptId: 'c1' }), // known
      makeAttempt({ id: 'a2', conceptId: 'c2', revealedAnswer: true }), // unknown
      makeAttempt({ id: 'a3', conceptId: 'c3', usedAdditionalHint: true }), // boundary
    ];
    const states = computeMasteryStates(attempts, () => 4);
    expect(states).toHaveLength(3);
    const counts = zoneCounts(states);
    expect(counts).toEqual({ known: 1, boundary: 1, unknown: 1 });
  });

  it('同一 concept の複数 Attempt は1つに畳まれる', () => {
    const attempts: Attempt[] = [
      makeAttempt({ id: 'a1', conceptId: 'c1', timestamp: 1, correct: false }),
      makeAttempt({ id: 'a2', conceptId: 'c1', timestamp: 2 }),
    ];
    const states = computeMasteryStates(attempts, () => 4);
    expect(states).toHaveLength(1);
    expect(states[0].attemptCount).toBe(2);
  });
});
