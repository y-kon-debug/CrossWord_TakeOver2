import React, { useCallback } from 'react'
import { useCrosswordStore } from '../../store/crosswordStore'
import './GameControls.css'

export const GameControls: React.FC = () => {
  const { puzzle, resetGame, checkCompletion, saveProgress, startTime, endTime, mistakes, clearIncorrectCells } = useCrosswordStore()

  const handleCheck = useCallback(() => {
    // まず以前のincorrectセルをクリア
    clearIncorrectCells()

    // チェックを実行（これによりincorrectCellsが更新される）
    const isComplete = checkCompletion()

    if (isComplete) {
      // 完成時の詳細情報を計算
      const playTime = startTime && endTime ? endTime - startTime : 0
      const formatTime = (ms: number) => {
        const totalSeconds = Math.floor(ms / 1000)
        const minutes = Math.floor(totalSeconds / 60)
        const seconds = totalSeconds % 60
        return `${minutes}分${seconds}秒`
      }

      alert(`🎉 おめでとうございます！パズルが完成しました！\n\nクリア時間: ${formatTime(playTime)}\nミス数: ${mistakes}回\nパズルサイズ: ${puzzle?.size.width} × ${puzzle?.size.height}`)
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
    </div>
  )
}
