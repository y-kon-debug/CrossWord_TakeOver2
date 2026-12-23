import { describe, it, expect } from 'vitest'
import type { CourseTerm } from '../courses'
import type { MasteryState } from '../types/learning'
import { classifyZone } from './mastery'
import { conceptIdFor } from './recordPlay'
import { recommendDifficulty, withLearnerState } from './adaptive'

const LECTURE = 'basicai2026:logic'
const term = (reading: string, level: CourseTerm['level'] = 'basic'): CourseTerm => ({
  term: `語${reading}`,
  reading,
  level,
})
const terms: CourseTerm[] = [
  term('メイダイ'),
  term('ジュツゴ'),
  term('ロンリシキ'),
  term('カイシャク', 'advanced'),
  // 11文字は盤面に入らないので、おすすめの計算に数えない
  term('ニカイジュツゴロンリシキ', 'advanced'),
]

function states(entries: [string, number, number][]): Record<string, MasteryState> {
  const out: Record<string, MasteryState> = {}
  for (const [reading, mastery, attemptCount] of entries) {
    const id = conceptIdFor(LECTURE, reading)
    out[id] = { userId: 'P01', conceptId: id, mastery, zone: classifyZone(mastery), attemptCount, updatedAt: 0 }
  }
  return out
}

describe('適応出題', () => {
  it('出題語リストの各語に、読みで引いた学習者の到達度を付ける（未出題は付けない）', () => {
    const result = withLearnerState(terms, LECTURE, states([['メイダイ', 0.5, 2], ['ジュツゴ', 0.9, 3]]))
    expect(result[0]).toMatchObject({ reading: 'メイダイ', zone: 'boundary', mastery: 0.5, attempts: 2 })
    expect(result[1]).toMatchObject({ reading: 'ジュツゴ', zone: 'known', attempts: 3 })
    expect(result[2]).toEqual(terms[2])
    expect(result[2].zone).toBeUndefined()
  })

  it('単元の語の習熟度の平均から難易度をおすすめする（未出題は0として数える）', () => {
    // 何も解いていない → かんたん
    expect(recommendDifficulty(terms, LECTURE, {})).toEqual({
      difficulty: 'easy',
      averageMastery: 0,
      seenCount: 0,
      total: 4,
    })
    // 平均 (0.9+0.5)/4 = 0.35 → ふつう
    const mid = recommendDifficulty(terms, LECTURE, states([['メイダイ', 0.9, 3], ['ジュツゴ', 0.5, 2]]))
    expect(mid.difficulty).toBe('normal')
    expect(mid.averageMastery).toBeCloseTo(0.35)
    expect(mid.seenCount).toBe(2)
    // 平均 (0.9*3+0.6)/4 = 0.825 → むずかしい
    const high = recommendDifficulty(
      terms,
      LECTURE,
      states([['メイダイ', 0.9, 3], ['ジュツゴ', 0.9, 3], ['ロンリシキ', 0.9, 3], ['カイシャク', 0.6, 2]]),
    )
    expect(high.difficulty).toBe('hard')
  })

  it('盤面に入らない長い語や、別の単元の記録はおすすめに影響しない', () => {
    const other = conceptIdFor('basicai2026:proof-qa', 'メイダイ')
    const s = {
      ...states([['ニカイジュツゴロンリシキ', 1, 5]]),
      [other]: { userId: 'P01', conceptId: other, mastery: 1, zone: 'known' as const, attemptCount: 5, updatedAt: 0 },
    }
    expect(recommendDifficulty(terms, LECTURE, s).averageMastery).toBe(0)
  })
})
