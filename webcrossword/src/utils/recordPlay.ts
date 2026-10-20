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

import type { Cell, CrosswordPuzzle, Direction } from '../types/crossword';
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

/** 記録候補の1件。signature は同一内容の重複記録を防ぐための鍵。 */
export interface ProgressItem {
  input: AttemptInput;
  signature: string;
}

export interface ProgressRecord {
  lectureId: string;
  lectureTitle: string;
  puzzleId: string;
  concepts: Concept[];
  /** 「全マス入力済み」のワードだけの記録候補（未入力のワードは含めない）。 */
  items: ProgressItem[];
}

/**
 * パズル単体に対応する lectureId（コースに紐づかない場合のフォールバック）。
 * コースの回に割り当てられたパズルは、その回の固定ID（lec-01 等）を使う。
 */
export function lectureIdForPuzzle(puzzleId: string): string {
  return `lec-${puzzleId}`;
}

/** パズルの全ワード（ヨコ→タテ）を方向つきで列挙する。 */
function allCluesOf(puzzle: CrosswordPuzzle) {
  return [
    ...puzzle.clues.across.map((c) => ({ clue: c, direction: 'across' as Direction })),
    ...puzzle.clues.down.map((c) => ({ clue: c, direction: 'down' as Direction })),
  ];
}

/**
 * パズルの各ワードから Concept を導出する。
 * 生成時点（プレイ前）に概念を登録しておくのに使う。conceptId は
 * 「回ID + 方向-番号」で安定させる。
 */
export function conceptsFromPuzzle(
  puzzle: CrosswordPuzzle,
  lectureId: string,
): Concept[] {
  return allCluesOf(puzzle).map(({ clue, direction }) => ({
    id: `${lectureId}::${clueKey(direction, clue.number)}`,
    lectureId,
    term: clue.answer,
    clueText: clue.text,
  }));
}

/** 1つのワードを構成するセルを取り出す（盤面外・未生成は undefined）。 */
function cellsOfClue(
  puzzle: CrosswordPuzzle,
  startPosition: { x: number; y: number },
  length: number,
  direction: Direction,
): (Cell | undefined)[] {
  const cells: (Cell | undefined)[] = [];
  for (let i = 0; i < length; i++) {
    const cx = direction === 'across' ? startPosition.x + i : startPosition.x;
    const cy = direction === 'down' ? startPosition.y + i : startPosition.y;
    cells.push(puzzle.grid[cy]?.[cx]);
  }
  return cells;
}

/** セルの入力が正答と一致するか（英語は大文字小文字を無視）。 */
function cellMatches(userInput: string | undefined, letter: string | undefined, lang: string): boolean {
  if (!userInput || !letter) return false;
  return lang === 'en' ? userInput.toUpperCase() === letter.toUpperCase() : userInput === letter;
}

/**
 * 現在の盤面から、「全マス入力済み」のワードだけを Attempt 候補にする。
 * 未完成でも“やってあるところ”をダッシュボードに反映するための要。
 * 正誤はその時点の入力から判定する（間違ったまま埋めたワードは correct=false）。
 * @param lectureId 紐づく回のID（省略時はパズル単体IDにフォールバック）
 */
export function buildProgressRecord(
  puzzle: CrosswordPuzzle,
  instr: PlayInstrumentation,
  lectureId: string = lectureIdForPuzzle(puzzle.id),
): ProgressRecord {
  const concepts = conceptsFromPuzzle(puzzle, lectureId);
  const items: ProgressItem[] = [];

  for (const { clue, direction } of allCluesOf(puzzle)) {
    const cells = cellsOfClue(puzzle, clue.startPosition, clue.length, direction);
    // 全マス入力済みのワードだけ記録する（途中のワードは未知のまま）。
    if (cells.length === 0 || !cells.every((c) => c && c.userInput)) continue;

    const correct = cells.every((c) => cellMatches(c?.userInput, c?.letter, puzzle.language));
    const content = cells.map((c) => c?.userInput ?? '').join('');
    const key = clueKey(direction, clue.number);
    const conceptId = `${lectureId}::${key}`;
    const firstInput = instr.wordFirstInputAt[key];

    const input: AttemptInput = {
      conceptId,
      lectureId,
      timestamp: instr.completedAt,
      correct,
      mistakeCount: instr.wordMistakes[key] ?? 0,
      usedAdditionalHint: !!instr.additionalHintUsed[key],
      revealedAnswer: !!instr.revealedClues[key],
      solveTimeMs:
        firstInput != null ? Math.max(0, instr.completedAt - firstInput) : undefined,
      crossingRatio: undefined, // v1: 未計測
    };

    items.push({
      input,
      signature: `${conceptId}|${content}|${correct ? 1 : 0}|${input.revealedAnswer ? 1 : 0}`,
    });
  }

  return {
    lectureId,
    lectureTitle: puzzle.title,
    puzzleId: puzzle.id,
    concepts,
    items,
  };
}
