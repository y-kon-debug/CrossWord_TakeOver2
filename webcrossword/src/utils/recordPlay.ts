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
 *   - answerSeenAt   : 答えを見た後にリセットして解き直したとき、答えを最後に見た時刻
 *   - solveTimeMs    : そのワードに最初に入力した時刻→そのワードの全マスが最後に埋まった時刻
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
  /** clueKey -> そのワードの答えを最後に見た時刻(ms)。リセットしても消さない */
  answerSeenAt?: Record<string, number>;
  /** clueKey -> そのワードに最初に入力した時刻(ms) */
  wordFirstInputAt: Record<string, number>;
  /** clueKey -> そのワードの全マスが最後に埋まった時刻(ms)。無ければ completedAt を使う */
  wordFilledAt?: Record<string, number>;
  /** 完成時刻(ms) */
  completedAt: number;
}

/** recordAttempt に渡す形（id/userId はストアが付与）。 */
export type AttemptInput = Omit<Attempt, 'id' | 'userId'>;

/** 記録候補の1件。 */
export interface ProgressItem {
  input: AttemptInput;
  /** どの語か（方向-番号） */
  clueKey: string;
  /**
   * いま盤面に埋まっている内容。前回記録した内容と同じなら記録しない
   * （開き直しや何度もチェックを押したときの二重記録を防ぐ鍵）。
   */
  content: string;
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
 * 記録候補のうち、前回記録したときと内容が変わった語だけを返す。
 * 開き直したときや何度もチェックを押したときに、同じ答えを二度記録しないための絞り込み。
 * @param recordedContent clueKey -> 最後に記録したときの内容
 */
export function itemsToRecord(
  items: ProgressItem[],
  recordedContent: Record<string, string>,
): ProgressItem[] {
  return items.filter((it) => recordedContent[it.clueKey] !== it.content);
}

/**
 * パズル単体に対応する lectureId（コースに紐づかない場合のフォールバック）。
 * コースの単元に割り当てられたパズルは、その単元のID（basicai2026:intro 等）を使う。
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

/** 答えの表記をそろえる（全角半角・前後の空白・英字の大小を区別しない）。 */
export function normalizeTerm(term: string): string {
  return term.normalize('NFKC').trim().toUpperCase();
}

/**
 * 概念（語）のID。「単元ID + 語」で決める。
 * 盤面上の位置（ヨコ1など）ではなく語そのもので決めるので、
 * 同じ単元で作り直したパズルに同じ語が出れば、到達度は同じ概念に積み上がる（=復習）。
 * 逆に、別の語が同じ位置に来ても前の語の記録を引き継がない。
 */
export function conceptIdFor(lectureId: string, term: string): string {
  return `${lectureId}::${normalizeTerm(term)}`;
}

/**
 * パズルの各ワードから Concept を導出する。
 * 生成時点（プレイ前）に概念を登録しておくのに使う。
 */
export function conceptsFromPuzzle(
  puzzle: CrosswordPuzzle,
  lectureId: string,
): Concept[] {
  return allCluesOf(puzzle).map(({ clue }) => ({
    id: conceptIdFor(lectureId, clue.answer),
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
 * 「答えを表示」で見た語の記録上の内容。見た時点で1回だけ記録し、その後に答えを書き写しても
 * 内容が変わらないので二度記録しない（リセットするとまた記録できる）。
 */
export const REVEALED_CONTENT = '\u0000revealed';

/**
 * 現在の盤面から、「全マス入力済み」のワードと「答えを表示」で見たワードを Attempt 候補にする。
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
    const key = clueKey(direction, clue.number);
    const revealedAnswer = !!instr.revealedClues[key];
    const filled = cells.length > 0 && cells.every((c) => c && c.userInput);
    // 全マス入力済みのワードと、答えを見て諦めたワードを記録する（途中のワードは記録しない）。
    if (!filled && !revealedAnswer) continue;

    const correct = filled && cells.every((c) => cellMatches(c?.userInput, c?.letter, puzzle.language));
    const content = revealedAnswer ? REVEALED_CONTENT : cells.map((c) => c?.userInput ?? '').join('');
    const conceptId = conceptIdFor(lectureId, clue.answer);
    const firstInput = revealedAnswer ? undefined : instr.wordFirstInputAt[key];
    const answerSeenAt = revealedAnswer ? undefined : instr.answerSeenAt?.[key];

    const input: AttemptInput = {
      conceptId,
      lectureId,
      timestamp: instr.completedAt,
      correct,
      mistakeCount: instr.wordMistakes[key] ?? 0,
      usedAdditionalHint: !!instr.additionalHintUsed[key],
      revealedAnswer,
      ...(answerSeenAt != null ? { answerSeenAt } : {}),
      solveTimeMs:
        firstInput != null
          ? Math.max(0, (instr.wordFilledAt?.[key] ?? instr.completedAt) - firstInput)
          : undefined,
      crossingRatio: undefined, // v1: 未計測
    };

    items.push({
      input,
      clueKey: key,
      content,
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
