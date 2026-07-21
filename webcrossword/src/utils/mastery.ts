/**
 * 学習到達度スコアリング（純粋関数）
 *
 * Attempt（解答イベント）から Concept ごとの習熟スコア(0..1)を算出し、
 * しきい値で3領域（既知/境界/未知）に分類する。
 *
 * 設計の根拠は docs/learning-dashboard-design.md §1.2。
 * しきい値・重みはここに集約し、実データで較正できるようにしている。
 * UI はこの出力を描くだけにし、判定ロジックはここに閉じ込める。
 */

import type { Attempt, MasteryState, MasteryZone } from '../types/learning';

/** スコアリングの重み・しきい値。較正時はここだけ触ればよい。 */
export const MASTERY_CONFIG = {
  /** 追加ヒントを見たときの減点（足場への依存）。 */
  hintPenalty: 0.35,
  /** 誤答1回あたりの減点。 */
  mistakePenalty: 0.15,
  /** 誤答減点を数える上限回数。 */
  maxCountedMistakes: 3,
  /** 交差依存(crossingRatio=1)のときの最大減点。 */
  crossingWeight: 0.3,
  /** 時間ペナルティの最大値。 */
  maxTimePenalty: 0.2,
  /** 1文字あたりの「妥当な想起時間」ms。これを超えると時間ペナルティが増える。 */
  msPerCharBudget: 3000,
  /** 既知と判定する下限スコア。 */
  knownThreshold: 0.75,
  /** 境界と判定する下限スコア（これ未満は未知）。 */
  boundaryThreshold: 0.35,
  /** 復習で解き直したときの指数移動平均の係数（直近をどれだけ重視するか）。 */
  emaAlpha: 0.6,
} as const;

const clamp01 = (n: number): number => Math.max(0, Math.min(1, n));

/**
 * 想起の遅さに対するペナルティ。
 * ワード長に応じた「妥当な時間」を基準に、超過分を最大 maxTimePenalty まで加点減算する。
 */
export function timePenalty(
  solveTimeMs: number | undefined,
  wordLength: number,
): number {
  if (solveTimeMs == null || wordLength <= 0) return 0;
  const budget = wordLength * MASTERY_CONFIG.msPerCharBudget;
  if (solveTimeMs <= budget) return 0;
  // 超過が budget と同じ（=倍の時間）で最大ペナルティに達する線形カーブ。
  const over = (solveTimeMs - budget) / budget;
  return Math.min(MASTERY_CONFIG.maxTimePenalty, over * MASTERY_CONFIG.maxTimePenalty);
}

/**
 * 単一 Attempt から習熟スコア(0..1)を算出する。
 * 未正解・答え表示は 0（未知寄りの下限）とする。
 */
export function scoreAttempt(attempt: Attempt, wordLength: number): number {
  if (!attempt.correct || attempt.revealedAnswer) return 0;

  let s = 1.0;
  if (attempt.usedAdditionalHint) s -= MASTERY_CONFIG.hintPenalty;
  s -=
    Math.min(attempt.mistakeCount, MASTERY_CONFIG.maxCountedMistakes) *
    MASTERY_CONFIG.mistakePenalty;
  s -= (attempt.crossingRatio ?? 0) * MASTERY_CONFIG.crossingWeight;
  s -= timePenalty(attempt.solveTimeMs, wordLength);

  return clamp01(s);
}

/** スコアを3領域に分類する。 */
export function classifyZone(mastery: number): MasteryZone {
  if (mastery >= MASTERY_CONFIG.knownThreshold) return 'known';
  if (mastery >= MASTERY_CONFIG.boundaryThreshold) return 'boundary';
  return 'unknown';
}

/**
 * 複数回の解き直しを指数移動平均で1つのスコアに畳み込む。
 * attempts は時系列昇順（古い→新しい）を想定。直近ほど重い。
 * wordLengthOf は conceptId からワード長を引く関数。
 */
export function reduceMastery(
  attempts: Attempt[],
  wordLengthOf: (conceptId: string) => number,
): number {
  if (attempts.length === 0) return 0;
  const alpha = MASTERY_CONFIG.emaAlpha;
  let ema = scoreAttempt(attempts[0], wordLengthOf(attempts[0].conceptId));
  for (let i = 1; i < attempts.length; i++) {
    const s = scoreAttempt(attempts[i], wordLengthOf(attempts[i].conceptId));
    ema = alpha * s + (1 - alpha) * ema;
  }
  return clamp01(ema);
}

/**
 * conceptId ごとに Attempt をまとめ、MasteryState を算出する。
 * Attempt が無い Concept は呼び出し側で unknown 初期値を与える想定。
 */
export function computeMasteryStates(
  attempts: Attempt[],
  wordLengthOf: (conceptId: string) => number,
): MasteryState[] {
  const byConcept = new Map<string, Attempt[]>();
  for (const a of attempts) {
    const list = byConcept.get(a.conceptId) ?? [];
    list.push(a);
    byConcept.set(a.conceptId, list);
  }

  const result: MasteryState[] = [];
  for (const [conceptId, list] of byConcept) {
    const sorted = [...list].sort((x, y) => x.timestamp - y.timestamp);
    const mastery = reduceMastery(sorted, wordLengthOf);
    result.push({
      userId: sorted[sorted.length - 1].userId,
      conceptId,
      mastery,
      zone: classifyZone(mastery),
      attemptCount: sorted.length,
      updatedAt: sorted[sorted.length - 1].timestamp,
    });
  }
  return result;
}

/** 3領域それぞれの件数を数える（可視化サマリ用）。 */
export function zoneCounts(
  states: MasteryState[],
): Record<MasteryZone, number> {
  const counts: Record<MasteryZone, number> = {
    known: 0,
    boundary: 0,
    unknown: 0,
  };
  for (const s of states) counts[s.zone]++;
  return counts;
}
