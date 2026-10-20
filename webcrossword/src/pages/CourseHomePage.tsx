/**
 * コースホーム: 全15回の一覧と各回の状態・到達度を表示する。
 *
 * - 各回は「未生成 / 生成済み」の状態を持つ。
 * - 未生成: 「パズルを作成」→ 生成フォーム（?lecture=N）へ。
 * - 生成済み: 「プレイ」/「再生成」。到達度のミニバーを表示。
 * - タイトルはインライン編集可能。
 */
import { useEffect, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useLearningStore } from '../store/learningStore'
import { buildHeatmap, type ZoneCounts } from '../utils/analytics'
import { ZONE_ORDER, ZONE_META, zoneColorVar } from '../utils/zones'
import { COURSE_SIZE, type Lecture } from '../types/learning'
import '../styles/Dashboard.css'
import '../styles/CourseHome.css'

function ZoneBar({ counts }: { counts: ZoneCounts }) {
  const total = counts.known + counts.boundary + counts.unknown
  if (total === 0) {
    return <div className="coursebar coursebar--empty">概念なし</div>
  }
  return (
    <div className="coursebar" role="img" aria-label={`既知${counts.known}・境界${counts.boundary}・未知${counts.unknown}`}>
      {ZONE_ORDER.map((z) =>
        counts[z] > 0 ? (
          <span
            key={z}
            className="coursebar__seg"
            style={{ flexGrow: counts[z], background: zoneColorVar(z) }}
            title={`${ZONE_META[z].label} ${counts[z]}`}
          />
        ) : null,
      )}
    </div>
  )
}

function LectureCard({
  lecture,
  counts,
  onPlay,
  onCreate,
  onRename,
}: {
  lecture: Lecture
  counts: ZoneCounts
  onPlay: () => void
  onCreate: () => void
  onRename: (title: string) => void
}) {
  const [title, setTitle] = useState(lecture.title)
  const generated = !!lecture.puzzleId

  return (
    <div className="course-card">
      <div className="course-card__head">
        <span className="course-card__index">{lecture.index}</span>
        <input
          className="course-card__title"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          onBlur={() => title !== lecture.title && onRename(title)}
          aria-label={`第${lecture.index}回のタイトル`}
        />
      </div>

      <div className="course-card__status">
        {generated ? (
          <ZoneBar counts={counts} />
        ) : (
          <span className="course-card__badge">未生成</span>
        )}
      </div>

      <div className="course-card__actions">
        {generated ? (
          <>
            <button className="course-btn course-btn--primary" onClick={onPlay}>
              プレイ
            </button>
            <button className="course-btn course-btn--ghost" onClick={onCreate}>
              再生成
            </button>
          </>
        ) : (
          <button className="course-btn course-btn--primary" onClick={onCreate}>
            パズルを作成
          </button>
        )}
      </div>
    </div>
  )
}

function CourseHomePage() {
  const navigate = useNavigate()
  const {
    lectures,
    concepts,
    masteryByConcept,
    ensureCourse,
    setLectureTitle,
  } = useLearningStore()

  useEffect(() => {
    void ensureCourse()
  }, [ensureCourse])

  // コースの回（第1〜15回）だけを対象にする（自由生成の残りを混ぜない）。
  const courseLectures = [...lectures]
    .filter((l) => l.index >= 1 && l.index <= COURSE_SIZE)
    .sort((a, b) => a.index - b.index)

  const heatmap = buildHeatmap(courseLectures, concepts, masteryByConcept)
  const countsByLectureId = new Map(heatmap.map((r) => [r.lecture.id, r.counts]))

  const generatedCount = courseLectures.filter((l) => l.puzzleId).length

  return (
    <div className="page-container dashboard">
      <header className="page-header">
        <h1>学習コース（全15回）</h1>
        <p>各回のクロスワードを作成し、解いて理解度を育てましょう（{generatedCount}/15 作成済み）</p>
      </header>

      <main className="main-content">
        <div className="course-grid">
          {courseLectures
            .map((lecture) => (
              <LectureCard
                key={lecture.id}
                lecture={lecture}
                counts={countsByLectureId.get(lecture.id) ?? { known: 0, boundary: 0, unknown: 0 }}
                onPlay={() => lecture.puzzleId && navigate(`/game/${lecture.puzzleId}`)}
                onCreate={() => navigate(`/?lecture=${lecture.index}`)}
                onRename={(title) => void setLectureTitle(lecture.index, title)}
              />
            ))}
        </div>
      </main>

      <footer className="page-footer">
        <Link to="/dashboard">学習到達度ダッシュボード</Link>
        {' | '}
        <Link to="/">自由生成</Link>
      </footer>
    </div>
  )
}

export default CourseHomePage
