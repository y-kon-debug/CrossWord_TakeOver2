/**
 * 可視化用の集計（純粋関数）
 *
 * Attempt/Concept から、ダッシュボードの各ビューが必要とする形へ変換する。
 * - V1: 時系列の領域内訳（成長カーブ）
 * - V3: 講義×概念のヒートマップ行列
 *
 * mastery.ts の判定ロジックに乗せるだけで、ここでは分類基準を持たない。
 */

import type { Attempt, Concept, Lecture, MasteryZone } from '../types/learning';
import {
  computeMasteryStates,
  explainMasteryStep,
  explainScore,
  reduceMastery,
  scoreBreakdown,
  withAnswerSeenAt,
  type ScoreBreakdown,
} from './mastery';

export interface ZoneCounts {
  known: number;
  boundary: number;
  unknown: number;
}

/** ワード長引き（conceptId -> term.length）。 */
function wordLengthLookup(concepts: Concept[]): (id: string) => number {
  const map = new Map(concepts.map((c) => [c.id, c.term.length]));
  return (id) => map.get(id) ?? 1;
}

/**
 * 与えた attempts から、全 concepts の領域内訳を数える。
 * Attempt が無い concept は未知として数える（総数は常に concepts.length）。
 */
export function countZonesForAttempts(
  attempts: Attempt[],
  concepts: Concept[],
): ZoneCounts {
  const states = computeMasteryStates(attempts, wordLengthLookup(concepts));
  const counts: ZoneCounts = { known: 0, boundary: 0, unknown: 0 };
  const seen = new Set<string>();
  for (const s of states) {
    counts[s.zone]++;
    seen.add(s.conceptId);
  }
  // 未試行の概念は未知に加算。
  counts.unknown += concepts.filter((c) => !seen.has(c.id)).length;
  return counts;
}

