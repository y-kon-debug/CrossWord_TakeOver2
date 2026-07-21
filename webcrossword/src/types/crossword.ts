/**
 * クロスワードパズルのTypeScript型定義
 * 日本語（カタカナ）クロスワードに対応
 */

// カタカナ文字の型（文字列だが、カタカナのみを想定）
export type KatakanaChar = string;

// セルの状態
export interface Cell {
  letter?: KatakanaChar; // カタカナ1文字 (例: "ア", "カ", "サ")
  userInput?: KatakanaChar; // ユーザー入力
  isBlocked: boolean; // 黒マス
  number?: number; // セル番号（ヒント番号）
  composingText?: string; // IME入力中の一時状態
}

// 方向
export type Direction = 'across' | 'down';

// 追加ヒント情報
export interface AdditionalHint {
  type: 'text' | 'image' | 'video' | 'audio';
  content: string; // テキスト内容またはメディアファイルのURL
  title?: string; // ダイアログのタイトル（オプション）
  description?: string; // メディアの説明文（オプション）
}

// ヒント（手がかり）
export interface Clue {
  number: number;
  text: string; // 日本語ヒント文
  answer: string; // カタカナ答え (例: "アプリケーション")
  startPosition: { x: number; y: number };
  length: number; // 文字数
  direction: Direction;
  // 追加ヒント機能
  additionalHint?: AdditionalHint;
}

// クロスワードパズル全体のデータ
export interface CrosswordPuzzle {
  id: string;
  title: string;
  size: { width: number; height: number };
  grid: Cell[][];
  clues: {
    across: Clue[];
    down: Clue[];
  };
  language: 'ja' | 'en'; // 日本語または英語
  difficulty?: 'easy' | 'normal' | 'hard'; // 生成時に指定された難易度
  author?: string;
  createdAt?: string;
}

// 日本語入力状態管理
export interface InputState {
  isComposing: boolean; // IME変換中かどうか
  composingText: string; // 変換中のテキスト
  confirmedText: string; // 確定済みテキスト
}

// ゲーム状態
export interface GameState {
  puzzle: CrosswordPuzzle;
  currentCell: { x: number; y: number } | null;
  currentDirection: Direction;
  selectedClue: Clue | null;
  isCompleted: boolean;
  startTime: number;
  endTime?: number;
  inputState: InputState;
  mistakes: number;
}

// ゲーム進行状況（保存用）
export interface GameProgress {
  puzzleId: string;
  grid: Cell[][];
  currentCell: { x: number; y: number } | null;
  currentDirection: Direction;
  startTime: number;
  lastSavedAt: number;
  mistakes: number;
  // パズル画面を開いている間だけ加算した実プレイ時間(ms)。
  accumulatedTime?: number;
}

// ユーザー設定
export interface UserSettings {
  showTimer: boolean;
  showMistakes: boolean;
  autoCheckAnswers: boolean;
  soundEnabled: boolean;
  theme: 'light' | 'dark';
}

// パズル一覧アイテム
export interface PuzzleListItem {
  id: string;
  title: string;
  size: { width: number; height: number };
  isCompleted: boolean;
  progress?: number; // 0-100
}
