import { useParams, useNavigate } from 'react-router-dom'
import { useCallback, useEffect, useRef, useState } from 'react'
import { useCrosswordStore } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { buildProgressRecord } from '../utils/recordPlay'
import { queueAttemptLogs } from '../services/logClient'
import { CrosswordGrid } from '../components/CrosswordGrid/CrosswordGrid'
import { CluePanel } from '../components/CluePanel/CluePanel'
import { GameControls } from '../components/GameControls/GameControls'
import '../styles/GamePage.css'

const DIFFICULTY_LABELS: Record<'easy' | 'normal' | 'hard', string> = {
  easy: 'かんたん',
  normal: 'ふつう',
  hard: 'むずかしい',
}

function GamePage() {
  const { puzzleId } = useParams<{ puzzleId: string }>()
  const navigate = useNavigate()
  // 追加savedPuzzles,
  const { puzzle, savedPuzzles, setPuzzle, loadProgress, isCompleted, mistakes, settings, clearGenerationState, startTimer, pauseTimer } = useCrosswordStore()
  const lastCheckedAt = useCrosswordStore((s) => s.lastCheckedAt)
  const [elapsedTime, setElapsedTime] = useState(0)

  // 学習到達度ストア（解答実績を Attempt として記録する）
  const ensureLoaded = useLearningStore((s) => s.ensureLoaded)
  const registerPlayedPuzzle = useLearningStore((s) => s.registerPlayedPuzzle)
  const ensureConcepts = useLearningStore((s) => s.ensureConcepts)
  const recordAttempt = useLearningStore((s) => s.recordAttempt)

  // 同一内容の重複記録を防ぐ signature 集合（パズルが変わったらリセット）。
  const recordedSigRef = useRef<Set<string>>(new Set())

  // ホーム画面に戻る処理（生成状態をリセット）
  const handleBackToHome = () => {
    clearGenerationState()
    navigate('/')
  }

  // パズルデータの読み込み
  useEffect(() => {
    if (!puzzleId) {
      clearGenerationState()
      navigate('/')
      return
    }

    // 特別なケース: "current" は現在生成されたパズル
    if (puzzleId === 'current') {
      if (!puzzle) {
        // パズルがない場合はホームページに戻る
        clearGenerationState()
        navigate('/')
        return
      }
      // 保存された進行状況があれば読み込む
      //loadProgress(puzzle.id)
      return
    }

if (puzzle && puzzle.id === puzzleId) {
  // loadProgress(puzzleId)
  return
}

const savedPuzzle = savedPuzzles[puzzleId]

if (savedPuzzle) {
  // まず生成直後の盤面をセットし、その上に保存済みの進行状況（入力内容・
  // 経過時間・ミス数）があれば復元する。ページ再読み込みやブラウザを閉じた後の
  // 「続きから」を実現する。setPuzzle→loadProgressの順で上書きする点が重要。
  setPuzzle(savedPuzzle)
  loadProgress(puzzleId)
  return
}

alert('パズルが見つかりません。新しいクロスワードを生成してください。')
clearGenerationState()
navigate('/')


      
  }, [puzzleId, navigate, puzzle, savedPuzzles, setPuzzle, loadProgress, clearGenerationState])

  // タイマー: パズル画面を開いている間だけ進める。
  // マウントで計測開始、アンマウント（画面を離れる）で停止・確定する。
  // 経過時間 = 確定済み(accumulatedTime) + 計測中の分。完成後は自動で止まる。
  // 依存は puzzle 全体ではなく id だけにする（入力のたびにタイマーを再始動しないため）。
  const activePuzzleId = puzzle?.id
  useEffect(() => {
    if (!activePuzzleId) return

    // 完成済みのパズルを開き直したときは計測を再開しない
    if (!isCompleted) startTimer()

    const interval = setInterval(() => {
      const s = useCrosswordStore.getState()
      const ms = s.accumulatedTime + (s.timerRunningSince ? Date.now() - s.timerRunningSince : 0)
      setElapsedTime(Math.floor(ms / 1000))
    }, 250)

    return () => {
      clearInterval(interval)
      pauseTimer()
    }
  }, [activePuzzleId, isCompleted, startTimer, pauseTimer])

  // 現在の盤面から「全マス入力済みのワード」を Attempt として記録する。
  // 全問正解でなくても“やってあるところ”をダッシュボードに反映するのが狙い。
  // 同一内容は signature で重複排除し、何度トリガされても二重記録しない。
  // 重要: 回の照合より前に ensureLoaded で学習データの読み込みを保証する
  // （割り当て済みの回を取りこぼして別番号の回が作られるのを防ぐ）。
  const recordProgress = useCallback(async () => {
    const st = useCrosswordStore.getState()
    if (!st.puzzle) return
    const currentPuzzle = st.puzzle
    const instr = {
      wordMistakes: st.wordMistakes,
      additionalHintUsed: st.additionalHintUsed,
      revealedClues: st.revealedClues,
      wordFirstInputAt: st.wordFirstInputAt,
      completedAt: Date.now(),
    }

    await ensureLoaded()
    const lecture = useLearningStore.getState().getLectureByPuzzleId(currentPuzzle.id)
    const record = buildProgressRecord(currentPuzzle, instr, lecture?.id)
    if (record.items.length === 0) return

    if (lecture) {
      await ensureConcepts(record.concepts)
    } else {
      await registerPlayedPuzzle(record.puzzleId, record.lectureTitle, record.concepts)
    }

    // 未記録の内容だけを記録（先に集合へ入れて同時トリガの二重記録も防ぐ）。
    const seen = recordedSigRef.current
    const fresh = record.items.filter((it) => !seen.has(it.signature))
    fresh.forEach((it) => seen.add(it.signature))
    for (const it of fresh) {
      await recordAttempt(it.input)
    }

    // 評価用ログ（CSV）にも送る。判定は今回の記録を反映した後の値。
    if (fresh.length > 0) {
      const ls = useLearningStore.getState()
      const termById = new Map(record.concepts.map((c) => [c.id, c.term]))
      queueAttemptLogs(
        fresh.map(({ input }) => {
          const m = ls.masteryByConcept[input.conceptId]
          return {
            participantId: ls.userId,
            clientTimestamp: input.timestamp,
            lectureId: input.lectureId,
            lectureTitle: lecture?.title ?? record.lectureTitle,
            puzzleId: record.puzzleId,
            difficulty: currentPuzzle.difficulty,
            conceptId: input.conceptId,
            term: termById.get(input.conceptId) ?? '',
            correct: input.correct,
            mistakeCount: input.mistakeCount,
            usedAdditionalHint: input.usedAdditionalHint,
            revealedAnswer: input.revealedAnswer,
            solveTimeMs: input.solveTimeMs,
            mastery: m?.mastery,
            zone: m?.zone,
          }
        }),
      )
    }
  }, [ensureLoaded, ensureConcepts, registerPlayedPuzzle, recordAttempt])

  // パズルが変わったら重複排除の記録をリセット
  useEffect(() => {
    recordedSigRef.current = new Set()
  }, [puzzle?.id])

  // トリガ: 手動チェック時
  useEffect(() => {
    if (lastCheckedAt) void recordProgress()
  }, [lastCheckedAt, recordProgress])

  // トリガ: 完成時
  useEffect(() => {
    if (isCompleted) void recordProgress()
  }, [isCompleted, recordProgress])

  // トリガ: 画面を離れるとき（途中でも“やってあるところ”を保存）
  useEffect(() => {
    return () => {
      void recordProgress()
    }
  }, [recordProgress])

  const formatTime = (seconds: number): string => {
    const mins = Math.floor(seconds / 60)
    const secs = seconds % 60
    return `${mins.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`
  }

  if (!puzzle) {
    return (
      <div className="game-container">
        <div className="game-header">
          <button className="back-button" onClick={handleBackToHome}>
            ← 戻る
          </button>
          <h1>読み込み中...</h1>
        </div>
      </div>
    )
  }

  return (
    <div className="game-container">
      <div className="game-header">
        <button onClick={handleBackToHome} className="back-button">
          ← 戻る
        </button>
        <h1>{puzzle.title}</h1>
        <div className="game-info">
          {puzzle.difficulty && (
            <span className={`difficulty-badge difficulty-badge--${puzzle.difficulty}`}>
              難易度: {DIFFICULTY_LABELS[puzzle.difficulty]}
            </span>
          )}
          {settings.showTimer && <span>タイマー: {formatTime(elapsedTime)}</span>}
          {settings.showMistakes && <span>ミス: {mistakes}</span>}
        </div>
      </div>

      <div className="game-content">
        <div className="crossword-section">
          <CrosswordGrid />
        </div>

        <div className="clues-section">
          <CluePanel />
        </div>
      </div>

      <GameControls />
    </div>
  )
}

export default GamePage
