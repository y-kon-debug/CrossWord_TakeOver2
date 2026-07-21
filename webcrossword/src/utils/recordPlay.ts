/**
 * プレイ実績 → 学習到達度データ（Concept / Attempt）への変換（純粋関数）
 *
 * パズル完成時に、各ワード（=Concept）について解答過程の行動シグナルを
 * Attempt として書き出す。判定ロジックは持たず（mastery.ts が担う）、
 * ここは「プレイ中に集めた計測値」を Attempt の形に写すだけ。
 *
 * v1 で計測するシグナル:
 *   - correct        : 完成時は全ワード正解なので true
 *   - mistakeCount   : チェックでそのワードが「全埋め かつ 誤り」だった回数
 *   - usedAdditionalHint : 追加ヒントを開いたか
 *   - revealedAnswer : 「答えを表示」した時点で未完成だったワードか（=諦め）
 *   - solveTimeMs    : そのワードに最初に入力した時刻→完成時刻（近似）
 *   - crossingRatio  : v1 では未計測（undefined）。交差依存の厳密計測は今後の課題。
 */

import type { CrosswordPuzzle, Direction } from '../types/crossword';
import type { Attempt, Concept } from '../types/learning';

/** ワードを一意に識別するキー（方向+番号）。計測の集計キーに使う。 */
export function clueKey(direction: Direction, number: number): string {
  return `${direction}-${number}`;
}

/** プレイ中に集めた計測値。 */
export interface PlayInstrumentation {
  /** clueKey -> そのワードが「全埋め かつ 誤り」でチェックされた回数 */
  wordMistakes: Record<string, number>;
  /** clueKey -> 追加ヒントを開いたか */
  additionalHintUsed: Record<string, boolean>;
  /** clueKey -> 「答えを表示」時点で未完成だったか（諦め） */
  revealedClues: Record<string, boolean>;
  /** clueKey -> そのワードに最初に入力した時刻(ms) */
  wordFirstInputAt: Record<string, number>;
  /** 完成時刻(ms) */
  completedAt: number;
}

/** recordAttempt に渡す形（id/userId はストアが付与）。 */
export type AttemptInput = Omit<Attempt, 'id' | 'userId'>;

export interface PlayRecord {
  lectureId: string;
  lectureTitle: string;
  puzzleId: string;
  concepts: Concept[];
  attempts: AttemptInput[];
}

/** パズルに対応する lectureId。1パズル=1学習単位として扱う（v1）。 */
export function lectureIdForPuzzle(puzzleId: string): string {
  return `lec-${puzzleId}`;
}

/**
 * パズル＋計測値から、登録すべき Concept と Attempt を組み立てる。
 */
export function buildPlayRecord(
  puzzle: CrosswordPuzzle,
  instr: PlayInstrumentation,
): PlayRecord {
  const lectureId = lectureIdForPuzzle(puzzle.id);
  const concepts: Concept[] = [];
  const attempts: AttemptInput[] = [];

  const allClues = [
    ...puzzle.clues.across.map((c) => ({ clue: c, direction: 'across' as Direction })),
    ...puzzle.clues.down.map((c) => ({ clue: c, direction: 'down' as Direction })),
  ];

  for (const { clue, direction } of allClues) {
    const key = clueKey(direction, clue.number);
    const conceptId = `${lectureId}::${key}`;

    concepts.push({
      id: conceptId,
      lectureId,
      term: clue.answer,
      clueText: clue.text,
    });

    const firstInput = instr.wordFirstInputAt[key];
    attempts.push({
      conceptId,
      lectureId,
      timestamp: instr.completedAt,
      correct: true, // 完成時は全ワード正解
      mistakeCount: instr.wordMistakes[key] ?? 0,
      usedAdditionalHint: !!instr.additionalHintUsed[key],
      revealedAnswer: !!instr.revealedClues[key],
      solveTimeMs:
        firstInput != null ? Math.max(0, instr.completedAt - firstInput) : undefined,
      crossingRatio: undefined, // v1: 未計測
    });
  }

  return {
    lectureId,
    lectureTitle: puzzle.title,
    puzzleId: puzzle.id,
    concepts,
    attempts,
  };
}
