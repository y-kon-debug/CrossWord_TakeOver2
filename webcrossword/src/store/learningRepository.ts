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

const KEYS = {
  lectures: 'learning:lectures',
  concepts: 'learning:concepts',
  attempts: 'learning:attempts',
} as const;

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

/** localStorage 実装（フェーズ1）。 */
export const localStorageRepository: LearningRepository = {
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
