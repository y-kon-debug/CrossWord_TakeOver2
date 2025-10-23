import React, { useCallback } from 'react'
import { useNavigate } from 'react-router-dom'
import { useCrosswordStore } from '../../store/crosswordStore'
import './GameControls.css'

export const GameControls: React.FC = () => {
  const navigate = useNavigate()
  const { puzzle, isCompleted, resetGame, checkCompletion, saveProgress } = useCrosswordStore()

  const handleCheck = useCallback(() => {
    const isComplete = checkCompletion()

    if (!isComplete) {
      alert('まだ完成していません。もう一度確認してください。')
    }
  }, [checkCompletion])

  const handleReset = useCallback(() => {
    const confirmed = window.confirm('パズルをリセットしますか？入力内容はすべて削除されます。')
    if (confirmed) {
      resetGame()
    }
  }, [resetGame])

  const handleSave = useCallback(() => {
    saveProgress()
    alert('進行状況を保存しました')
  }, [saveProgress])

  const handleComplete = useCallback(() => {
    if (puzzle && isCompleted) {
      navigate(`/result/${puzzle.id}`)
    }
  }, [puzzle, isCompleted, navigate])

  // 完成した場合は自動的に結果画面に遷移
  React.useEffect(() => {
    if (isCompleted) {
      const timer = setTimeout(() => {
        handleComplete()
      }, 1000)

      return () => clearTimeout(timer)
    }
  }, [isCompleted, handleComplete])

  if (!puzzle) {
    return null
  }

  return (
    <div className="game-controls">
      <button className="control-button save-button" onClick={handleSave} title="進行状況を保存">
        保存
      </button>

      <button className="control-button check-button" onClick={handleCheck} title="回答をチェック">
        チェック
      </button>

      <button className="control-button reset-button" onClick={handleReset} title="パズルをリセット">
        リセット
      </button>

      {isCompleted && (
        <button className="control-button complete-button" onClick={handleComplete}>
          結果を見る
        </button>
      )}
    </div>
  )
}
