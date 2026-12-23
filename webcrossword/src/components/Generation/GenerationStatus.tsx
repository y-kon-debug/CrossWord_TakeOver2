/** 生成中の進み具合と、生成完了の表示（自由生成とコースの両方で使う）。 */
import { useCrosswordStore } from '../../store/crosswordStore'
import { isGenerationDone } from './generationState'

export function GenerationStatus() {
  const { isGenerating, generationProgress, generationStage, generationError, clearGenerationState } =
    useCrosswordStore()

  if (isGenerationDone({ isGenerating, generationProgress, generationError })) {
    return (
      <div className="generation-complete">
        <h2>✅ 生成完了!</h2>
        <p>ゲームページに移動します...</p>
      </div>
    )
  }
  if (!isGenerating) return null
  return (
    <div className="generation-progress">
      <h2>生成中...</h2>
      <div className="progress-bar">
        <div className="progress-fill" style={{ width: `${generationProgress}%` }} />
      </div>
      <p>
        {generationProgress}% - {generationStage}
      </p>
      <button onClick={() => clearGenerationState()}>キャンセル</button>
    </div>
  )
}
