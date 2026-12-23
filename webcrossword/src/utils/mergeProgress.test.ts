import { describe, it, expect } from 'vitest'
import type { Attempt, Concept, Lecture } from '../types/learning'
import { mergeAttempts, mergeConcepts, mergeLectures } from './mergeProgress'

const att = (id: string, ts: number): Attempt => ({
  id,
  userId: 'P01',
  conceptId: 'u::タンサク',
  lectureId: 'u',
  timestamp: ts,
  correct: true,
  mistakeCount: 0,
  usedAdditionalHint: false,
  revealedAnswer: false,
})

describe('端末とサーバの保存分を合わせる', () => {
  it('解答はIDで重複を除いて両方を残し、時刻順に並べる', () => {
    const merged = mergeAttempts([att('a', 2), att('b', 5)], [att('b', 5), att('c', 1)])
    expect(merged.map((a) => a.id)).toEqual(['c', 'a', 'b'])
  })

  it('単元は両方を合わせ、パズルの一覧も両方を合わせる（いちばん新しいものが puzzleId）', () => {
    const server: Lecture[] = [
      { id: 'u1', index: 1, title: '古い名前', puzzleId: 'p2', puzzleIds: ['p1', 'p2'] },
      { id: 'u9', index: 9, title: '別の端末だけ', puzzleId: 'p9', puzzleIds: ['p9'] },
    ]
    const local: Lecture[] = [
      { id: 'u1', index: 1, title: '探索', puzzleId: 'p3', puzzleIds: ['p1', 'p3'] },
      { id: 'u2', index: 2, title: '端末だけ', puzzleId: null },
    ]
    const merged = mergeLectures(server, local)
    expect(merged.map((l) => l.id)).toEqual(['u1', 'u2', 'u9'])
    expect(merged[0]).toMatchObject({ title: '探索', puzzleIds: ['p1', 'p3', 'p2'], puzzleId: 'p2' })
    expect(merged[1].puzzleIds).toEqual([])
    expect(merged[2].puzzleIds).toEqual(['p9'])
  })

  it('語はどちらかにあれば残す', () => {
    const c = (id: string): Concept => ({ id, lectureId: 'u', term: id, clueText: '' })
    expect(mergeConcepts([c('a'), c('b')], [c('b'), c('c')]).map((x) => x.id).sort()).toEqual(['a', 'b', 'c'])
  })
})
