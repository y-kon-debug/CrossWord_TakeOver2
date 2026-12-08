/**
 * 学習データの永続化層（repository）
 *
 * ここで永続化を抽象化しておくことで、フェーズ1（localStorage）から
 * フェーズ2（認証+サーバDB）へ移行する際に、この実装を差し替えるだけで済む。
 * store やUIは LearningRepository インターフェースにのみ依存する。
 *
 * 設計: docs/learning-dashboard-design.md §5。
 */

import type { Attempt, Concept, Lecture } from '../types/learning';

/** 学習データの読み書きインターフェース。 */
export interface LearningRepository {
  loadLectures(): Promise<Lecture[]>;
  saveLectures(lectures: Lecture[]): Promise<void>;

  loadConcepts(): Promise<Concept[]>;
  saveConcepts(concepts: Concept[]): Promise<void>;

  /** 全 Attempt を時系列で返す。 */
  loadAttempts(): Promise<Attempt[]>;
  /** Attempt を1件追記する（一次データは追記型）。 */
  appendAttempt(attempt: Attempt): Promise<void>;

  /** 全学習データを消す（デバッグ/リセット用）。 */
  clear(): Promise<void>;
}

function readJSON<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : fallback;
  } catch {
    return fallback;
  }
}

function writeJSON(key: string, value: unknown): void {
  localStorage.setItem(key, JSON.stringify(value));
}

/**
 * localStorage 実装（フェーズ1）。
 * prefix ごとに保存場所を分けるので、同じ端末を複数の参加者が使っても
 * 学習データが混ざらない（参加者IDごとに `learning:<ID>` を使う）。
 */
export function createLocalStorageRepository(prefix: string): LearningRepository {
  const KEYS = {
    lectures: `${prefix}:lectures`,
    concepts: `${prefix}:concepts`,
    attempts: `${prefix}:attempts`,
  } as const;

  return {
    async loadLectures() {
      return readJSON<Lecture[]>(KEYS.lectures, []);
    },
    async saveLectures(lectures) {
      writeJSON(KEYS.lectures, lectures);
    },
    async loadConcepts() {
      return readJSON<Concept[]>(KEYS.concepts, []);
    },
    async saveConcepts(concepts) {
      writeJSON(KEYS.concepts, concepts);
    },
    async loadAttempts() {
      const list = readJSON<Attempt[]>(KEYS.attempts, []);
      return [...list].sort((a, b) => a.timestamp - b.timestamp);
    },
    async appendAttempt(attempt) {
      const list = readJSON<Attempt[]>(KEYS.attempts, []);
      list.push(attempt);
      writeJSON(KEYS.attempts, list);
    },
    async clear() {
      localStorage.removeItem(KEYS.lectures);
      localStorage.removeItem(KEYS.concepts);
      localStorage.removeItem(KEYS.attempts);
    },
  };
}

/** 参加者IDごとの保存場所の接頭辞。 */
export const participantPrefix = (participantId: string) => `learning:${participantId}`;

/** 参加者IDを入れる前（既定）の保存場所。従来の `learning:*` と同じキー。 */
export const localStorageRepository: LearningRepository = createLocalStorageRepository('learning');
