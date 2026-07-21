import { describe, it, expect } from 'vitest';
import {
  countZonesForAttempts,
  buildMasteryTimeline,
  buildHeatmap,
} from './analytics';
import { computeMasteryStates } from './mastery';
import type { Attempt, Concept, Lecture } from '../types/learning';

const concepts: Concept[] = [
  { id: 'lec-01-1', lectureId: 'lec-01', term: 'データ', clueText: '' },
  { id: 'lec-01-2', lectureId: 'lec-01', term: 'ビット', clueText: '' },
  { id: 'lec-02-1', lectureId: 'lec-02', term: 'メモリ', clueText: '' },
];

const lectures: Lecture[] = [
  { id: 'lec-01', index: 1, title: '第1回', puzzleId: 'p1' },
  { id: 'lec-02', index: 2, title: '第2回', puzzleId: 'p2' },
];

function att(overrides: Partial<Attempt>): Attempt {
  return {
    id: 'a',
    userId: 'local',
    conceptId: 'lec-01-1',
    lectureId: 'lec-01',
    timestamp: 0,
    correct: true,
    mistakeCount: 0,
    usedAdditionalHint: false,
    revealedAnswer: false,
    ...overrides,
  };
}

describe('countZonesForAttempts', () => {
  it('未試行の概念は未知として数え、総数は概念数に一致', () => {
    const counts = countZonesForAttempts([att({ conceptId: 'lec-01-1' })], concepts);
    expect(counts.known + counts.boundary + counts.unknown).toBe(concepts.length);
    expect(counts.known).toBe(1);
    expect(counts.unknown).toBe(2); // 残り2概念は未試行
  });
});

describe('buildMasteryTimeline', () => {
  const DAY = 24 * 60 * 60 * 1000;

  it('attempts が空でも全未知の1点を返す', () => {
    const tl = buildMasteryTimeline([], concepts);
    expect(tl).toHaveLength(1);
    expect(tl[0].counts.unknown).toBe(3);
  });

  it('日ごとにスナップショットを作り、既知が累積で増える', () => {
    const base = new Date('2026-01-01T09:00:00').getTime();
    const attempts: Attempt[] = [
      att({ id: 'a1', conceptId: 'lec-01-1', timestamp: base }),
      att({ id: 'a2', conceptId: 'lec-01-2', timestamp: base + DAY }),
      att({ id: 'a3', conceptId: 'lec-02-1', timestamp: base + 2 * DAY }),
    ];
    const tl = buildMasteryTimeline(attempts, concepts);
    expect(tl).toHaveLength(3);
    expect(tl[0].counts.known).toBe(1);
    expect(tl[2].counts.known).toBe(3); // 3日目には全て既知
    expect(tl[2].counts.unknown).toBe(0);
  });
});

describe('buildHeatmap', () => {
  it('講義行ごとに概念セルを並べ、領域を集計する', () => {
    const attempts = [att({ conceptId: 'lec-01-1' })];
    const states = computeMasteryStates(
      attempts,
      (id) => concepts.find((c) => c.id === id)?.term.length ?? 1,
    );
    const byConcept = Object.fromEntries(states.map((s) => [s.conceptId, s]));
    const rows = buildHeatmap(lectures, concepts, byConcept);

    expect(rows).toHaveLength(2);
    expect(rows[0].lecture.index).toBe(1);
    expect(rows[0].cells).toHaveLength(2);
    expect(rows[0].counts.known).toBe(1);
    expect(rows[0].counts.unknown).toBe(1); // lec-01-2 は未試行
    // 未試行セルは attempted=false
    expect(rows[1].cells[0].attempted).toBe(false);
  });
});
