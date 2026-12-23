/**
 * 自由生成（任意のURL・PDFからパズルを作る）。
 *
 * 評価では範囲を科目コースに限定するため、参加者向けの画面からはリンクしない。
 * 開発・動作確認用に /free を直接開けば使える。
 */
import React, { useState, useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { useCrosswordStore } from '../store/crosswordStore'
import { FileUpload } from '../components/FileUpload/FileUpload'
import { UrlInput } from '../components/UrlInput/UrlInput'
import { DifficultyToggle, type Difficulty } from '../components/Generation/DifficultyToggle'
import { GenerationStatus } from '../components/Generation/GenerationStatus'
import { isGenerationDone } from '../components/Generation/generationState'
import { validateInput, APIError } from '../services/api'
import '../styles/HomePage.css'

function HomePage() {
  const navigate = useNavigate()
  const { savedPuzzles, isGenerating, generationProgress, generationError, generatePuzzle } =
    useCrosswordStore()

  const [urls, setUrls] = useState<string[]>([''])
  const [files, setFiles] = useState<File[]>([])
  const [formError, setFormError] = useState<string | null>(null)
  const [language, setLanguage] = useState<'ja' | 'en'>('ja')
  const [difficulty, setDifficulty] = useState<Difficulty>('normal')

  const done = isGenerationDone({ isGenerating, generationProgress, generationError })
  const showForm = !isGenerating && !done

  // 生成完了時の処理
  useEffect(() => {
    if (done) {
      const timer = setTimeout(() => {
        navigate('/game/current')
      }, 1500)
      return () => clearTimeout(timer)
    }
  }, [done, navigate])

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
        <h1>クロスワード生成（自由生成）</h1>
        <p>ウェブサイトやPDFからクロスワードパズルを作成します（開発・確認用）</p>
      </header>

      <main className="main-content">
        {/* 保存済みパズル一覧（生成中・生成完了の遷移中は隠す） */}
        {showForm && Object.values(savedPuzzles).length > 0 && (
          <div className="saved-puzzles">
            <h2>保存済みパズル</h2>

            {Object.values(savedPuzzles).map((savedPuzzle) => (
              <div key={savedPuzzle.id} className="saved-puzzle-item">
                <p>
                  {savedPuzzle.title}
                  {' '}
                  ({savedPuzzle.size.width}×{savedPuzzle.size.height})
                </p>

                <button onClick={() => navigate(`/game/${savedPuzzle.id}`)}>開く</button>
              </div>
            ))}
          </div>
        )}

        <GenerationStatus />

        {/* メインフォーム（生成中でない場合のみ） */}
        {showForm && (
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

            <DifficultyToggle value={difficulty} onChange={setDifficulty} disabled={isGenerating} />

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

      {/* 生成中・生成完了の遷移中はナビゲーションを隠す（完成すると自動でパズル画面へ移るため） */}
      {showForm && (
        <footer className="page-footer">
          <a href="/course">学習コース</a>
          {' | '}
          <a href="/dashboard">学習到達度ダッシュボード</a>
          {' | '}
          <a href="/settings">設定</a>
        </footer>
      )}
    </div>
  )
}

export default HomePage
