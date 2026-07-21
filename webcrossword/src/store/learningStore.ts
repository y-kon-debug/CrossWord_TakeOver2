/**
 * 学習到達度ストア
 *
 * lectures / concepts / attempts を保持し、mastery.ts で MasteryState を導出する。
 * 永続化は LearningRepository 経由（フェーズ1は localStorage）。
 *
 * 既存の crosswordStore（プレイ中の状態）とは分離している。
 */

import { create } from 'zustand';
import type {
  Attempt,
  Concept,
  Lecture,
  MasteryState,
} from '../types/learning';
import { LOCAL_USER_ID } from '../types/learning';
import { computeMasteryStates } from '../utils/mastery';
import { lectureIdForPuzzle } from '../utils/recordPlay';
import {
  localStorageRepository,
  type LearningRepository,
} from './learningRepository';

/** Attempt 生成時に必要なワード長を concept から引くためのマップを作る。 */
function makeWordLengthLookup(concepts: Concept[]): (conceptId: string) => number {
  const map = new Map<string, number>();
  for (const c of concepts) map.set(c.id, c.term.length);
  return (conceptId: string) => map.get(conceptId) ?? 1;
}

interface LearningStore {
  // --- データ ---
  lectures: Lecture[];
  concepts: Concept[];
  attempts: Attempt[];
  /** conceptId -> MasteryState（attempts から導出したキャッシュ）。 */
  masteryByConcept: Record<string, MasteryState>;

  loaded: boolean;

  // 差し替え可能な永続化層
  repository: LearningRepository;

  // --- アクション ---
  /** 永続化層から全データを読み込み、mastery を再計算する。 */
  init: (repository?: LearningRepository) => Promise<void>;

  /** 講義・概念のシード（初回セットアップ／ダミー投入用）。 */
  seed: (lectures: Lecture[], concepts: Concept[]) => Promise<void>;

  /**
   * 実プレイしたパズルを1つの学習単位として追加登録する（既存を消さない）。
   * lecture が未登録なら index を採番して追加し、concept は id で重複排除してマージする。
   */
  registerPlayedPuzzle: (
    puzzleId: string,
    title: string,
    concepts: Concept[],
  ) => Promise<void>;

  /** 解答イベントを1件記録し、該当 concept の mastery を更新する。 */
  recordAttempt: (
    input: Omit<Attempt, 'id' | 'userId' | 'timestamp'> &
      Partial<Pick<Attempt, 'userId' | 'timestamp'>>,
  ) => Promise<void>;

  /** 全 attempts から mastery を再計算する。 */
  recompute: () => void;

  /** 全学習データを消す。 */
  reset: () => Promise<void>;
}

function newId(): string {
  return `att-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;
}

export const useLearningStore = create<LearningStore>((set, get) => ({
  lectures: [],
  concepts: [],
  attempts: [],
  masteryByConcept: {},
  loaded: false,
  repository: localStorageRepository,

  init: async (repository) => {
    const repo = repository ?? get().repository;
    const [lectures, concepts, attempts] = await Promise.all([
      repo.loadLectures(),
      repo.loadConcepts(),
      repo.loadAttempts(),
    ]);
    set({ repository: repo, lectures, concepts, attempts, loaded: true });
    get().recompute();
  },

  seed: async (lectures, concepts) => {
    const repo = get().repository;
    await Promise.all([repo.saveLectures(lectures), repo.saveConcepts(concepts)]);
    set({ lectures, concepts });
    get().recompute();
  },

  registerPlayedPuzzle: async (puzzleId, title, incomingConcepts) => {
    const repo = get().repository;
    const lectureId = lectureIdForPuzzle(puzzleId);

    // lecture の追加（未登録時のみ、index を採番）。
    let lectures = get().lectures;
    if (!lectures.some((l) => l.id === lectureId)) {
      const nextIndex =
        lectures.reduce((max, l) => Math.max(max, l.index), 0) + 1;
      lectures = [
        ...lectures,
        { id: lectureId, index: nextIndex, title, puzzleId },
      ];
      await repo.saveLectures(lectures);
    }

    // concept を id で重複排除してマージ。
    const byId = new Map(get().concepts.map((c) => [c.id, c]));
    for (const c of incomingConcepts) byId.set(c.id, c);
    const concepts = [...byId.values()];
    await repo.saveConcepts(concepts);

    set({ lectures, concepts });
    get().recompute();
  },

  recordAttempt: async (input) => {
    const attempt: Attempt = {
      id: newId(),
      userId: input.userId ?? LOCAL_USER_ID,
      timestamp: input.timestamp ?? Date.now(),
      conceptId: input.conceptId,
      lectureId: input.lectureId,
      correct: input.correct,
      mistakeCount: input.mistakeCount,
      usedAdditionalHint: input.usedAdditionalHint,
      revealedAnswer: input.revealedAnswer,
      solveTimeMs: input.solveTimeMs,
      crossingRatio: input.crossingRatio,
      selfRating: input.selfRating,
    };
    await get().repository.appendAttempt(attempt);
    set({ attempts: [...get().attempts, attempt] });
    get().recompute();
  },

  recompute: () => {
    const { attempts, concepts } = get();
    const wordLengthOf = makeWordLengthLookup(concepts);
    const states = computeMasteryStates(attempts, wordLengthOf);
    const byConcept: Record<string, MasteryState> = {};
    for (const s of states) byConcept[s.conceptId] = s;
    set({ masteryByConcept: byConcept });
  },

  reset: async () => {
    await get().repository.clear();
    set({ lectures: [], concepts: [], attempts: [], masteryByConcept: {} });
  },
}));
