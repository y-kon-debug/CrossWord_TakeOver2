import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom'
import HomePage from './pages/HomePage'
import GamePage from './pages/GamePage'
import SettingsPage from './pages/SettingsPage'
import DashboardPage from './pages/DashboardPage'
import CourseHomePage from './pages/CourseHomePage'
import CourseUnitPage from './pages/CourseUnitPage'
import { ParticipantGate } from './components/ParticipantGate/ParticipantGate'
import './styles/App.css'

function App() {
  return (
    <Router>
      <div className="app">
        {/* 参加者IDが決まるまでは入力画面だけを出し、決まったらその人のデータで本体を表示 */}
        <ParticipantGate>
          <Routes>
            {/* 評価では範囲を科目コースに限定するので、入口はコース。自由生成は /free（リンクしない） */}
            <Route path="/" element={<Navigate to="/course" replace />} />
            <Route path="/free" element={<HomePage />} />
            <Route path="/game/:puzzleId" element={<GamePage />} />
            <Route path="/settings" element={<SettingsPage />} />
            <Route path="/course" element={<CourseHomePage />} />
            <Route path="/course/:slug" element={<CourseUnitPage />} />
            <Route path="/dashboard" element={<DashboardPage />} />
            <Route path="*" element={<Navigate to="/course" replace />} />
          </Routes>
        </ParticipantGate>
      </div>
    </Router>
  )
}

export default App
