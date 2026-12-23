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
  /**
   * 答えを見た当日のうちに解き直して正解したときの点数の上限。
   * 見た直後は思い出しているのではなく覚えたての写しに近いので、境界までにとどめる。
   * 翌日以降の解き直しは普通に採点する。
   */
  afterRevealCap: 0.5,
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

/** 2つの時刻が、この端末の時間帯で同じ日か。 */
export function isSameLocalDay(a: number, b: number): boolean {
  const x = new Date(a);
  const y = new Date(b);
  return (
    x.getFullYear() === y.getFullYear() && x.getMonth() === y.getMonth() && x.getDate() === y.getDate()
  );
}

/** 答えを見た当日の解き直しか（点数に上限が付く）。 */
export function isSameDayAfterReveal(attempt: Attempt): boolean {
  return (
    attempt.correct &&
    !attempt.revealedAnswer &&
    attempt.answerSeenAt != null &&
    attempt.answerSeenAt <= attempt.timestamp &&
    isSameLocalDay(attempt.answerSeenAt, attempt.timestamp)
  );
}

/**
 * 各解答に「その語の答えを最後に見た時刻」を補う（時刻順の解答を渡す）。
 * パズルの画面が記録した時刻（同じパズルで見てリセットした分）に加えて、
 * それより前の「答えを表示」した解答の時刻も使う（別のパズルで同じ語の答えを見た分）。
 */
export function withAnswerSeenAt(sortedAttempts: Attempt[]): Attempt[] {
  const lastSeen = new Map<string, number>();
  return sortedAttempts.map((a) => {
    const before = lastSeen.get(a.conceptId);
    const seen = Math.max(before ?? -Infinity, a.answerSeenAt ?? -Infinity);
    if (a.revealedAnswer) lastSeen.set(a.conceptId, Math.max(seen, a.timestamp));
    else if (Number.isFinite(seen)) lastSeen.set(a.conceptId, seen);
    return Number.isFinite(seen) && seen !== a.answerSeenAt ? { ...a, answerSeenAt: seen } : a;
  });
}

/**
 * 単一 Attempt から習熟スコア(0..1)を算出する。
 * 未正解・答え表示は 0（未知寄りの下限）とする。
 * 答えを見た当日の解き直しは afterRevealCap までにする（answerSeenAt は withAnswerSeenAt で補っておく）。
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
  if (isSameDayAfterReveal(attempt)) s = Math.min(s, MASTERY_CONFIG.afterRevealCap);

  return clamp01(s);
}

/** 1回の解答の点数の内訳（画面で「なぜこの点数か」を見せる用）。 */
export interface ScoreBreakdown {
  score: number;
  /** 点数を決めた理由。例: ["追加ヒント −0.35", "ミス2回 −0.30"]。減点なしの正解は ["正解"] */
  reasons: string[];
}

const fmt = (n: number) => n.toFixed(2);

/** scoreAttempt と同じ計算を、理由付きで返す。 */
export function scoreBreakdown(attempt: Attempt, wordLength: number): ScoreBreakdown {
  if (attempt.revealedAnswer) return { score: 0, reasons: ['答えを表示'] };
  if (!attempt.correct) return { score: 0, reasons: ['不正解'] };

  const reasons: string[] = [];
  if (attempt.usedAdditionalHint) reasons.push(`追加ヒント −${fmt(MASTERY_CONFIG.hintPenalty)}`);
  const counted = Math.min(attempt.mistakeCount, MASTERY_CONFIG.maxCountedMistakes);
  if (counted > 0) {
    reasons.push(`ミス${attempt.mistakeCount}回 −${fmt(counted * MASTERY_CONFIG.mistakePenalty)}`);
  }
  // 表示で 0.00 になるほど小さい減点は理由に挙げない（「−0.00」と出て紛らわしいため）
  const visible = (n: number) => n >= 0.005;
  const crossing = (attempt.crossingRatio ?? 0) * MASTERY_CONFIG.crossingWeight;
  if (visible(crossing)) reasons.push(`交差頼み −${fmt(crossing)}`);
  const time = timePenalty(attempt.solveTimeMs, wordLength);
  if (visible(time)) reasons.push(`時間 −${fmt(time)}`);
  if (isSameDayAfterReveal(attempt)) {
    reasons.push(`答えを見た当日の解き直し（上限${fmt(MASTERY_CONFIG.afterRevealCap)}）`);
  }
  return { score: scoreAttempt(attempt, wordLength), reasons: reasons.length ? reasons : ['正解'] };
}

