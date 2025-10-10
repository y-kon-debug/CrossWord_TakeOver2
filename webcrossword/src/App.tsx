import { BrowserRouter as Router, Routes, Route } from 'react-router-dom'
import HomePage from './pages/HomePage'
import GamePage from './pages/GamePage'
import SettingsPage from './pages/SettingsPage'
import ResultPage from './pages/ResultPage'
import './styles/App.css'

function App() {
  return (
    <Router>
      <div className="app">
        <Routes>
          <Route path="/" element={<HomePage />} />
          <Route path="/game/:puzzleId" element={<GamePage />} />
          <Route path="/settings" element={<SettingsPage />} />
          <Route path="/result/:puzzleId" element={<ResultPage />} />
        </Routes>
      </div>
    </Router>
  )
}

export default App
