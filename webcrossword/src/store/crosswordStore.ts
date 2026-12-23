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
import { generateCrossword, APIError, type CourseGenerationRequest } from '../services/api'
import { clueKey } from '../utils/recordPlay'
import { useLearningStore } from './learningStore'

/**
 * 開き直しても引き継ぐ、語ごとの計測値（参加者×パズルごとに自動保存）。
 * これが画面を開いている間だけの値だと、保存した盤面を開き直したときに
 * 「答えを見た」「ミスした」が消え、同じ答えが「自力で正解」として再記録されてしまう。
 */
export interface PlayMeta {
  wordMistakes: Record<string, number>
  additionalHintUsed: Record<string, boolean>
  revealedClues: Record<string, boolean>
  /** clueKey -> そのワードの答えを最後に見た時刻。リセットしても消さない（見た当日の解き直しを区別するため） */
  answerSeenAt: Record<string, number>
  /** clueKey -> 最後に記録したときに埋まっていた内容 */
  recordedContent: Record<string, string>
}

const emptyPlayMeta = (): PlayMeta => ({
  wordMistakes: {},
  additionalHintUsed: {},
  revealedClues: {},
  answerSeenAt: {},
  recordedContent: {},
})

/**
 * 参加者×パズルのキー。保存した盤面や計測値を参加者ごとに分け、
 * 同じ端末で別の参加者が開いたときに前の人の答えが混ざらないようにする。
 * 参加者は「いま学習データを読み込んでいる参加者」を使う。ID入力欄の値は
 * 「変更」を押した瞬間に空になるが、その直後にパズル画面を閉じるときの記録は
 * まだ前の参加者のものとして保存しなければならないため。
 */
export const playerPuzzleKey = (puzzleId: string) =>
  `${useLearningStore.getState().userId}::${puzzleId}`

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

  // タイマー（パズル画面を開いている間だけ進む）
  // accumulatedTime: 確定済みの実プレイ時間(ms)
  // timerRunningSince: 現在計測中ならその開始時刻、停止中は null
  accumulatedTime: number;
  timerRunningSince: number | null;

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

  // --- 学習到達度の計測（プレイ中に収集し、完成時に Attempt へ変換する） ---
  // キーは clueKey(direction, number)。詳細は utils/recordPlay.ts。
  wordMistakes: Record<string, number>; // 全埋め かつ 誤りでチェックされた回数
  additionalHintUsed: Record<string, boolean>; // 追加ヒントを開いたワード
  revealedClues: Record<string, boolean>; // 答え表示時に未完成だったワード（リセットで消す）
  answerSeenAt: Record<string, number>; // ワードの答えを最後に見た時刻（リセットしても残す）
  wordFirstInputAt: Record<string, number>; // ワードに最初に入力した時刻（画面を開いている間だけ）
  wordFilledAt: Record<string, number>; // ワードの全マスが最後に埋まった時刻（画面を開いている間だけ）
  recordedContent: Record<string, string>; // 最後に記録したときの各語の内容
  attemptsRecorded: boolean; // このパズルの完成を既に記録済みか
  /** 参加者×パズルごとに自動保存した計測値（開き直したときに復元する） */
  playMeta: Record<string, PlayMeta>;
  lastCheckedAt: number; // 手動「チェック」を押した時刻（進捗記録のトリガ）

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
  checkCompletion: (countMistakes?: boolean) => boolean;
  saveProgress: () => void;
  loadProgress: (puzzleId: string) => void;
  resetGame: () => void;
  updateSettings: (settings: Partial<UserSettings>) => void;
  toggleShowAnswers: () => void;

  // 生成関連のアクション 追加difficulty?: string
  /**
   * course を渡すと、その出題語リストから盤面を作る（コースの単元用）。
   * パズルIDは生成前に決めてサーバにも渡す（サーバの生成記録と解答記録を突き合わせるため）。
   */
  generatePuzzle: (
    urls: string[],
    files: File[],
    lang?: string,
    difficulty?: string,
    course?: Omit<CourseGenerationRequest, 'puzzleId'>,
  ) => Promise<string>;
  setGenerationProgress: (progress: number, stage?: string) => void;
  setGenerationError: (error: string | null) => void;
  clearGenerationState: () => void;
  clearIncorrectCells: () => void;

  // 学習到達度計測のアクション
  markAdditionalHintUsed: (direction: Direction, number: number) => void;
  markAttemptsRecorded: () => void;
  /** 記録した語とその内容を覚える（同じ内容を二度記録しないため） */
  markWordsRecorded: (entries: Array<[clueKey: string, content: string]>) => void;
  /** 現在の計測値を参加者×パズルのキーで保存する */
  snapshotPlayMeta: () => void;
  /** 参加者が変わったとき、開いているパズルと計測値を手放す（前の人の答えを持ち越さない） */
  clearCurrentPuzzle: () => void;

  // タイマー制御（パズル画面のマウント/アンマウントで呼ぶ）
  startTimer: () => void;
  pauseTimer: () => void;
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
}