/**
 * 1回の解答の点数を、学習者が読んで分かる文で説明する（ダッシュボードの「その日の変動」用）。
 * 正解なら引き算の式そのもの、不正解・答えを表示なら0点の理由と、その回にあったこと（追加ヒント・
 * チェックでの間違い・かかった時間）をすべて挙げる。計算は scoreAttempt と同じ。
 */
export function explainScore(attempt: Attempt, wordLength: number): string[] {
  const c = MASTERY_CONFIG;
  const mistakes = attempt.mistakeCount;
  const counted = Math.min(mistakes, c.maxCountedMistakes);
  const time = timePenalty(attempt.solveTimeMs, wordLength);
  const crossing = (attempt.crossingRatio ?? 0) * c.crossingWeight;
  const secs = attempt.solveTimeMs != null ? Math.round(attempt.solveTimeMs / 1000) : null;
  const budgetSecs = Math.round((wordLength * c.msPerCharBudget) / 1000);
  const timeText = secs != null ? `時間 ${secs}秒／目安${budgetSecs}秒` : null;

  if (attempt.revealedAnswer || !attempt.correct) {
    const lines = [
      attempt.revealedAnswer
        ? '埋め終わる前に「答えを表示」で答えを見たので0点'
        : '間違った答えで全マスを埋めた（不正解）ので0点。ほかの減点にかかわらず0点です',
    ];
    const happened: string[] = [];
    if (attempt.usedAdditionalHint) happened.push('追加ヒントを使用');
    if (mistakes > 0) happened.push(`チェックで間違い${mistakes}回`);
    if (timeText) happened.push(timeText);
    if (happened.length > 0) lines.push(`この回の記録：${happened.join('・')}`);
    if (mistakes > 0) {
      lines.push(
        `チェックで間違えた回数は、この語を正解したときの点数から引かれます（1回 −${fmt(c.mistakePenalty)}、${c.maxCountedMistakes}回分まで）`,
      );
    }
    return lines;
  }

  const terms: string[] = [];
  if (attempt.usedAdditionalHint) terms.push(`${fmt(c.hintPenalty)}（追加ヒント）`);
  if (counted > 0) {
    terms.push(
      `${fmt(counted * c.mistakePenalty)}（チェックで間違い${mistakes}回${mistakes > counted ? `、${c.maxCountedMistakes}回分まで` : ''}）`,
    );
  }
  if (crossing >= 0.005) terms.push(`${fmt(crossing)}（交差頼み）`);
  if (time >= 0.005) terms.push(`${fmt(time)}（${timeText}）`);
  const raw = 1 - (attempt.usedAdditionalHint ? c.hintPenalty : 0) - counted * c.mistakePenalty - crossing - time;

  const lines: string[] = []
  if (terms.length === 0) {
    lines.push(`正解・減点なし（1.00）${timeText ? `。${timeText}以内` : ''}`);
  } else {
    lines.push(`1.00 − ${terms.join(' − ')} = ${fmt(raw)}${raw < 0 ? ' → 0.00（0未満は0）' : ''}`);
    if (timeText && time < 0.005) lines.push(`${timeText}以内なので時間の減点なし`);
  }
  if (isSameDayAfterReveal(attempt)) {
    lines.push(
      raw > c.afterRevealCap
        ? `答えを見た当日の解き直しなので上限${fmt(c.afterRevealCap)} → ${fmt(c.afterRevealCap)}`
        : `答えを見た当日の解き直し（上限${fmt(c.afterRevealCap)}）。上限より低いのでそのまま`,
    );
  }
  return lines;
}

/** 解答1回で到達度がどう決まったかを、計算式で説明する。before はその解答の前の到達度（初めてなら null）。 */
export function explainMasteryStep(before: number | null, score: number, after: number): string {
  if (before == null) return `初めての解答なので、点数 ${fmt(score)} がそのまま到達度`;
  const a = MASTERY_CONFIG.emaAlpha;
  return `${fmt(a)} × ${fmt(score)}（今回の点数） + ${fmt(1 - a)} × ${fmt(before)}（それまでの到達度） = ${fmt(after)}`;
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
  attempts = withAnswerSeenAt(attempts);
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
