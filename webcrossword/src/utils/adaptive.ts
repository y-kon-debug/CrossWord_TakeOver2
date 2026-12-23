/**
 * 学習者の到達度に合わせた出題（適応出題）のための計算。
 *
 * - 出題語リストの各語に、この学習者の到達度（判定・習熟度・解答回数）を付けてサーバに渡す。
 *   サーバは、盤面の約半分（4語）を解いたが身についていない語（境界・未知。答えを見た語も含む）の復習にし
 *   （境界が選ばれやすい）、残りをまだ出していない語と、既知の語1語までで埋める（server/src/services/term_list.rs）。
 * - 単元の語の到達度の平均から、おすすめの難易度を決める。
 *
 * どちらも「適応」の参加者だけに使う（「固定」の参加者には到達度を使わずに出題する）。
 * 後で進捗をサーバで管理するようになったら、同じ計算をサーバ側で自分の記録から行えばよい。
 */
import type { CourseTerm } from '../courses'
import type { MasteryState } from '../types/learning'
import type { TermRequest } from '../services/api'
import type { Difficulty } from '../components/Generation/DifficultyToggle'
import { conceptIdFor } from './recordPlay'

/** 盤面に入る読みの最大文字数（サーバの盤面の大きさと同じ）。これより長い語は出題されない。 */
export const BOARD_MAX_READING_LENGTH = 10

/**
 * おすすめ難易度の境目（単元の出題される語の習熟度の平均。未出題の語は0として数える）。
 * - 平均が EASY_BELOW 未満: かんたん（まだ単元の語の多くに触れていない・分かっていない）
 * - NORMAL_BELOW 未満: ふつう
 * - それ以上: むずかしい（単元の語の半分以上をおおむね分かっている）
 */
export const RECOMMEND_THRESHOLDS = { EASY_BELOW: 0.25, NORMAL_BELOW: 0.55 } as const

/** 出題語リストの各語に、この学習者の到達度を付ける。 */
export function withLearnerState(
  terms: CourseTerm[],
  lectureId: string,
  masteryByConcept: Record<string, MasteryState>,
): TermRequest[] {
  return terms.map((t) => {
    // 概念ID は盤面の答え（読み）から作られるので、読みで引く
    const state = masteryByConcept[conceptIdFor(lectureId, t.reading)]
    if (!state || state.attemptCount === 0) return { ...t }
    return { ...t, zone: state.zone, mastery: state.mastery, attempts: state.attemptCount }
  })
}

export interface DifficultyRecommendation {
  difficulty: Difficulty
  /** 単元の出題される語の習熟度の平均（0〜1。未出題は0） */
  averageMastery: number
  /** 1回以上解答した語の数 */
  seenCount: number
  /** 出題される語の数 */
  total: number
}

/** 単元の語の到達度から、おすすめの難易度を決める。 */
export function recommendDifficulty(
  terms: CourseTerm[],
  lectureId: string,
  masteryByConcept: Record<string, MasteryState>,
): DifficultyRecommendation {
  const usable = terms.filter((t) => t.reading.length <= BOARD_MAX_READING_LENGTH)
  let sum = 0
  let seenCount = 0
  const seen = new Set<string>()
  for (const t of usable) {
    const id = conceptIdFor(lectureId, t.reading)
    if (seen.has(id)) continue
    seen.add(id)
    const state = masteryByConcept[id]
    if (state && state.attemptCount > 0) {
      sum += state.mastery
      seenCount++
    }
  }
  const total = seen.size
  const averageMastery = total === 0 ? 0 : sum / total
  const difficulty: Difficulty =
    averageMastery < RECOMMEND_THRESHOLDS.EASY_BELOW
      ? 'easy'
      : averageMastery < RECOMMEND_THRESHOLDS.NORMAL_BELOW
        ? 'normal'
        : 'hard'
  return { difficulty, averageMastery, seenCount, total }
}
