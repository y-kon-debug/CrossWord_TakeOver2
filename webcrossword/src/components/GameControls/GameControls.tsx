import React, { useCallback } from 'react'
import { useCrosswordStore } from '../../store/crosswordStore'
import './GameControls.css'

export const GameControls: React.FC = () => {
  const { puzzle, resetGame, checkCompletion, saveProgress, startTime, endTime, mistakes, clearIncorrectCells, showAnswers, toggleShowAnswers } = useCrosswordStore()

  const handleCheck = useCallback(() => {
    // まず以前のincorrectセルをクリア
    clearIncorrectCells()

    // チェックを実行（countMistakes=true でワード単位のミス回数を加算）
    const isComplete = checkCompletion(true)

    if (isComplete) {
      // checkCompletionでストアが更新されるため、最新の値を読み直す
      const { mistakes: latestMistakes, startTime: st, endTime: et } = useCrosswordStore.getState()
      const playTime = st && et ? et - st : 0
      const formatTime = (ms: number) => {
        const totalSeconds = Math.floor(ms / 1000)
        const minutes = Math.floor(totalSeconds / 60)
        const seconds = totalSeconds % 60
        return `${minutes}分${seconds}秒`
      }

      alert(`🎉 おめでとうございます！パズルが完成しました！\n\nクリア時間: ${formatTime(playTime)}\nミス数: ${latestMistakes}回\nパズルサイズ: ${puzzle?.size.width} × ${puzzle?.size.height}`)
    } else {
      alert('まだ完成していません。間違った箇所が赤くハイライトされています。')

      // 3秒後にハイライトを消す
      setTimeout(() => {
        clearIncorrectCells()
      }, 3000)
    }
  }, [checkCompletion, clearIncorrectCells, startTime, endTime, mistakes, puzzle])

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

  const handleToggleShowAnswers = useCallback(() => {
    if (!showAnswers) {
      const confirmed = window.confirm('答えを表示しますか？')
      if (!confirmed) return
    }
    toggleShowAnswers()
  }, [showAnswers, toggleShowAnswers])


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

      <button
        className={`control-button reveal-button${showAnswers ? ' active' : ''}`}
        onClick={handleToggleShowAnswers}
        title="答えの表示/非表示を切り替え"
      >
        {showAnswers ? '答えを隠す' : '答えを表示'}
      </button>
    </div>
  )
}
