import React, { useState, useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { useCrosswordStore } from '../store/crosswordStore'
import { FileUpload } from '../components/FileUpload/FileUpload'
import { UrlInput } from '../components/UrlInput/UrlInput'
import { validateInput, APIError } from '../services/api'
import '../styles/HomePage.css'

function HomePage() {
  const navigate = useNavigate()
  const {
    puzzle,
    // ついか
    savedPuzzles,
    isGenerating,
    generationProgress,
    generationStage,
    generationError,
    generatePuzzle,
    clearGenerationState,
  } = useCrosswordStore()

  const [urls, setUrls] = useState<string[]>([''])
  const [files, setFiles] = useState<File[]>([])
  const [formError, setFormError] = useState<string | null>(null)
  const [language, setLanguage] = useState<'ja' | 'en'>('ja')
  // 追加
  const [difficulty, setDifficulty] = useState<'easy' | 'normal' | 'hard'>('normal')

  // 生成完了時の処理
  useEffect(() => {
    if (!isGenerating && generationProgress === 100 && !generationError) {
      const timer = setTimeout(() => {
        navigate('/game/current')
      }, 1500)
      return () => clearTimeout(timer)
    }
  }, [isGenerating, generationProgress, generationError, navigate])

  // フォームの検証
  const validateForm = (): boolean => {
    try {
      const filteredUrls = urls.filter(url => url.trim())
      validateInput(filteredUrls, files)
      setFormError(null)
      return true
    } catch (error) {
      if (error instanceof Error) {
        setFormError(error.message)
      } else {
        setFormError('入力内容に問題があります')
      }
      return false
    }
  }

  // フォーム送信
  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()

    if (!validateForm()) {
      return
    }

    try {
      const filteredUrls = urls.filter(url => url.trim())
      await generatePuzzle(filteredUrls, files, language, difficulty)
    } catch (error) {
      console.error('生成エラー:', error)
      if (!(error instanceof APIError)) {
        setFormError('予期しないエラーが発生しました。もう一度お試しください。')
      }
    }
  }

  return (
    <div className="page-container">
      <header className="page-header">
        <h1>クロスワード生成</h1>
        <p>ウェブサイトやPDFからクロスワードパズルを作成します</p>
      </header>

      <main className="main-content">
        // 追加
        {/* 保存済みパズル一覧 */}
{Object.values(savedPuzzles).length > 0 && (
  <div className="saved-puzzles">
    <h2>保存済みパズル</h2>

    {Object.values(savedPuzzles).map((savedPuzzle) => (
      <div
        key={savedPuzzle.id}
        className="saved-puzzle-item"
      >
        <p>
          {savedPuzzle.title}
          {' '}
          ({savedPuzzle.size.width}×{savedPuzzle.size.height})
        </p>

        <button
          onClick={() => navigate(`/game/${savedPuzzle.id}`)}
        >
          開く
        </button>
      </div>
    ))}
  </div>
)}


        {/* 現在のパズルがある場合の表示 */}
        {puzzle && !isGenerating && generationProgress !== 100 && (
          <div className="current-puzzle">
            <h2>生成済みパズル</h2>
            <p>{puzzle.title} ({puzzle.size.width}×{puzzle.size.height})</p>
            <div className="puzzle-actions">
              <button
                onClick={() => navigate('/game/current')}
                className="play-button"
              >
                プレイする
              </button>
              <button
                onClick={() => clearGenerationState()}
                className="new-puzzle-button"
              >
                新しく生成
              </button>
            </div>
          </div>
        )}

        {/* 生成完了時の表示 */}
        {!isGenerating && generationProgress === 100 && !generationError && (
          <div className="generation-complete">
            <h2>✅ 生成完了!</h2>
            <p>ゲームページに移動します...</p>
          </div>
        )}

        {/* 生成進行中の表示 */}
        {isGenerating && (
          <div className="generation-progress">
            <h2>生成中...</h2>
            <div className="progress-bar">
              <div
                className="progress-fill"
                style={{ width: `${generationProgress}%` }}
              />
            </div>
            <p>{generationProgress}% - {generationStage}</p>
            <button onClick={() => clearGenerationState()}>
              キャンセル
            </button>
          </div>
        )}

        {/* メインフォーム（生成中でない場合のみ） */}
        {!isGenerating && generationProgress !== 100 && (
          <form onSubmit={handleSubmit} className="generation-form">
            {/* 言語選択 */}
            <div className="language-selection">
              <h3>言語選択</h3>
              <div className="language-toggle">
                <label className={language === 'ja' ? 'selected' : ''}>
                  <input
                    type="radio"
                    name="language"
                    value="ja"
                    checked={language === 'ja'}
                    onChange={(e) => setLanguage(e.target.value as 'ja' | 'en')}
                    disabled={isGenerating}
                  />
                  日本語
                </label>
                <label className={language === 'en' ? 'selected' : ''}>
                  <input
                    type="radio"
                    name="language"
                    value="en"
                    checked={language === 'en'}
                    onChange={(e) => setLanguage(e.target.value as 'ja' | 'en')}
                    disabled={isGenerating}
                  />
                  English
                </label>
              </div>
            </div>

            {/* 難易度選択 */}
            <div className="difficulty-selection">
              <h3>難易度</h3>
              <div className="difficulty-toggle">
                <label className={difficulty === 'easy' ? 'selected' : ''}>
                  <input
                    type="radio"
                    name="difficulty"
                    value="easy"
                    checked={difficulty === 'easy'}
                    onChange={(e) => setDifficulty(e.target.value as 'easy' | 'normal' | 'hard')}
                    disabled={isGenerating}
                  />
                  かんたん
                </label>
                <label className={difficulty === 'normal' ? 'selected' : ''}>
                  <input
                    type="radio"
                    name="difficulty"
                    value="normal"
                    checked={difficulty === 'normal'}
                    onChange={(e) => setDifficulty(e.target.value as 'easy' | 'normal' | 'hard')}
                    disabled={isGenerating}
                  />
                  ふつう
                </label>
                <label className={difficulty === 'hard' ? 'selected' : ''}>
                  <input
                    type="radio"
                    name="difficulty"
                    value="hard"
                    checked={difficulty === 'hard'}
                    onChange={(e) => setDifficulty(e.target.value as 'easy' | 'normal' | 'hard')}
                    disabled={isGenerating}
                  />
                  むずかしい
                </label>
              </div>
            </div>

            {/* エラー表示 */}
            {(formError || generationError) && (
              <div className="error-message">
                {formError || generationError}
              </div>
            )}

            {/* URL入力 */}
            <UrlInput
              urls={urls}
              onChange={setUrls}
              disabled={isGenerating}
            />

            {/* ファイルアップロード */}
            <FileUpload
              files={files}
              onChange={setFiles}
              disabled={isGenerating}
            />

            {/* 送信ボタン */}
            <div className="submit-section">
              <button
                type="submit"
                className="generate-button"
                disabled={isGenerating}
              >
                クロスワードを生成
              </button>
            </div>
          </form>
        )}
      </main>

      <footer className="page-footer">
        <a href="/settings">設定</a>
        {' | '}
        <a href="/dashboard">学習到達度ダッシュボード</a>
      </footer>
    </div>
  )
}

export default HomePage
