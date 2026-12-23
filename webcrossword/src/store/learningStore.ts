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
import { LOCAL_USER_ID, lecturePuzzleIds } from '../types/learning';
import { computeMasteryStates } from '../utils/mastery';
import { lectureIdForPuzzle } from '../utils/recordPlay';
import { ACTIVE_COURSE, courseLectures, type CourseDefinition } from '../courses';
import {
  localStorageRepository,
  createLocalStorageRepository,
  createSyncedRepository,
  participantPrefix,
  writeLocalLearning,
  type LearningRepository,
} from './learningRepository';
import { mergeAttempts, mergeConcepts, mergeLectures, sameJson } from '../utils/mergeProgress';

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

  /**
   * 端末の保存分を読み直して画面に反映する（別のタブで記録した分や、サーバから取り込んだ分を出すため）。
   * 記録中で端末にまだ書かれていない分は消さない（両方を合わせる）。
   */
  reloadFromLocal: () => Promise<void>;

  /** 講義・概念のシード（初回セットアップ／ダミー投入用）。 */
  seed: (lectures: Lecture[], concepts: Concept[]) => Promise<void>;

  /**
   * コース定義の単元を学習記録に用意する。無い単元は未生成で追加し、
   * ある単元は番号・タイトルを定義に合わせる（割り当て済みのパズルはそのまま）。
   * コース外の記録（自由生成など）には触れない。
   */
  ensureCourse: (course?: CourseDefinition) => Promise<void>;

  /**
   * 生成したパズルをコースの単元（lectureId）に追加し、その概念を登録する。
   * 以前のパズルは単元に残る（解き直せる）。いちばん新しいものが puzzleId になる。
   * これで未プレイでもヒートマップに概念が並ぶ（未挑戦=未知）。
   */
  addPuzzleToLecture: (
    lectureId: string,
    puzzleId: string,
    concepts: Concept[],
    course?: CourseDefinition,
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
      // 端末に保存しつつサーバにも送る（docs/server-progress-design.md）
      repository: createSyncedRepository(participantId),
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

  reloadFromLocal: async () => {
    if (!get().loaded) return; // まだ読み込んでいなければ、読み込むときに最新が入る
    const userId = get().userId;
    const prefix = userId === LOCAL_USER_ID ? 'learning' : participantPrefix(userId);
    const local = createLocalStorageRepository(prefix);
    const [lectures, concepts, attempts] = await Promise.all([
      local.loadLectures(),
      local.loadConcepts(),
      local.loadAttempts(),
    ]);
    if (get().userId !== userId) return; // 読んでいる間に参加者が変わった
    const merged = {
      lectures: mergeLectures(lectures, get().lectures),
      concepts: mergeConcepts(concepts, get().concepts),
      attempts: mergeAttempts(attempts, get().attempts),
    };
    if (
      !sameJson(merged.attempts.map((a) => a.id), attempts.map((a) => a.id)) ||
      !sameJson(merged.lectures, lectures) ||
      merged.concepts.length !== concepts.length
    ) {
      writeLocalLearning(prefix, merged);
    }
    const s = get();
    if (
      merged.attempts.length === s.attempts.length &&
      merged.concepts.length === s.concepts.length &&
      sameJson(merged.lectures, s.lectures)
    ) {
      return; // 変わっていなければ描き直さない
    }
    set(merged);
    get().recompute();
  },

  seed: async (lectures, concepts) => {
    await get().ensureLoaded();
    const repo = get().repository;
    await Promise.all([repo.saveLectures(lectures), repo.saveConcepts(concepts)]);
    set({ lectures, concepts });
    get().recompute();
  },

  ensureCourse: async (course = ACTIVE_COURSE) => {
    await get().ensureLoaded();
    const repo = get().repository;
    const existing = get().lectures;
    const byId = new Map(existing.map((l) => [l.id, l]));
    const defined = courseLectures(course);
    const definedIds = new Set(defined.map((l) => l.id));

    let changed = false;
    const units = defined.map((def) => {
      const cur = byId.get(def.id);
      if (!cur) {
        changed = true;
        return def;
      }
      if (cur.index === def.index && cur.title === def.title) return cur;
      changed = true;
      return { ...cur, index: def.index, title: def.title };
    });
    if (!changed) return;

    // コースの単元を先頭に定義順で並べ、コース外の記録はその後ろにそのまま残す。
    const lectures = [...units, ...existing.filter((l) => !definedIds.has(l.id))];
    await repo.saveLectures(lectures);
    set({ lectures });
    get().recompute();
  },

  addPuzzleToLecture: async (lectureId, puzzleId, incomingConcepts, course = ACTIVE_COURSE) => {
    await get().ensureCourse(course);
    const repo = get().repository;
    if (!get().lectures.some((l) => l.id === lectureId)) {
      throw new Error(`コースに無い単元です: ${lectureId}`);
    }
    const lectures = get().lectures.map((l) => {
      if (l.id !== lectureId) return l;
      const ids = lecturePuzzleIds(l).filter((id) => id !== puzzleId);
      return { ...l, puzzleId, puzzleIds: [...ids, puzzleId] };
    });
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

  getLectureByPuzzleId: (puzzleId) =>
    get().lectures.find((l) => lecturePuzzleIds(l).includes(puzzleId)),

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
        { id: lectureId, index: nextIndex, title, puzzleId, puzzleIds: [puzzleId] },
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
      ...(input.answerSeenAt != null ? { answerSeenAt: input.answerSeenAt } : {}),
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
