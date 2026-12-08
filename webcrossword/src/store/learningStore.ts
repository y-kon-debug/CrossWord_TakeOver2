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
import { LOCAL_USER_ID, COURSE_SIZE } from '../types/learning';
import { computeMasteryStates } from '../utils/mastery';
import { lectureIdForPuzzle } from '../utils/recordPlay';

const pad2 = (n: number) => String(n).padStart(2, '0');

/** コースの回に対応する固定 lectureId（第N回 → "lec-0N"）。 */
export const courseLectureId = (index: number) => `lec-${pad2(index)}`;
import {
  localStorageRepository,
  createLocalStorageRepository,
  participantPrefix,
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

  /** 記録に付ける学習者ID（参加者ID。未設定時は "local"）。 */
  userId: string;

  // 差し替え可能な永続化層
  repository: LearningRepository;

  /**
   * 参加者を切り替える。その参加者専用の保存場所に切り替えて読み込み直すので、
   * 同じ端末を複数人で使っても学習データが混ざらない。
   */
  switchParticipant: (participantId: string) => Promise<void>;

  // --- アクション ---
  /** 永続化層から全データを読み込み、mastery を再計算する。 */
  init: (repository?: LearningRepository) => Promise<void>;

  /**
   * 読み込み済みを保証する（未読なら init を1回だけ走らせて共有）。
   * 複数箇所からの同時呼び出しでも init が二重に走らないようにし、
   * 「空の状態で書き込み→古い読み込みが後から上書き」する競合を防ぐ。
   */
  ensureLoaded: () => Promise<void>;

  /** 講義・概念のシード（初回セットアップ／ダミー投入用）。 */
  seed: (lectures: Lecture[], concepts: Concept[]) => Promise<void>;

  /** 15回の固定コースを用意する（不足している回だけ空スロットで追加）。 */
  ensureCourse: () => Promise<void>;

  /** 回のタイトルを変更する。 */
  setLectureTitle: (index: number, title: string) => Promise<void>;

  /**
   * 生成したパズルをコースの第index回に割り当て、その概念を登録する。
   * これで未プレイでもヒートマップに概念が並ぶ（未挑戦=未知）。
   */
  assignPuzzleToLecture: (
    index: number,
    puzzleId: string,
    concepts: Concept[],
  ) => Promise<void>;

  /** 概念を id で重複排除してマージする（回の作成はしない）。 */
  ensureConcepts: (concepts: Concept[]) => Promise<void>;

  /** puzzleId からコースの回を引く。 */
  getLectureByPuzzleId: (puzzleId: string) => Lecture | undefined;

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

// init を1回だけ走らせて共有するためのプロミス（モジュール単位）。
let loadPromise: Promise<void> | null = null;

export const useLearningStore = create<LearningStore>((set, get) => ({
  lectures: [],
  concepts: [],
  attempts: [],
  masteryByConcept: {},
  loaded: false,
  userId: LOCAL_USER_ID,
  repository: localStorageRepository,

  switchParticipant: async (participantId) => {
    loadPromise = null;
    set({
      userId: participantId,
      repository: createLocalStorageRepository(participantPrefix(participantId)),
      lectures: [],
      concepts: [],
      attempts: [],
      masteryByConcept: {},
      loaded: false,
    });
    await get().ensureLoaded();
  },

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

  ensureLoaded: async () => {
    if (get().loaded) return;
    if (!loadPromise) loadPromise = get().init();
    await loadPromise;
  },

  seed: async (lectures, concepts) => {
    await get().ensureLoaded();
    const repo = get().repository;
    await Promise.all([repo.saveLectures(lectures), repo.saveConcepts(concepts)]);
    set({ lectures, concepts });
    get().recompute();
  },

  ensureCourse: async () => {
    await get().ensureLoaded();
    const repo = get().repository;
    const existing = get().lectures;
    const byIndex = new Map(existing.map((l) => [l.index, l]));
    let changed = false;
    const lectures = [...existing];
    for (let i = 1; i <= COURSE_SIZE; i++) {
      if (!byIndex.has(i)) {
        lectures.push({ id: courseLectureId(i), index: i, title: `第${i}回`, puzzleId: null });
        changed = true;
      }
    }
    if (changed) {
      lectures.sort((a, b) => a.index - b.index);
      await repo.saveLectures(lectures);
      set({ lectures });
      get().recompute();
    }
  },

  setLectureTitle: async (index, title) => {
    await get().ensureLoaded();
    const repo = get().repository;
    const lectures = get().lectures.map((l) => (l.index === index ? { ...l, title } : l));
    await repo.saveLectures(lectures);
    set({ lectures });
  },

  assignPuzzleToLecture: async (index, puzzleId, incomingConcepts) => {
    await get().ensureLoaded();
    const repo = get().repository;
    // 回に puzzleId を設定（無ければ作成）。
    let lectures = get().lectures;
    if (lectures.some((l) => l.index === index)) {
      lectures = lectures.map((l) => (l.index === index ? { ...l, puzzleId } : l));
    } else {
      lectures = [
        ...lectures,
        { id: courseLectureId(index), index, title: `第${index}回`, puzzleId },
      ].sort((a, b) => a.index - b.index);
    }
    // 概念をマージ。
    const byId = new Map(get().concepts.map((c) => [c.id, c]));
    for (const c of incomingConcepts) byId.set(c.id, c);
    const concepts = [...byId.values()];

    await Promise.all([repo.saveLectures(lectures), repo.saveConcepts(concepts)]);
    set({ lectures, concepts });
    get().recompute();
  },

  ensureConcepts: async (incomingConcepts) => {
    await get().ensureLoaded();
    const repo = get().repository;
    const byId = new Map(get().concepts.map((c) => [c.id, c]));
    let changed = false;
    for (const c of incomingConcepts) {
      if (!byId.has(c.id)) changed = true;
      byId.set(c.id, c);
    }
    if (!changed) return;
    const concepts = [...byId.values()];
    await repo.saveConcepts(concepts);
    set({ concepts });
    get().recompute();
  },

  getLectureByPuzzleId: (puzzleId) => get().lectures.find((l) => l.puzzleId === puzzleId),

  registerPlayedPuzzle: async (puzzleId, title, incomingConcepts) => {
    await get().ensureLoaded();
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
    await get().ensureLoaded();
    const attempt: Attempt = {
      id: newId(),
      userId: input.userId ?? get().userId,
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
    loadPromise = null;
    set({ lectures: [], concepts: [], attempts: [], masteryByConcept: {}, loaded: false });
  },
}));