/** 日付（ローカル）の 0:00 に丸めた timestamp を返す。 */
function startOfDay(ts: number): number {
  const d = new Date(ts);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

export interface TimelinePoint {
  t: number; // そのスナップショットの終端時刻
  label: string; // 軸ラベル（M/D）
  counts: ZoneCounts;
}

/**
 * V1: 学習の進行に沿った領域内訳の推移（累積スナップショット）。
 * attempts のある「日」ごとに、その日終わりまでの全 attempts で領域を再計算する。
 * これにより「未知→境界→既知」の増減が時系列で見える。
 */
export function buildMasteryTimeline(
  attempts: Attempt[],
  concepts: Concept[],
): TimelinePoint[] {
  if (concepts.length === 0) return [];

  const sorted = [...attempts].sort((a, b) => a.timestamp - b.timestamp);
  // 活動のあった日（重複排除・昇順）。
  const days = Array.from(new Set(sorted.map((a) => startOfDay(a.timestamp)))).sort(
    (a, b) => a - b,
  );

  // concepts はあるが attempts が空 → 全未知の1点だけ返す。
  if (days.length === 0) {
    return [
      {
        t: Date.now(),
        label: '—',
        counts: { known: 0, boundary: 0, unknown: concepts.length },
      },
    ];
  }

  return days.map((day) => {
    const dayEnd = day + 24 * 60 * 60 * 1000 - 1;
    const upTo = sorted.filter((a) => a.timestamp <= dayEnd);
    const d = new Date(day);
    return {
      t: dayEnd,
      label: `${d.getMonth() + 1}/${d.getDate()}`,
      counts: countZonesForAttempts(upTo, concepts),
    };
  });
}

/** 前の時点からの増減（既知・境界・未知それぞれ）。 */
export function diffCounts(before: ZoneCounts, after: ZoneCounts): ZoneCounts {
  return {
    known: after.known - before.known,
    boundary: after.boundary - before.boundary,
    unknown: after.unknown - before.unknown,
  };
}

/** 領域を低い順に並べたときの順位（未知 < 境界 < 既知）。上がった・下がったの判定用。 */
const ZONE_RANK: Record<MasteryZone, number> = { unknown: 0, boundary: 1, known: 2 };

export interface ConceptChange {
  concept: Concept;
  fromZone: MasteryZone;
  toZone: MasteryZone;
  fromMastery: number;
  toMastery: number;
  /** その日に解いた回数 */
  attemptsToday: number;
  /** その日の最後の解答の点数と理由 */
  lastScore: ScoreBreakdown;
  /** 最後の解答の点数の説明（減点・上限・0点の理由をすべて。画面にそのまま出す文） */
  lastScoreLines: string[];
  /** 最後の解答で到達度がどう決まったか（計算式の文） */
  lastStepText: string;
  /** 領域が上がった(1) / 変わらない(0) / 下がった(-1) */
  direction: 1 | 0 | -1;
}

export interface DayDetail {
  day: number; // その日の 0:00
  label: string; // M/D
  /** その日の始め（前日までの全解答）と終わりの内訳 */
  start: ZoneCounts;
  end: ZoneCounts;
  /** 日の始め → 各解答の直後、の内訳の推移（グラフ用。先頭は「開始」） */
  steps: TimelinePoint[];
  /** その日に解いた概念の変化（領域が変わったものを先に、上がった→下がった→変化なしの順） */
  changes: ConceptChange[];
}

const pad2 = (n: number) => n.toString().padStart(2, '0');

/**
 * 1日分の詳細: その日のあいだに内訳がどう動いたか、どの概念が上がった・下がったか。
 * 到達度は過去の解答も含めた指数移動平均なので、各時点までの全解答で計算し直す。
 */
export function buildDayDetail(
  attempts: Attempt[],
  concepts: Concept[],
  dayTs: number,
): DayDetail {
  const day = startOfDay(dayTs);
  const dayEnd = day + 24 * 60 * 60 * 1000 - 1;
  // 点数の内訳に「答えを見た当日の解き直し」を出せるよう、答えを見た時刻を補っておく
  const sorted = withAnswerSeenAt([...attempts].sort((a, b) => a.timestamp - b.timestamp));
  const before = sorted.filter((a) => a.timestamp < day);
  const today = sorted.filter((a) => a.timestamp >= day && a.timestamp <= dayEnd);
  const upToEnd = [...before, ...today];

  const start = countZonesForAttempts(before, concepts);
  const steps: TimelinePoint[] = [{ t: day, label: '開始', counts: start }];
  today.forEach((a, i) => {
    const d = new Date(a.timestamp);
    steps.push({
      t: a.timestamp,
      label: `${pad2(d.getHours())}:${pad2(d.getMinutes())}`,
      counts: countZonesForAttempts(upToEnd.slice(0, before.length + i + 1), concepts),
    });
  });

  const lengthOf = wordLengthLookup(concepts);
  const stateMap = (list: Attempt[]) =>
    new Map(computeMasteryStates(list, lengthOf).map((s) => [s.conceptId, s]));
  const startStates = stateMap(before);
  const endStates = stateMap(upToEnd);
  const conceptById = new Map(concepts.map((c) => [c.id, c]));
  const todayCount = new Map<string, number>();
  const lastToday = new Map<string, Attempt>(); // today は時刻順なので最後に入れたものが最新
  for (const a of today) {
    todayCount.set(a.conceptId, (todayCount.get(a.conceptId) ?? 0) + 1);
    lastToday.set(a.conceptId, a);
  }

  const changes: ConceptChange[] = [];
  for (const [conceptId, attemptsToday] of todayCount) {
    const concept = conceptById.get(conceptId);
    const endState = endStates.get(conceptId);
    if (!concept || !endState) continue;
    const startState = startStates.get(conceptId);
    const fromZone: MasteryZone = startState?.zone ?? 'unknown';
    const last = lastToday.get(conceptId)!;
    const lastScore = scoreBreakdown(last, lengthOf(conceptId));
    // 最後の解答の直前の到達度（その語の解答がこれ1回だけなら null）
    const history = upToEnd.filter((a) => a.conceptId === conceptId);
    const beforeLast = history.length > 1 ? reduceMastery(history.slice(0, -1), lengthOf) : null;
    const rankDiff = ZONE_RANK[endState.zone] - ZONE_RANK[fromZone];
    changes.push({
      concept,
      fromZone,
      toZone: endState.zone,
      fromMastery: startState?.mastery ?? 0,
      toMastery: endState.mastery,
      attemptsToday,
      lastScore,
      lastScoreLines: explainScore(last, lengthOf(conceptId)),
      lastStepText: explainMasteryStep(beforeLast, lastScore.score, endState.mastery),
      direction: rankDiff > 0 ? 1 : rankDiff < 0 ? -1 : 0,
    });
  }
  const order = { 1: 0, [-1]: 1, 0: 2 } as Record<number, number>;
  changes.sort(
    (a, b) =>
      order[a.direction] - order[b.direction] ||
      b.toMastery - b.fromMastery - (a.toMastery - a.fromMastery),
  );

  const d = new Date(day);
  return {
    day,
    label: `${d.getMonth() + 1}/${d.getDate()}`,
    start,
    end: countZonesForAttempts(upToEnd, concepts),
    steps,
    changes,
  };
}

export interface HeatmapCell {
  concept: Concept;
  zone: MasteryZone;
  mastery: number;
  attempted: boolean;
}

export interface HeatmapRow {
  lecture: Lecture;
  cells: HeatmapCell[];
  counts: ZoneCounts;
}

/**
 * V3: 講義(行)×概念(セル)のヒートマップ。
 * masteryByConcept は現在の集計結果（learningStore から渡す）。
 */
export function buildHeatmap(
  lectures: Lecture[],
  concepts: Concept[],
  masteryByConcept: Record<string, { zone: MasteryZone; mastery: number }>,
): HeatmapRow[] {
  const byLecture = new Map<string, Concept[]>();
  for (const c of concepts) {
    const list = byLecture.get(c.lectureId) ?? [];
    list.push(c);
    byLecture.set(c.lectureId, list);
  }

  return [...lectures]
    .sort((a, b) => a.index - b.index)
    .map((lecture) => {
      const cs = byLecture.get(lecture.id) ?? [];
      const counts: ZoneCounts = { known: 0, boundary: 0, unknown: 0 };
      const cells: HeatmapCell[] = cs.map((concept) => {
        const m = masteryByConcept[concept.id];
        const zone: MasteryZone = m?.zone ?? 'unknown';
        counts[zone]++;
        return {
          concept,
          zone,
          mastery: m?.mastery ?? 0,
          attempted: !!m,
        };
      });
      return { lecture, cells, counts };
    });
}
