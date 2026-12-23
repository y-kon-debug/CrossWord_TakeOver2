import { describe, it, expect } from 'vitest';
import {
  MASTERY_CONFIG,
  scoreAttempt,
  scoreBreakdown,
  explainScore,
  explainMasteryStep,
  classifyZone,
  timePenalty,
  reduceMastery,
  computeMasteryStates,
  zoneCounts,
  withAnswerSeenAt,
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

describe('scoreBreakdown（点数の理由）', () => {
  it('点数は scoreAttempt と同じで、減点の理由を並べる', () => {
    const cases: Partial<Attempt>[] = [
      {},
      { usedAdditionalHint: true },
      { mistakeCount: 2 },
      { mistakeCount: 5 },
      { solveTimeMs: 18000 },
      { usedAdditionalHint: true, mistakeCount: 1, solveTimeMs: 24000 },
      { revealedAnswer: true },
      { correct: false },
    ];
    for (const c of cases) {
      const a = makeAttempt(c);
      expect(scoreBreakdown(a, 4).score).toBe(scoreAttempt(a, 4));
    }
    expect(scoreBreakdown(makeAttempt(), 4).reasons).toEqual(['正解']);
    expect(scoreBreakdown(makeAttempt({ revealedAnswer: true }), 4).reasons).toEqual(['答えを表示']);
    // ミスは実際の回数を出し、減点は上限（3回分）まで
    expect(scoreBreakdown(makeAttempt({ mistakeCount: 5 }), 4).reasons).toEqual(['ミス5回 −0.45']);
    expect(
      scoreBreakdown(makeAttempt({ usedAdditionalHint: true, mistakeCount: 1, solveTimeMs: 24000 }), 4).reasons,
    ).toEqual(['追加ヒント −0.35', 'ミス1回 −0.15', '時間 −0.20']);
  });
});

describe('explainScore（点数の説明）', () => {
  it('正解は引き算の式をすべて出す', () => {
    expect(explainScore(makeAttempt({ usedAdditionalHint: true, mistakeCount: 1, solveTimeMs: 30000 }), 4)).toEqual([
      '1.00 − 0.35（追加ヒント） − 0.15（チェックで間違い1回） − 0.20（時間 30秒／目安12秒） = 0.30',
    ]);
    expect(explainScore(makeAttempt({ solveTimeMs: 5000 }), 4)).toEqual(['正解・減点なし（1.00）。時間 5秒／目安12秒以内']);
    expect(explainScore(makeAttempt({ mistakeCount: 5, usedAdditionalHint: true, solveTimeMs: 30000 }), 4)[0]).toBe(
      '1.00 − 0.35（追加ヒント） − 0.45（チェックで間違い5回、3回分まで） − 0.20（時間 30秒／目安12秒） = 0.00',
    );
  });

  it('不正解は0点の理由と、その回にあったことをすべて出す', () => {
    const lines = explainScore(makeAttempt({ correct: false, usedAdditionalHint: true, mistakeCount: 1, solveTimeMs: 30000 }), 4);
    expect(lines[0]).toContain('不正解');
    expect(lines[0]).toContain('0点');
    expect(lines[1]).toBe('この回の記録：追加ヒントを使用・チェックで間違い1回・時間 30秒／目安12秒');
    expect(lines[2]).toContain('正解したときの点数から引かれます');
    // 何もなければ0点の理由だけ
    expect(explainScore(makeAttempt({ correct: false }), 4)).toHaveLength(1);
    expect(explainScore(makeAttempt({ revealedAnswer: true }), 4)[0]).toContain('答えを表示');
  });

  it('答えを見た当日の解き直しは上限をかけたことを出す', () => {
    const t0 = new Date(2026, 11, 23, 10, 0).getTime();
    const lines = explainScore(makeAttempt({ timestamp: t0 + 60_000, answerSeenAt: t0, solveTimeMs: 30000 }), 4);
    expect(lines).toEqual(['1.00 − 0.20（時間 30秒／目安12秒） = 0.80', '答えを見た当日の解き直しなので上限0.50 → 0.50']);
  });

  it('到達度の決まり方を式で出す', () => {
    expect(explainMasteryStep(null, 0.85, 0.85)).toBe('初めての解答なので、点数 0.85 がそのまま到達度');
    expect(explainMasteryStep(0.9, 0, 0.36)).toBe('0.60 × 0.00（今回の点数） + 0.40 × 0.90（それまでの到達度） = 0.36');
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

describe('答えを見た後の解き直し', () => {
  const DAY = 24 * 60 * 60 * 1000;
  const t0 = new Date(2026, 11, 23, 10, 0).getTime(); // 端末の時間帯で 12/23 10:00

  it('答えを見た当日の正解は上限まで、翌日以降は普通に採点する', () => {
    const sameDay = makeAttempt({ timestamp: t0 + 60_000, answerSeenAt: t0, solveTimeMs: 1000 });
    expect(scoreAttempt(sameDay, 4)).toBe(MASTERY_CONFIG.afterRevealCap);
    expect(scoreBreakdown(sameDay, 4).reasons).toEqual([
      `答えを見た当日の解き直し（上限${MASTERY_CONFIG.afterRevealCap.toFixed(2)}）`,
    ]);
    const nextDay = makeAttempt({ timestamp: t0 + DAY, answerSeenAt: t0, solveTimeMs: 1000 });
    expect(scoreAttempt(nextDay, 4)).toBe(1);
    // 上限より低い点数はそのまま（追加ヒントを見たなど）
    const lower = makeAttempt({ timestamp: t0 + 60_000, answerSeenAt: t0, solveTimeMs: 1000, usedAdditionalHint: true, mistakeCount: 1 });
    expect(scoreAttempt(lower, 4)).toBeCloseTo(1 - MASTERY_CONFIG.hintPenalty - MASTERY_CONFIG.mistakePenalty);
  });

  it('別のパズルで同じ語の答えを見た分も、解答の履歴から補って当日は上限を付ける', () => {
    const seen = makeAttempt({ id: 'r', timestamp: t0, correct: true, revealedAnswer: true });
    const retry = makeAttempt({ id: 'x', timestamp: t0 + 3600_000, solveTimeMs: 1000 });
    const filled = withAnswerSeenAt([seen, retry]);
    expect(filled[1].answerSeenAt).toBe(t0);
    // 0 → 上限0.5 を混ぜる
    expect(reduceMastery([seen, retry], () => 4)).toBeCloseTo(MASTERY_CONFIG.emaAlpha * MASTERY_CONFIG.afterRevealCap);
    // 別の語の履歴は使わない
    const other = makeAttempt({ id: 'y', conceptId: 'other', timestamp: t0 + 3600_000 });
    expect(withAnswerSeenAt([seen, other])[1].answerSeenAt).toBeUndefined();
  });

  it('当日に解き直しを重ねても境界どまり、翌日の正解で既知へ上がれる', () => {
    const list = [
      makeAttempt({ id: '1', timestamp: t0, revealedAnswer: true }),
      makeAttempt({ id: '2', timestamp: t0 + 60_000, answerSeenAt: t0, solveTimeMs: 1000 }),
      makeAttempt({ id: '3', timestamp: t0 + 120_000, answerSeenAt: t0, solveTimeMs: 1000 }),
    ];
    const today = reduceMastery(list, () => 4);
    expect(classifyZone(today)).toBe('boundary');
    const tomorrow = [
      ...list,
      makeAttempt({ id: '4', timestamp: t0 + DAY, answerSeenAt: t0, solveTimeMs: 1000 }),
      makeAttempt({ id: '5', timestamp: t0 + DAY + 60_000, answerSeenAt: t0, solveTimeMs: 1000 }),
    ];
    expect(classifyZone(reduceMastery(tomorrow, () => 4))).toBe('known');
  });
});

import fixture from './mastery.fixture.json';

describe('サーバと同じ計算になること（mastery.fixture.json。サーバ側は server/src/services/mastery.rs のテスト）', () => {
  it('テスト用データの到達度が期待どおり', () => {
    const len = new Map(fixture.concepts.map((c) => [c.id, c.term.length]));
    const states = computeMasteryStates(fixture.attempts as Attempt[], (id) => len.get(id) ?? 1);
    for (const e of fixture.expected) {
      const s = states.find((x) => x.conceptId === e.conceptId)!;
      expect(s.mastery).toBeCloseTo(e.mastery, 5);
      expect(s.zone).toBe(e.zone);
      expect(s.attemptCount).toBe(e.attemptCount);
    }
  });
});
