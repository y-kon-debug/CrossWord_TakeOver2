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
import { computeMasteryStates } from './mastery';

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
