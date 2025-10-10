import { Link } from 'react-router-dom'
import { useState, useEffect } from 'react'
import type { PuzzleListItem } from '../types/crossword'
import { getAllPuzzles } from '../data/puzzles'
import '../styles/HomePage.css'

function HomePage() {
  const [puzzles, setPuzzles] = useState<PuzzleListItem[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    // パズルデータを読み込む
    const allPuzzles = getAllPuzzles()

    const puzzleList: PuzzleListItem[] = allPuzzles.map((puzzle) => ({
      id: puzzle.id,
      title: puzzle.title,
      difficulty: puzzle.difficulty || 'medium',
      size: puzzle.size,
      isCompleted: false,
      progress: 0,
    }))

    setTimeout(() => {
      setPuzzles(puzzleList)
      setLoading(false)
    }, 300)
  }, [])

  const getDifficultyLabel = (difficulty: string) => {
    switch (difficulty) {
      case 'easy':
        return 'かんたん'
      case 'medium':
        return 'ふつう'
      case 'hard':
        return 'むずかしい'
      default:
        return difficulty
    }
  }

  if (loading) {
    return <div className="loading">読み込み中...</div>
  }

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>クロスワードパズル</h1>
        <p>パズルを選んでプレイしよう</p>
      </div>

      <div className="puzzle-list">
        {puzzles.map((puzzle) => (
          <div key={puzzle.id} className="puzzle-card">
            <div className="puzzle-info">
              <h2>{puzzle.title}</h2>
              <div className="puzzle-meta">
                <span className={`difficulty difficulty-${puzzle.difficulty}`}>
                  {getDifficultyLabel(puzzle.difficulty)}
                </span>
                <span className="size">
                  {puzzle.size.width} × {puzzle.size.height}
                </span>
              </div>
              {puzzle.progress !== undefined && puzzle.progress > 0 && (
                <div className="progress">
                  <div className="progress-bar">
                    <div
                      className="progress-fill"
                      style={{ width: `${puzzle.progress}%` }}
                    />
                  </div>
                  <span className="progress-text">{puzzle.progress}% 完了</span>
                </div>
              )}
            </div>
            <div className="puzzle-actions">
              <Link to={`/game/${puzzle.id}`} className="play-button">
                {puzzle.progress && puzzle.progress > 0 ? '続きから' : 'プレイ'}
              </Link>
            </div>
          </div>
        ))}
      </div>

      <div className="home-footer">
        <Link to="/settings" className="settings-link">
          設定
        </Link>
      </div>
    </div>
  )
}

export default HomePage
