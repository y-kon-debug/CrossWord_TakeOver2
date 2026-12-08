import { useEffect } from 'react'
import { BrowserRouter as Router, Routes, Route } from 'react-router-dom'
import HomePage from './pages/HomePage'
import GamePage from './pages/GamePage'
import SettingsPage from './pages/SettingsPage'
import DashboardPage from './pages/DashboardPage'
import CourseHomePage from './pages/CourseHomePage'
import { useCrosswordStore } from './store/crosswordStore'
import { ParticipantGate } from './components/ParticipantGate/ParticipantGate'
import './styles/App.css'
import './styles/theme.css'

function App() {
  // 設定のテーマを <html data-theme="..."> に反映する。
  // これを見て index.css / theme.css / 各画面のCSSが配色を切り替える。
  const theme = useCrosswordStore((s) => s.settings.theme)
  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme)
  }, [theme])

  return (
    <Router>
      <div className="app">
        {/* 参加者IDが決まるまでは入力画面だけを出し、決まったらその人のデータで本体を表示 */}
        <ParticipantGate>
          <Routes>
            <Route path="/" element={<HomePage />} />
            <Route path="/game/:puzzleId" element={<GamePage />} />
            <Route path="/settings" element={<SettingsPage />} />
            <Route path="/course" element={<CourseHomePage />} />
            <Route path="/dashboard" element={<DashboardPage />} />
          </Routes>
        </ParticipantGate>
      </div>
    </Router>
  )
}

export default App
