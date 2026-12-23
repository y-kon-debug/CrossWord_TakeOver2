/**
 * コースホーム: 科目コース（src/courses の定義）の単元一覧と、各単元の状態・到達度を表示する。
 *
 * - 単元の並び・タイトル・資料は定義で決まり、画面からは変えられない。
 * - 未生成: 「パズルを作成」→ 単元の画面（/course/:slug）へ。
 * - 生成済み: 「最新をプレイ」/「パズル一覧」（以前のパズルの解き直し・追加）。到達度のミニバーを表示。
 */
import { useEffect } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useLearningStore } from '../store/learningStore'
import { buildHeatmap, type ZoneCounts } from '../utils/analytics'
import { ZoneBar } from '../components/dashboard/ZoneBar'
import { ACTIVE_COURSE, unitLectureId, type CourseUnit } from '../courses'
import { lecturePuzzleIds, type Lecture } from '../types/learning'
import '../styles/Dashboard.css'
import '../styles/CourseHome.css'

function UnitCard({
  index,
  unit,
  lecture,
  counts,
  onPlay,
  onCreate,
}: {
  index: number
  unit: CourseUnit
  lecture: Lecture | undefined
  counts: ZoneCounts
  onPlay: () => void
  onCreate: () => void
}) {
  const generated = !!lecture?.puzzleId
  const puzzleCount = lecture ? lecturePuzzleIds(lecture).length : 0

  return (
    <div className="course-card">
      <div className="course-card__head">
        <span className="course-card__index">{index}</span>
        <div className="course-card__heading">
          <h2 className="course-card__title">{unit.title}</h2>
          {unit.sessions && unit.sessions.length > 0 && (
            <span className="course-card__sessions">授業日 {unit.sessions.join('・')}</span>
          )}
        </div>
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
              最新をプレイ
            </button>
            <button className="course-btn course-btn--ghost" onClick={onCreate}>
              {puzzleCount > 1 ? `パズル一覧（${puzzleCount}）` : 'パズル一覧・追加'}
            </button>
          </>
        ) : (
          <button className="course-btn course-btn--primary" onClick={onCreate}>
            パズルを作成
          </button>
        )}
        {unit.sourceUrls[0] && (
          <a className="course-card__source" href={unit.sourceUrls[0]} target="_blank" rel="noreferrer">
            資料を見る
          </a>
        )}
      </div>
    </div>
  )
}

function CourseHomePage() {
  const navigate = useNavigate()
  const course = ACTIVE_COURSE
  const { lectures, concepts, masteryByConcept, ensureCourse } = useLearningStore()

  useEffect(() => {
    void ensureCourse(course)
  }, [ensureCourse, course])

  const lectureById = new Map(lectures.map((l) => [l.id, l]))
  const units = course.units.map((unit, i) => ({
    unit,
    index: i + 1,
    lecture: lectureById.get(unitLectureId(course, unit)),
  }))
  const courseLectures = units.flatMap((u) => (u.lecture ? [u.lecture] : []))

  const heatmap = buildHeatmap(courseLectures, concepts, masteryByConcept)
  const countsByLectureId = new Map(heatmap.map((r) => [r.lecture.id, r.counts]))

  const generatedCount = courseLectures.filter((l) => l.puzzleId).length

  return (
    <div className="page-container dashboard">
      <header className="page-header">
        <h1>
          {course.title}（全{course.units.length}単元）
        </h1>
        <p>
          各単元のクロスワードを作成し、解いて理解度を育てましょう（{generatedCount}/{course.units.length} 作成済み）
        </p>
        {course.homeUrl && (
          <p className="course-home__source">
            {course.term && `${course.term}・`}
            <a href={course.homeUrl} target="_blank" rel="noreferrer">
              講義資料（Scrapbox）
            </a>
          </p>
        )}
      </header>

      <main className="main-content">
        <div className="course-grid">
          {units.map(({ unit, index, lecture }) => (
            <UnitCard
              key={unit.slug}
              index={index}
              unit={unit}
              lecture={lecture}
              counts={(lecture && countsByLectureId.get(lecture.id)) ?? { known: 0, boundary: 0, unknown: 0 }}
              onPlay={() => lecture?.puzzleId && navigate(`/game/${lecture.puzzleId}`)}
              onCreate={() => navigate(`/course/${unit.slug}`)}
            />
          ))}
        </div>
      </main>

      <footer className="page-footer">
        <Link to="/dashboard">学習到達度ダッシュボード</Link>
        {' | '}
        <Link to="/settings">設定</Link>
      </footer>
    </div>
  )
}

export default CourseHomePage
