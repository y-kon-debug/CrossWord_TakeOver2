import { useParams, useNavigate } from 'react-router-dom'
import { useCallback, useEffect, useState } from 'react'
import { useCrosswordStore } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { ACTIVE_COURSE, findUnitByLectureId, unitLabel } from '../courses'
import { lecturePuzzleIds } from '../types/learning'
import { buildProgressRecord, itemsToRecord } from '../utils/recordPlay'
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
  // 学習コースの単元に割り当てたパズルなら、単元名を見出しにする
  const courseLecture = useLearningStore((s) =>
    puzzle ? s.lectures.find((l) => lecturePuzzleIds(l).includes(puzzle.id)) : undefined,
  )
  const courseUnit = courseLecture ? findUnitByLectureId(ACTIVE_COURSE, courseLecture.id) : undefined
  useEffect(() => {
    void ensureLoaded()
  }, [ensureLoaded])

  // 戻る処理（生成状態をリセット）。コースの単元ならコースへ、自由生成なら自由生成へ。
  const handleBackToHome = () => {
    clearGenerationState()
    navigate(courseUnit || !puzzle ? '/course' : '/free')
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
  // 前回記録したときと同じ内容の語は記録しない（開き直しても二重記録しない）。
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
      answerSeenAt: st.answerSeenAt,
      wordFirstInputAt: st.wordFirstInputAt,
      wordFilledAt: st.wordFilledAt,
      completedAt: Date.now(),
    }

    // 前回記録したときと内容が変わった語だけを記録する。
    // 記録済みの内容はパズルごとに保存されているので、開き直しても同じ答えを
    // 二度記録しない。待ち合わせ（await）の前に印を付けて、
    // 同時に走ったトリガによる二重記録も防ぐ。
    const changed = itemsToRecord(buildProgressRecord(currentPuzzle, instr).items, st.recordedContent)
    if (changed.length === 0) return
    st.markWordsRecorded(changed.map((it) => [it.clueKey, it.content]))
    const changedKeys = new Set(changed.map((it) => it.clueKey))

    await ensureLoaded()
    const lecture = useLearningStore.getState().getLectureByPuzzleId(currentPuzzle.id)
    const record = buildProgressRecord(currentPuzzle, instr, lecture?.id)
    const fresh = record.items.filter((it) => changedKeys.has(it.clueKey))
    if (fresh.length === 0) return

    if (lecture) {
      await ensureConcepts(record.concepts)
    } else {
      await registerPlayedPuzzle(record.puzzleId, record.lectureTitle, record.concepts)
    }

    for (const it of fresh) {
      await recordAttempt(it.input)
    }

    // 評価用ログ（CSV）にも送る。判定は今回の記録を反映した後の値。
    {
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

  // トリガ: 手動チェック時
  useEffect(() => {
    if (lastCheckedAt) void recordProgress()
  }, [lastCheckedAt, recordProgress])

  // トリガ: 「答えを表示」したとき（見て諦めた語を、その場で0点として記録する）
  const revealedClues = useCrosswordStore((s) => s.revealedClues)
  useEffect(() => {
    if (Object.values(revealedClues).some(Boolean)) void recordProgress()
  }, [revealedClues, recordProgress])

  // トリガ: 完成時
  useEffect(() => {
    if (isCompleted) void recordProgress()
  }, [isCompleted, recordProgress])

  // トリガ: 画面を離れるとき（途中でも“やってあるところ”を記録し、盤面も保存する）。
  // アプリ内で別のページへ移るとき（戻る・ダッシュボードなど）は画面の片付けで、
  // タブを閉じる・再読み込み・別のアプリやタブに切り替えるときは pagehide / visibilitychange で行う。
  useEffect(() => {
    const leave = () => {
      useCrosswordStore.getState().saveProgress()
      void recordProgress()
    }
    const onVisibility = () => {
      if (document.visibilityState === 'hidden') leave()
    }
    window.addEventListener('pagehide', leave)
    document.addEventListener('visibilitychange', onVisibility)
    return () => {
      window.removeEventListener('pagehide', leave)
      document.removeEventListener('visibilitychange', onVisibility)
      leave()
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
        <h1>{courseUnit ? unitLabel(courseUnit.index, courseUnit.unit.title) : puzzle.title}</h1>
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
