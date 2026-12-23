/**
 * 学習到達度（既知・境界・未知）モデルの型定義
 *
 * 設計の詳細は docs/learning-dashboard-design.md を参照。
 *
 * 基本方針:
 * - Attempt（解答イベント）を一次データ（source of truth）とし、
 *   MasteryState はそこから算出する導出物とする。
 * - userId を最初から持たせ、ローカル先行フェーズでは固定の匿名IDを使う。
 */

/** 到達度の3領域。ヴィゴツキーの発達の最近接領域(ZPD)に対応。 */
export type MasteryZone = 'known' | 'boundary' | 'unknown';

/** ローカル先行フェーズで使う固定の匿名ユーザーID。 */
export const LOCAL_USER_ID = 'local';

/**
 * 学習の単位（コースの1単元、または自由生成した1パズル）。
 * コースの単元は src/courses の定義から作られ、id・番号・タイトルは定義に従う。
 */
export interface Lecture {
  id: string; // コースの単元なら "basicai2026:search-basics" など
  index: number; // 単元番号（1始まり）
  title: string;
  puzzleId: string | null; // いちばん新しい CrosswordPuzzle.id（未生成なら null）
  /**
   * この単元で作ったパズルすべて（古い順）。作り直しても以前のパズルを解き直せるように残す。
   * この項目ができる前のデータは無いので、lecturePuzzleIds() で読む。
   */
  puzzleIds?: string[];
}

/** 単元で作ったパズルすべて（古い順）。 */
export const lecturePuzzleIds = (lecture: Lecture): string[] =>
  lecture.puzzleIds ?? (lecture.puzzleId ? [lecture.puzzleId] : []);

/** 概念（=クロスワードの1ワード）。学習到達度の最小単位。 */
export interface Concept {
  id: string; // 安定ID（lectureId + 正規化した答え）
  lectureId: string;
  term: string; // 答え（カタカナ/英語）
  clueText: string;
  aliases?: string[]; // 表記ゆれ
}

/** 解く前の自己申告（メタ認知）。※後続フェーズで導入予定。 */
export type SelfRating = 'know' | 'unsure' | 'dontknow';

/**
 * 1回の解答イベント（追記型ログ）。
 * これが一次データであり、MasteryState はここから再計算できる。
 */
export interface Attempt {
  id: string;
  userId: string;
  conceptId: string;
  lectureId: string;
  timestamp: number;

  // --- 行動シグナル ---
  correct: boolean; // 最終的に正解したか
  mistakeCount: number; // そのワードで誤答した回数
  usedAdditionalHint: boolean; // 追加ヒントを開いたか
  revealedAnswer: boolean; // 答え表示に頼ったか
  /**
   * この語の答えを最後に見た時刻（この解答より前。見ていなければ無し）。
   * 答えを見た後にリセットして解き直したときに付く。見た当日の解き直しは点数に上限を付ける
   * （utils/mastery.ts の afterRevealCap）。別のパズルで見た分は、解答の履歴から補う。
   */
  answerSeenAt?: number;
  solveTimeMs?: number; // そのワードを解くのにかかった時間
  crossingRatio?: number; // 0..1: 正解確定時に交差から先に埋まっていた割合
  selfRating?: SelfRating; // ※後続フェーズ。現段階では未使用
}

/**
 * 集計結果（Attempt から算出。キャッシュ）。
 * mastery は 0..1 の連続値、state はしきい値で分類した3領域。
 */
export interface MasteryState {
  userId: string;
  conceptId: string;
  mastery: number; // 0..1
  zone: MasteryZone;
  attemptCount: number;
  updatedAt: number;
}
