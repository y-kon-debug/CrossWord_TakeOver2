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
import { generateCrossword, APIError } from '../services/api'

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
  incorrectCells: Array<{ x: number; y: number }>;

  // 答え表示
  showAnswers: boolean;

  // 日本語入力状態
  inputState: InputState;

  // ユーザー設定
  settings: UserSettings;

  // 保存済み進行状況
  savedProgress: Record<string, GameProgress>;

  // 追加
  savedPuzzles: Record<string, CrosswordPuzzle>;


  // 生成関連の状態
  isGenerating: boolean;
  generationProgress: number;
  generationStage: string;
  generationError: string | null;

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
  toggleShowAnswers: () => void;

  // 生成関連のアクション 追加difficulty?: string
  generatePuzzle: (urls: string[], files: File[], lang?: string, difficulty?: string) => Promise<string>;
  setGenerationProgress: (progress: number, stage?: string) => void;
  setGenerationError: (error: string | null) => void;
  clearGenerationState: () => void;
  clearIncorrectCells: () => void;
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
      incorrectCells: [],
      showAnswers: false,
      inputState: initialInputState,
      settings: defaultSettings,
      savedProgress: {},

      // 追加
      savedPuzzles: {},

      // 生成関連の初期状態
      isGenerating: false,
      generationProgress: 0,
      generationStage: '',
      generationError: null,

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
          incorrectCells: [],
          showAnswers: false,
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
        const incorrectCells: Array<{ x: number; y: number }> = []

        puzzle.grid.forEach((row, y) => {
          row.forEach((cell, x) => {
            if (!cell.isBlocked) {
              if (!cell.userInput) {
                isComplete = false
              } else if (cell.letter) {
                // 英語の場合は大文字小文字を区別しない比較
                const isCorrect = puzzle.language === 'en'
                  ? cell.userInput.toUpperCase() === cell.letter.toUpperCase()
                  : cell.userInput === cell.letter

                if (!isCorrect) {
                  isComplete = false
                  mistakeCount++
                  incorrectCells.push({ x, y })
                }
              }
            }
          })
        })

        // 完成状態を常に更新する
        set({
          isCompleted: isComplete,
          endTime: isComplete ? Date.now() : null,
          mistakes: mistakeCount,
          incorrectCells,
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
          incorrectCells: [],
          showAnswers: false,
          inputState: initialInputState,
        })
      },

      // 設定を更新
      updateSettings: (newSettings) => {
        set({
          settings: { ...get().settings, ...newSettings },
        })
      },

      // 答えの表示/非表示を切り替え
      toggleShowAnswers: () => {
        set({ showAnswers: !get().showAnswers })
      },

      // クロスワード生成  追加 , difficulty = 'normal'
      generatePuzzle: async (urls, files, lang = 'ja', difficulty = 'normal') => {
        const state = get()

        try {
          // 生成開始
          set({
            isGenerating: true,
            generationProgress: 0,
            generationStage: '準備中...',
            generationError: null,
          })

          // API呼び出し（進行状況コールバック付き）
          const puzzle = await generateCrossword(
            urls,
            files,
            lang,
            // 追加
            difficulty,
            (progress, stage) => {
              state.setGenerationProgress(progress, stage)
            }
          )

          // 生成されたパズルのIDを生成（タイムスタンプベース）
          const puzzleId = `generated-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`

          // パズルにIDとタイトルを設定
          const puzzleWithId: CrosswordPuzzle = {
            ...puzzle,
            id: puzzleId,
            title: puzzle.title || `生成されたクロスワード ${new Date().toLocaleString()}`,
            difficulty: difficulty as 'easy' | 'normal' | 'hard',
            createdAt: new Date().toISOString(),
          }

          // 生成完了
          set({
            isGenerating: false,
            generationProgress: 100,
            generationStage: '完了',
            generationError: null,
          })

          // 生成されたパズルを保存
          set((currentState) => ({
            savedPuzzles: {
              ...currentState.savedPuzzles,
              [puzzleWithId.id]: puzzleWithId,
            },
          }))

          // 現在のパズルとして設定
          state.setPuzzle(puzzleWithId)


          return puzzleId

        } catch (error) {
          const errorMessage = error instanceof APIError
            ? error.message
            : error instanceof Error
              ? error.message
              : '予期しないエラーが発生しました'

          set({
            isGenerating: false,
            generationProgress: 0,
            generationStage: '',
            generationError: errorMessage,
          })

          throw error
        }
      },

      // 生成進行状況を設定
      setGenerationProgress: (progress, stage) => {
        set({
          generationProgress: Math.max(0, Math.min(100, progress)),
          ...(stage !== undefined && { generationStage: stage }),
        })
      },

      // 生成エラーを設定
      setGenerationError: (error) => {
        set({
          generationError: error,
        })
      },

      // 生成状態をクリア
      clearGenerationState: () => {
        set({
          isGenerating: false,
          generationProgress: 0,
          generationStage: '',
          generationError: null,
        })
      },

      // 間違ったセルをクリア
      clearIncorrectCells: () => {
        set({ incorrectCells: [] })
      },
    }),
    {
      name: 'crossword-storage',
      partialize: (state) => ({
        savedProgress: state.savedProgress,
        savedPuzzles: state.savedPuzzles,
        settings: state.settings,
}),
    }
  )
)
