import { useParams, useNavigate } from 'react-router-dom'
import { useEffect, useState } from 'react'
import { useCrosswordStore } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { buildPlayRecord } from '../utils/recordPlay'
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
  const [elapsedTime, setElapsedTime] = useState(0)

  // 学習到達度ストア（完成時に Attempt を記録する）
  const learningLoaded = useLearningStore((s) => s.loaded)
  const initLearning = useLearningStore((s) => s.init)
  const registerPlayedPuzzle = useLearningStore((s) => s.registerPlayedPuzzle)
  const recordAttempt = useLearningStore((s) => s.recordAttempt)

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


      
  }, [puzzleId, navigate, puzzle, setPuzzle, loadProgress])

  // タイマー: パズル画面を開いている間だけ進める。
  // マウントで計測開始、アンマウント（画面を離れる）で停止・確定する。
  // 経過時間 = 確定済み(accumulatedTime) + 計測中の分。完成後は自動で止まる。
  useEffect(() => {
    if (!puzzle) return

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
  }, [puzzle?.id, isCompleted, startTimer, pauseTimer])

  // 学習到達度ストアを読み込む（永続化データの上書きを防ぐため記録前に必須）
  useEffect(() => {
    if (!learningLoaded) void initLearning()
  }, [learningLoaded, initLearning])

  // パズル完成時に、各ワードの解答実績を Attempt として記録する。
  // 二重記録は store.attemptsRecorded で防ぐ。学習ストアの読み込み完了を待つ。
  useEffect(() => {
    if (!isCompleted || !learningLoaded) return
    const st = useCrosswordStore.getState()
    if (st.attemptsRecorded || !st.puzzle) return

    st.markAttemptsRecorded()
    const record = buildPlayRecord(st.puzzle, {
      wordMistakes: st.wordMistakes,
      additionalHintUsed: st.additionalHintUsed,
      revealedClues: st.revealedClues,
      wordFirstInputAt: st.wordFirstInputAt,
      completedAt: st.endTime ?? Date.now(),
    })

    void (async () => {
      await registerPlayedPuzzle(record.puzzleId, record.lectureTitle, record.concepts)
      for (const a of record.attempts) {
        await recordAttempt(a)
      }
    })()
  }, [isCompleted, learningLoaded, registerPlayedPuzzle, recordAttempt])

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
