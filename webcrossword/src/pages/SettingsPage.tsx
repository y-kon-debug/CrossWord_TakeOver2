import { useNavigate } from 'react-router-dom'
import { useCrosswordStore } from '../store/crosswordStore'
import '../styles/SettingsPage.css'

function SettingsPage() {
  const navigate = useNavigate()
  const { settings, updateSettings, clearGenerationState } = useCrosswordStore()

  const handleToggle = (key: keyof typeof settings) => {
    updateSettings({ [key]: !settings[key] })
  }

  // ホーム画面に戻る処理（生成状態をリセット）
  const handleBackToHome = () => {
    clearGenerationState()
    navigate('/')
  }

  return (
    <div className="page-container">
      <div className="page-header">
        <button onClick={handleBackToHome} className="back-button">
          ← 戻る
        </button>
        <h1>設定</h1>
      </div>

      <div className="settings-content">
        <div className="settings-group">
          <h2>ゲーム設定</h2>

          <div className="setting-item">
            <label>
              <input
                type="checkbox"
                checked={settings.showTimer}
                onChange={() => handleToggle('showTimer')}
              />
              <span>タイマーを表示</span>
            </label>
          </div>

          <div className="setting-item">
            <label>
              <input
                type="checkbox"
                checked={settings.showMistakes}
                onChange={() => handleToggle('showMistakes')}
              />
              <span>ミスの数を表示</span>
            </label>
          </div>

          <div className="setting-item">
            <label>
              <input
                type="checkbox"
                checked={settings.autoCheckAnswers}
                onChange={() => handleToggle('autoCheckAnswers')}
              />
              <span>自動で答えをチェック</span>
            </label>
          </div>

          <div className="setting-item">
            <label>
              <input
                type="checkbox"
                checked={settings.soundEnabled}
                onChange={() => handleToggle('soundEnabled')}
              />
              <span>サウンドを有効にする</span>
            </label>
          </div>
        </div>

        <div className="settings-group">
          <h2>テーマ</h2>

          <div className="setting-item">
            <label>
              <select
                value={settings.theme}
                onChange={(e) =>
                  updateSettings({ theme: e.target.value as 'light' | 'dark' })
                }
              >
                <option value="light">ライト</option>
                <option value="dark">ダーク</option>
              </select>
            </label>
          </div>
        </div>

        <div className="settings-footer">
          <p className="version-info">バージョン 0.1.0</p>
        </div>
      </div>
    </div>
  )
}

export default SettingsPage
