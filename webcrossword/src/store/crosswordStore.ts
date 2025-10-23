import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type {
  CrosswordPuzzle,
  Direction,
  Clue,
  InputState,
  GameProgress,
  UserSettings,
} from '../types/crossword'

interface CrosswordStore {
  // 現在のパズル
  puzzle: CrosswordPuzzle | null;

  // ゲーム状態
  currentCell: { x: number; y: number } | null;
  currentDirection: Direction;
  selectedClue: Clue | null;
  isCompleted: boolean;
  startTime: number | null;
  endTime: number | null;
  mistakes: number;

  // 日本語入力状態
  inputState: InputState;

  // ユーザー設定
  settings: UserSettings;

  // 保存済み進行状況
  savedProgress: Record<string, GameProgress>;

  // アクション
  setPuzzle: (puzzle: CrosswordPuzzle) => void;
  setCurrentCell: (x: number, y: number) => void;
  setCurrentDirection: (direction: Direction) => void;
  setSelectedClue: (clue: Clue | null) => void;
  updateCell: (x: number, y: number, letter: string) => void;
  clearCell: (x: number, y: number) => void;
  setInputState: (state: Partial<InputState>) => void;
  checkCompletion: () => boolean;
  saveProgress: () => void;
  loadProgress: (puzzleId: string) => void;
  resetGame: () => void;
  updateSettings: (settings: Partial<UserSettings>) => void;
}

const initialInputState: InputState = {
  isComposing: false,
  composingText: '',
  confirmedText: '',
}

const defaultSettings: UserSettings = {
  showTimer: true,
  showMistakes: true,
  autoCheckAnswers: false,
  soundEnabled: true,
  theme: 'light',
}

export const useCrosswordStore = create<CrosswordStore>()(
  persist(
    (set, get) => ({
      // 初期状態
      puzzle: null,
      currentCell: null,
      currentDirection: 'across',
      selectedClue: null,
      isCompleted: false,
      startTime: null,
      endTime: null,
      mistakes: 0,
      inputState: initialInputState,
      settings: defaultSettings,
      savedProgress: {},

      // パズルを設定
      setPuzzle: (puzzle) => {
        set({
          puzzle,
          currentCell: null,
          selectedClue: null,
          isCompleted: false,
          startTime: Date.now(),
          endTime: null,
          mistakes: 0,
          inputState: initialInputState,
        })
      },

      // 現在のセルを設定
      setCurrentCell: (x, y) => {
        const { puzzle } = get()
        if (!puzzle) return

        set({ currentCell: { x, y } })
      },

      // 現在の方向を設定
      setCurrentDirection: (direction) => {
        set({ currentDirection: direction })
      },

      // 選択されたヒントを設定
      setSelectedClue: (clue) => {
        set({ selectedClue: clue })
      },

      // セルを更新
      updateCell: (x, y, letter) => {
        const { puzzle } = get()
        if (!puzzle) return

        const newGrid = puzzle.grid.map((row, rowIndex) =>
          row.map((cell, colIndex) => {
            if (rowIndex === y && colIndex === x) {
              return { ...cell, userInput: letter }
            }
            return cell
          })
        )

        set({
          puzzle: { ...puzzle, grid: newGrid },
        })

        // 自動チェック機能が有効な場合、完成判定を行う
        if (get().settings.autoCheckAnswers) {
          get().checkCompletion()
        }
      },

      // セルをクリア
      clearCell: (x, y) => {
        const { puzzle } = get()
        if (!puzzle) return

        const newGrid = puzzle.grid.map((row, rowIndex) =>
          row.map((cell, colIndex) => {
            if (rowIndex === y && colIndex === x) {
              return { ...cell, userInput: undefined }
            }
            return cell
          })
        )

        set({
          puzzle: { ...puzzle, grid: newGrid },
        })
      },

      // 入力状態を設定
      setInputState: (state) => {
        set({
          inputState: { ...get().inputState, ...state },
        })
      },

      // 完成判定
      checkCompletion: () => {
        const { puzzle } = get()
        if (!puzzle) return false

        let isComplete = true
        let mistakeCount = 0

        puzzle.grid.forEach((row) => {
          row.forEach((cell) => {
            if (!cell.isBlocked) {
              if (!cell.userInput) {
                isComplete = false
              } else if (cell.letter && cell.userInput !== cell.letter) {
                isComplete = false
                mistakeCount++
              }
            }
          })
        })

        // 完成状態を常に更新する
        set({
          isCompleted: isComplete,
          endTime: isComplete ? Date.now() : null,
          mistakes: mistakeCount,
        })

        return isComplete
      },

      // 進行状況を保存
      saveProgress: () => {
        const { puzzle, currentCell, currentDirection, startTime, mistakes, savedProgress } = get()
        if (!puzzle || !startTime) return

        const progress: GameProgress = {
          puzzleId: puzzle.id,
          grid: puzzle.grid,
          currentCell,
          currentDirection,
          startTime,
          lastSavedAt: Date.now(),
          mistakes,
        }

        set({
          savedProgress: {
            ...savedProgress,
            [puzzle.id]: progress,
          },
        })
      },

      // 進行状況を読み込み
      loadProgress: (puzzleId) => {
        const { savedProgress } = get()
        const progress = savedProgress[puzzleId]

        if (progress && get().puzzle) {
          set({
            puzzle: { ...get().puzzle!, grid: progress.grid },
            currentCell: progress.currentCell,
            currentDirection: progress.currentDirection,
            startTime: progress.startTime,
            mistakes: progress.mistakes,
          })
        }
      },

      // ゲームをリセット
      resetGame: () => {
        const { puzzle } = get()
        if (!puzzle) return

        const resetGrid = puzzle.grid.map((row) =>
          row.map((cell) => ({ ...cell, userInput: undefined }))
        )

        set({
          puzzle: { ...puzzle, grid: resetGrid },
          currentCell: null,
          selectedClue: null,
          isCompleted: false,
          startTime: Date.now(),
          endTime: null,
          mistakes: 0,
          inputState: initialInputState,
        })
      },

      // 設定を更新
      updateSettings: (newSettings) => {
        set({
          settings: { ...get().settings, ...newSettings },
        })
      },
    }),
    {
      name: 'crossword-storage',
      partialize: (state) => ({
        savedProgress: state.savedProgress,
        settings: state.settings,
      }),
    }
  )
)
