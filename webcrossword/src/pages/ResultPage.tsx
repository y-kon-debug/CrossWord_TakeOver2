import { useParams, useNavigate } from 'react-router-dom'
import { useCrosswordStore } from '../store/crosswordStore'
import '../styles/ResultPage.css'

function ResultPage() {
  const { puzzleId } = useParams<{ puzzleId: string }>()
  const navigate = useNavigate()
  const { puzzle, startTime, endTime, mistakes, clearGenerationState } = useCrosswordStore()

  const formatTime = (ms: number) => {
    const totalSeconds = Math.floor(ms / 1000)
    const minutes = Math.floor(totalSeconds / 60)
    const seconds = totalSeconds % 60
    return `${minutes}分${seconds}秒`
  }

  // ホーム画面に戻る処理（生成状態をリセット）
  const handleBackToHome = () => {
    clearGenerationState()
    navigate('/')
  }

  const playTime = startTime && endTime ? endTime - startTime : 0

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>おめでとうございます！</h1>
        <p>パズルを完成させました</p>
      </div>

      <div className="result-content">
        <div className="result-card">
          <h2>{puzzle?.title || 'クロスワードパズル'}</h2>

          <div className="result-stats">
            <div className="stat-item">
              <span className="stat-label">クリア時間</span>
              <span className="stat-value">{formatTime(playTime)}</span>
            </div>

            <div className="stat-item">
              <span className="stat-label">ミス</span>
              <span className="stat-value">{mistakes}回</span>
            </div>

            <div className="stat-item">
              <span className="stat-label">サイズ</span>
              <span className="stat-value">
                {puzzle?.size.width} × {puzzle?.size.height}
              </span>
            </div>
          </div>

          <div className="result-actions">
            <button
              onClick={() => navigate(`/game/${puzzleId}`)}
              className="play-again-button"
            >
              もう一度プレイ
            </button>
            <button onClick={handleBackToHome} className="home-button">
              ホームに戻る
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}

export default ResultPage
