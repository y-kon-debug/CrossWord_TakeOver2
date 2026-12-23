import { describe, it, expect } from 'vitest';
import { makeDummyLecturesAndConcepts, makeDummyAttempts } from './dummyLearning';
import { computeMasteryStates, zoneCounts } from '../utils/mastery';
import type { Attempt } from '../types/learning';
import { ACTIVE_COURSE } from '../courses';

describe('ダミー学習データのパイプライン検証', () => {
  const { lectures, concepts } = makeDummyLecturesAndConcepts();
  const unitCount = ACTIVE_COURSE.units.length;

  it('コースの単元ごとに3概念を生成する', () => {
    expect(lectures).toHaveLength(unitCount);
    expect(concepts).toHaveLength(unitCount * 3);
  });

  it('復習を重ねると既知が増え未知が減る（成長が見える）', () => {
    const sessions = 4;
    const attempts = makeDummyAttempts(concepts, sessions);
    const wordLenOf = (id: string) =>
      concepts.find((c) => c.id === id)?.term.length ?? 1;

    // セッション番号でグループ分けするため、concept ごとの n 番目を取り出す。
    const bySession = (n: number): Attempt[] =>
      concepts.map((c) => attempts.find((a) => a.conceptId === c.id && a.id.endsWith(`-${n}`))!);

    const first = zoneCounts(computeMasteryStates(bySession(0), wordLenOf));
    const last = zoneCounts(computeMasteryStates(bySession(sessions - 1), wordLenOf));

    // 最終セッションのほうが既知が多く、未知が少ないこと。
    expect(last.known).toBeGreaterThan(first.known);
    expect(last.unknown).toBeLessThan(first.unknown);
  });

  it('全 attempts を畳むと全概念に mastery が付く', () => {
    const attempts = makeDummyAttempts(concepts, 4);
    const states = computeMasteryStates(attempts, (id) =>
      concepts.find((c) => c.id === id)?.term.length ?? 1,
    );
    expect(states).toHaveLength(concepts.length);
  });
});