/** 全マスが正しく埋まっているか（英語は大文字小文字を区別しない）。 */
function isPuzzleSolved(puzzle: CrosswordPuzzle | null): boolean {
  if (!puzzle) return false
  const same = (a?: string, b?: string) =>
    puzzle.language === 'en' ? (a ?? '').toUpperCase() === (b ?? '').toUpperCase() : a === b
  return puzzle.grid.every((row) => row.every((cell) => cell.isBlocked || (!!cell.userInput && same(cell.userInput, cell.letter))))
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
      accumulatedTime: 0,
      timerRunningSince: null,
      showAnswers: false,
      inputState: initialInputState,
      settings: defaultSettings,
      savedProgress: {},

      // 追加
      savedPuzzles: {},

      // 学習到達度計測の初期状態
      wordMistakes: {},
      additionalHintUsed: {},
      revealedClues: {},
      answerSeenAt: {},
      wordFirstInputAt: {},
      wordFilledAt: {},
      recordedContent: {},
      attemptsRecorded: false,
      lastCheckedAt: 0,
      playMeta: {},

      // 生成関連の初期状態
      isGenerating: false,
      generationProgress: 0,
      generationStage: '',
      generationError: null,

      // パズルを設定（同じ参加者が以前に開いたパズルなら、語ごとの計測値を復元する）
      setPuzzle: (puzzle) => {
        const meta = get().playMeta[playerPuzzleKey(puzzle.id)] ?? emptyPlayMeta()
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
          // タイマーもリセット（画面を開いたときに開始する）
          accumulatedTime: 0,
          timerRunningSince: null,
          // 語ごとの計測値は保存分を復元（初めてのパズルなら空）。
          // 最初の入力時刻だけは引き継がない（引き継ぐと、閉じていた間の時間まで
          // 解答時間に入ってしまうため。開き直した後の入力から測り直す）。
          wordMistakes: meta.wordMistakes,
          additionalHintUsed: meta.additionalHintUsed,
          revealedClues: meta.revealedClues,
          // この項目ができる前の保存分は、答えを見た時刻が分からない。「答えを見た」印が
          // 残っている語は、リセットしたときに今日見たものとして扱う（resetGame）
          answerSeenAt: meta.answerSeenAt ?? {},
          recordedContent: meta.recordedContent,
          wordFirstInputAt: {},
          wordFilledAt: {},
          attemptsRecorded: false,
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

        // このセルを含むワード（ヨコ・タテ）について、最初の入力時刻と、全マスが埋まった時刻を記録する。
        // solveTimeMs（そのワードにかかった時間）= 全マスが埋まった時刻 − 最初の入力時刻。
        // 埋め終わった後に他の語を解いていた時間は数えない。書き直して埋め直したら、その時刻に更新する。
        const firstInput = { ...get().wordFirstInputAt }
        const filledAt = { ...get().wordFilledAt }
        const now = Date.now()
        const markFilled = (clue: Clue, k: string) => {
          const filled = Array.from({ length: clue.length }, (_, i) =>
            clue.direction === 'across'
              ? newGrid[clue.startPosition.y]?.[clue.startPosition.x + i]
              : newGrid[clue.startPosition.y + i]?.[clue.startPosition.x],
          ).every((cell) => !!cell?.userInput)
          if (filled) filledAt[k] = now
        }
        const across = puzzle.clues.across.find(
          (c) => c.startPosition.y === y && x >= c.startPosition.x && x < c.startPosition.x + c.length
        )
        const down = puzzle.clues.down.find(
          (c) => c.startPosition.x === x && y >= c.startPosition.y && y < c.startPosition.y + c.length
        )
        if (across) {
          const k = clueKey('across', across.number)
          if (firstInput[k] === undefined) firstInput[k] = now
          if (letter) markFilled(across, k)
        }
        if (down) {
          const k = clueKey('down', down.number)
          if (firstInput[k] === undefined) firstInput[k] = now
          if (letter) markFilled(down, k)
        }

        set({
          puzzle: { ...puzzle, grid: newGrid },
          wordFirstInputAt: firstInput,
          wordFilledAt: filledAt,
        })

        // 自動チェック機能が有効な場合、完成判定を行う（間違ったマスも赤く示す）。
        // 無効でも、全マス正しく埋まったら完成にする（完成時に解答を記録するため）。
        // このときは間違いが1つも無いので、正誤のヒントにはならない。
        if (get().settings.autoCheckAnswers || (!get().isCompleted && isPuzzleSolved(get().puzzle))) {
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

      // 完成判定。countMistakes=true のとき（チェックボタン押下時）のみ、
      // ワード単位でミス回数を累積加算する。
      checkCompletion: (countMistakes = false) => {
        const { puzzle } = get()
        if (!puzzle) return false

        // セルの正誤判定（英語は大文字小文字を区別しない）
        const isCorrect = (userInput?: string, letter?: string): boolean =>
          puzzle.language === 'en'
            ? (userInput ?? '').toUpperCase() === (letter ?? '').toUpperCase()
            : userInput === letter

        // セル単位の走査（完成判定＋誤答マスのハイライト用）
        let isComplete = true
        const incorrectCells: Array<{ x: number; y: number }> = []

        puzzle.grid.forEach((row, y) => {
          row.forEach((cell, x) => {
            if (!cell.isBlocked) {
              if (!cell.userInput) {
                isComplete = false
              } else if (cell.letter && !isCorrect(cell.userInput, cell.letter)) {
                isComplete = false
                incorrectCells.push({ x, y })
              }
            }
          })
        })

        // ミス回数はワード（行・列）単位で数える:
        // ・そのワードの全マスが入力済み かつ 1マスでも間違っている → ミス1回
        // ・入力が途中／全く未入力のワードは数えない
        // これにより、1ワードずつ入力してチェックを繰り返しても、
        // 正解ワードや空欄によってミス回数が水増しされない。
        let wordMistakes = 0
        // ワード単位の誤答回数（学習到達度計測用）。チェック押下時のみ加算する。
        const perWordMistakes = { ...get().wordMistakes }
        const allClues = [...puzzle.clues.across, ...puzzle.clues.down]
        for (const clue of allClues) {
          let allFilled = true
          let anyWrong = false
          for (let i = 0; i < clue.length; i++) {
            const cx = clue.direction === 'across' ? clue.startPosition.x + i : clue.startPosition.x
            const cy = clue.direction === 'down' ? clue.startPosition.y + i : clue.startPosition.y
            const cell = puzzle.grid[cy]?.[cx]
            if (!cell) continue
            if (!cell.userInput) {
              allFilled = false
              break
            }
            if (cell.letter && !isCorrect(cell.userInput, cell.letter)) {
              anyWrong = true
            }
          }
          if (allFilled && anyWrong) {
            wordMistakes++
            if (countMistakes) {
              const k = clueKey(clue.direction, clue.number)
              perWordMistakes[k] = (perWordMistakes[k] ?? 0) + 1
            }
          }
        }

        // 完成したらタイマーを止めて実プレイ時間を確定する。
        // （計測中でなければ何もしない＝二重計上を防ぐ）
        const since = get().timerRunningSince
        const timerFreeze =
          isComplete && since != null
            ? { accumulatedTime: get().accumulatedTime + (Date.now() - since), timerRunningSince: null }
            : {}

        set({
          isCompleted: isComplete,
          // 完成時刻は「最初に完成した瞬間」だけ記録する。
          // 既に記録済みなら上書きしない（チェックを押すたびに完成時刻が
          // 更新されてクリア時間が伸び続けるのを防ぐ）。
          endTime: isComplete ? (get().endTime ?? Date.now()) : null,
          ...timerFreeze,
          // チェックボタン押下時のみ、間違ったワード数を既存のミス回数に累積加算し、
          // 進捗記録のトリガとして lastCheckedAt を更新する
          ...(countMistakes
            ? { mistakes: get().mistakes + wordMistakes, wordMistakes: perWordMistakes, lastCheckedAt: Date.now() }
            : {}),
          incorrectCells,
        })

        // 語ごとのミス回数が増えたので保存しておく（開き直しても消えないように）
        if (countMistakes) get().snapshotPlayMeta()

        return isComplete
      },

      // 進行状況を保存
      saveProgress: () => {
        const { puzzle, currentCell, currentDirection, startTime, mistakes, savedProgress, timerRunningSince, accumulatedTime } = get()
        if (!puzzle || !startTime) return

        // 計測中なら現時点までを確定してから保存する（走行は継続＝再アンカー）。
        let acc = accumulatedTime
        if (timerRunningSince != null) {
          const now = Date.now()
          acc = accumulatedTime + (now - timerRunningSince)
          set({ accumulatedTime: acc, timerRunningSince: now })
        }

        const progress: GameProgress = {
          puzzleId: puzzle.id,
          grid: puzzle.grid,
          currentCell,
          currentDirection,
          startTime,
          lastSavedAt: Date.now(),
          mistakes,
          accumulatedTime: acc,
        }

        set({
          savedProgress: {
            ...savedProgress,
            [playerPuzzleKey(puzzle.id)]: progress,
          },
        })
      },

      // 進行状況を読み込み（いまの参加者が保存したものだけ）
      loadProgress: (puzzleId) => {
        const { savedProgress } = get()
        const progress = savedProgress[playerPuzzleKey(puzzleId)]

        if (progress && get().puzzle) {
          set({
            puzzle: { ...get().puzzle!, grid: progress.grid },
            currentCell: progress.currentCell,
            currentDirection: progress.currentDirection,
            startTime: progress.startTime,
            mistakes: progress.mistakes,
            // 保存済みの実プレイ時間を復元。計測は画面表示時に再開する。
            accumulatedTime: progress.accumulatedTime ?? 0,
            timerRunningSince: null,
          })
        }
      },

      // ゲームをリセット
      resetGame: () => {
        const { puzzle, savedProgress } = get()
        if (!puzzle) return

        const resetGrid = puzzle.grid.map((row) =>
          row.map((cell) => ({ ...cell, userInput: undefined }))
        )

        // 保存済みの進行状況も削除する。
        // これをしないと、リセットしても再読み込み時に savedProgress から
        // リセット前の入力が復元されてしまい、「リセット＝白紙」が一貫しない。
        const newSavedProgress = { ...savedProgress }
        delete newSavedProgress[playerPuzzleKey(puzzle.id)]

        // 答えを見た時刻を残す。時刻が無い古い印は、いま見たものとして扱う
        const carriedAnswerSeenAt = { ...get().answerSeenAt }
        for (const [k, revealed] of Object.entries(get().revealedClues)) {
          if (revealed && carriedAnswerSeenAt[k] == null) carriedAnswerSeenAt[k] = Date.now()
        }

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
          savedProgress: newSavedProgress,
          // タイマーもリセット（リセット＝白紙）
          accumulatedTime: 0,
          timerRunningSince: null,
          // ミス回数・記録済み内容・入力時刻は白紙に戻す。
          // 「答えを見た」印は消して、解き直しは普通に記録する。ただし答えを見た時刻は残し、
          // 見た当日の解き直しは点数に上限を付ける（覚えたての写しを「既知」にしないため。
          // 翌日以降の解き直しは復習として普通に採点する。utils/mastery.ts の afterRevealCap）。
          // 「追加ヒントを見た」は残す（ヒントは解き直しても同じものを見るため）。
          revealedClues: {},
          answerSeenAt: carriedAnswerSeenAt,
          wordMistakes: {},
          recordedContent: {},
          wordFirstInputAt: {},
          wordFilledAt: {},
          attemptsRecorded: false,
        })
        get().snapshotPlayMeta()
      },

      // 設定を更新
      updateSettings: (newSettings) => {
        set({
          settings: { ...get().settings, ...newSettings },
        })
      },

      // 答えの表示/非表示を切り替え
      toggleShowAnswers: () => {
        const willShow = !get().showAnswers
        const { puzzle } = get()

        // 「答えを表示」する瞬間、まだ完成していないワードを「諦め（revealed）」として
        // 記録する。既に自力で正解済みのワードは影響を受けない。
        if (willShow && puzzle) {
          const revealed = { ...get().revealedClues }
          const isCorrect = (u?: string, l?: string) =>
            puzzle.language === 'en'
              ? (u ?? '').toUpperCase() === (l ?? '').toUpperCase()
              : u === l
          for (const clue of [...puzzle.clues.across, ...puzzle.clues.down]) {
            let complete = true
            for (let i = 0; i < clue.length; i++) {
              const cx = clue.direction === 'across' ? clue.startPosition.x + i : clue.startPosition.x
              const cy = clue.direction === 'down' ? clue.startPosition.y + i : clue.startPosition.y
              const cell = puzzle.grid[cy]?.[cx]
              if (!cell || !cell.userInput || !isCorrect(cell.userInput, cell.letter)) {
                complete = false
                break
              }
            }
            if (!complete) revealed[clueKey(clue.direction, clue.number)] = true
          }
          const seenAt = { ...get().answerSeenAt }
          const now = Date.now()
          for (const k of Object.keys(revealed)) if (revealed[k]) seenAt[k] = now
          set({ showAnswers: willShow, revealedClues: revealed, answerSeenAt: seenAt })
          get().snapshotPlayMeta()
        } else {
          set({ showAnswers: willShow })
        }
      },

      // クロスワード生成  追加 , difficulty = 'normal'
      generatePuzzle: async (urls, files, lang = 'ja', difficulty = 'normal', course) => {
        const state = get()
        // 生成されたパズルのIDを生成（タイムスタンプベース）。サーバの生成記録にも同じIDを残す
        const puzzleId = `generated-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`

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
            },
            undefined,
            course ? { ...course, puzzleId } : undefined,
          )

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

      // 追加ヒントを開いたワードを記録
      markAdditionalHintUsed: (direction, number) => {
        const k = clueKey(direction, number)
        if (get().additionalHintUsed[k]) return
        set({ additionalHintUsed: { ...get().additionalHintUsed, [k]: true } })
        get().snapshotPlayMeta()
      },

      // このパズルの完成を Attempt として記録済みにする（二重記録防止）
      markAttemptsRecorded: () => {
        set({ attemptsRecorded: true })
      },

      markWordsRecorded: (entries) => {
        if (entries.length === 0) return
        const next = { ...get().recordedContent }
        for (const [k, content] of entries) next[k] = content
        set({ recordedContent: next })
        get().snapshotPlayMeta()
      },

      snapshotPlayMeta: () => {
        const { puzzle, wordMistakes, additionalHintUsed, revealedClues, answerSeenAt, recordedContent, playMeta } =
          get()
        if (!puzzle) return
        set({
          playMeta: {
            ...playMeta,
            [playerPuzzleKey(puzzle.id)]: {
              wordMistakes,
              additionalHintUsed,
              revealedClues,
              answerSeenAt,
              recordedContent,
            },
          },
        })
      },

      clearCurrentPuzzle: () => {
        set({
          puzzle: null,
          currentCell: null,
          selectedClue: null,
          isCompleted: false,
          startTime: null,
          endTime: null,
          mistakes: 0,
          incorrectCells: [],
          showAnswers: false,
          inputState: initialInputState,
          accumulatedTime: 0,
          timerRunningSince: null,
          ...emptyPlayMeta(),
          wordFirstInputAt: {},
          wordFilledAt: {},
          attemptsRecorded: false,
        })
      },

      // タイマー開始（パズル画面表示時）。完成後は動かさない。
      // 画面を開くたびに計測開始点を「今」に取り直す。これにより、
      // 万一前回の pause が漏れていても、画面を閉じていた間は決して数えない。
      startTimer: () => {
        if (get().isCompleted) return
        set({ timerRunningSince: Date.now() })
      },

      // タイマー停止（画面を離れるとき）。計測中の分を確定して止める。
      pauseTimer: () => {
        const since = get().timerRunningSince
        if (since == null) return
        set({
          accumulatedTime: get().accumulatedTime + (Date.now() - since),
          timerRunningSince: null,
        })
      },
    }),
    {
      name: 'crossword-storage',
      partialize: (state) => ({
        savedProgress: state.savedProgress,
        savedPuzzles: state.savedPuzzles,
        settings: state.settings,
        playMeta: state.playMeta,
      }),
    }
  )
)
