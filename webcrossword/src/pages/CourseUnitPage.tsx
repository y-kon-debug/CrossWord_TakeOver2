/**
 * コースの単元の画面（/course/:slug）。
 *
 * - この単元で作ったパズルの一覧。以前のパズルも残り、いつでも解き直せる（語彙の復習）。
 * - 新しいパズルを作る。出題する資料は単元の定義（講義資料のページ）に固定し、
 *   参加者が選ぶのは難易度だけ。作ったパズルは単元に追加し、概念を学習記録に登録する。
 */
import { useEffect, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router-dom'
import { useCrosswordStore, playerPuzzleKey } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { conceptsFromPuzzle } from '../utils/recordPlay'
import type { ZoneCounts } from '../utils/analytics'
import { ACTIVE_COURSE, findUnitBySlug, unitLabel, unitLectureId } from '../courses'
import { lecturePuzzleIds, type MasteryState } from '../types/learning'
import type { CrosswordPuzzle } from '../types/crossword'
import { ZoneBar } from '../components/dashboard/ZoneBar'
import { DifficultyToggle, type Difficulty } from '../components/Generation/DifficultyToggle'
import { GenerationStatus } from '../components/Generation/GenerationStatus'
import { isGenerationDone } from '../components/Generation/generationState'
import { APIError } from '../services/api'
import { useParticipantStore } from '../store/participantStore'
import { recommendDifficulty, withLearnerState } from '../utils/adaptive'
import '../styles/HomePage.css'
import '../styles/Dashboard.css'
import '../styles/CourseHome.css'

const DIFFICULTY_LABELS: Record<string, string> = {
  easy: 'かんたん',
  normal: 'ふつう',
  hard: 'むずかしい',
}

/** パズルに出てくる語の、いまの到達度の内訳。語の到達度は同じ語が出た全パズルで共通。 */
function puzzleZoneCounts(
  puzzle: CrosswordPuzzle,
  lectureId: string,
  masteryByConcept: Record<string, MasteryState>,
): ZoneCounts {
  const counts: ZoneCounts = { known: 0, boundary: 0, unknown: 0 }
  const ids = new Set(conceptsFromPuzzle(puzzle, lectureId).map((c) => c.id))
  for (const id of ids) counts[masteryByConcept[id]?.zone ?? 'unknown']++
  return counts
}

function formatDate(iso: string | undefined): string {
  if (!iso) return ''
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? '' : `${d.getMonth() + 1}/${d.getDate()}`
}

function CourseUnitPage() {
  const { slug = '' } = useParams<{ slug: string }>()
  const navigate = useNavigate()
  const course = ACTIVE_COURSE
  const found = findUnitBySlug(course, slug)
  const lectureId = found ? unitLectureId(course, found.unit) : ''

  const { isGenerating, generationProgress, generationError, generatePuzzle, savedPuzzles, savedProgress } =
    useCrosswordStore()
  const addPuzzleToLecture = useLearningStore((s) => s.addPuzzleToLecture)
  const lecture = useLearningStore((s) => s.lectures.find((l) => l.id === lectureId))
  const masteryByConcept = useLearningStore((s) => s.masteryByConcept)
  const ensureCourse = useLearningStore((s) => s.ensureCourse)
  useEffect(() => {
    void ensureCourse()
  }, [ensureCourse])

  const participantId = useParticipantStore((s) => s.participantId)
  const condition = useParticipantStore((s) => s.condition)

  // 適応の参加者には、単元の語の到達度からおすすめの難易度を出し、最初からそれを選んでおく
  const unitTerms = found?.unit.terms
  const recommendation =
    condition === 'adaptive' && unitTerms && unitTerms.length > 0
      ? recommendDifficulty(unitTerms, lectureId, masteryByConcept)
      : null
  const recommended = recommendation?.difficulty ?? null

  const [difficulty, setDifficulty] = useState<Difficulty>('normal')
  // 参加者が自分で選び直したら、おすすめで上書きしない
  const [chosenByHand, setChosenByHand] = useState(false)
  useEffect(() => {
    if (recommended && !chosenByHand) setDifficulty(recommended)
  }, [recommended, chosenByHand])
  const [formError, setFormError] = useState<string | null>(null)

  const done = isGenerationDone({ isGenerating, generationProgress, generationError })
  const showForm = !isGenerating && !done

  useEffect(() => {
    if (!done) return
    const timer = setTimeout(() => navigate('/game/current'), 1500)
    return () => clearTimeout(timer)
  }, [done, navigate])

  if (!found) {
    return (
      <div className="page-container">
        <header className="page-header">
          <h1>単元が見つかりません</h1>
        </header>
        <footer className="page-footer">
          <Link to="/course">学習コースへ戻る</Link>
        </footer>
      </div>
    )
  }
  const { unit, index } = found

  // 新しい順に並べる（番号は作った順の通し番号）
  const puzzleIds = lecture ? lecturePuzzleIds(lecture) : []
  const puzzles = puzzleIds
    .map((id, i) => ({ id, number: i + 1, puzzle: savedPuzzles[id] as CrosswordPuzzle | undefined }))
    .reverse()

  // 保存された盤面から状態を判断する（全マス正解=完成、1マスでも入力あり=途中）
  const statusOf = (puzzleId: string) => {
    const cells = (savedProgress[playerPuzzleKey(puzzleId)]?.grid ?? []).flat().filter((c) => !c.isBlocked)
    const filled = cells.filter((c) => c.userInput)
    if (filled.length === 0) return '未着手'
    const lang = savedPuzzles[puzzleId]?.language
    const ok = (c: (typeof cells)[number]) =>
      !!c.userInput &&
      !!c.letter &&
      (lang === 'en' ? c.userInput.toUpperCase() === c.letter.toUpperCase() : c.userInput === c.letter)
    return cells.every(ok) ? '完成' : '途中'
  }

  const handleGenerate = async () => {
    setFormError(null)
    try {
      // 出題語リストがある単元は、その語から盤面を作る（理解度を測る語に固定するため）。
      // 語ごとの到達度も付けて送る。到達度を出題に使うかは、サーバが参加者の出題方式（適応／固定）で決める
      // （固定の参加者の分も、生成の記録に「出題時点の到達度」として残る）。
      const puzzleId = await generatePuzzle(unit.sourceUrls, [], course.language, difficulty, {
        terms: unit.terms ? withLearnerState(unit.terms, lectureId, masteryByConcept) : undefined,
        participantId: participantId ?? undefined,
        lectureId,
        recommendedDifficulty: recommended ?? undefined,
      })
      const st = useCrosswordStore.getState()
      const puzzle = st.savedPuzzles[puzzleId] ?? st.puzzle
      if (puzzle) {
        await addPuzzleToLecture(lectureId, puzzleId, conceptsFromPuzzle(puzzle, lectureId), course)
      }
    } catch (error) {
      console.error('生成エラー:', error)
      if (!(error instanceof APIError)) {
        setFormError('予期しないエラーが発生しました。もう一度お試しください。')
      }
    }
  }

  return (
    <div className="page-container dashboard">
      <header className="page-header">
        <h1>{unitLabel(index, unit.title)}</h1>
        <p>
          {course.title}
          {unit.sessions && unit.sessions.length > 0 && `（授業日: ${unit.sessions.join('・')}）`}
        </p>
      </header>

      <main className="main-content">
        <GenerationStatus />

        {showForm && puzzles.length > 0 && (
          <section className="unit-puzzles">
            <h2>この単元のパズル</h2>
            <p className="unit-puzzles__lead">
              以前のパズルも解き直せます。同じ語が別のパズルに出たときも、その語の到達度は1つにまとめて記録されます。
            </p>
            <ul className="unit-puzzles__list">
              {puzzles.map(({ id, number, puzzle }) => (
                <li key={id} className="unit-puzzle">
                  <div className="unit-puzzle__info">
                    <span className="unit-puzzle__name">
                      パズル{number}
                      {number === puzzleIds.length && <span className="unit-puzzle__new">最新</span>}
                    </span>
                    {puzzle ? (
                      <span className="unit-puzzle__meta">
                        {[
                          puzzle.difficulty && DIFFICULTY_LABELS[puzzle.difficulty],
                          formatDate(puzzle.createdAt) && `${formatDate(puzzle.createdAt)} 作成`,
                          `${puzzle.clues.across.length + puzzle.clues.down.length}語`,
                          statusOf(id),
                        ]
                          .filter(Boolean)
                          .join('・')}
                      </span>
                    ) : (
                      <span className="unit-puzzle__meta">この端末には盤面が残っていません</span>
                    )}
                  </div>
                  {puzzle && <ZoneBar counts={puzzleZoneCounts(puzzle, lectureId, masteryByConcept)} />}
                  <button
                    className="course-btn course-btn--primary unit-puzzle__play"
                    onClick={() => navigate(`/game/${id}`)}
                    disabled={!puzzle}
                  >
                    {statusOf(id) === '完成' ? '解き直す' : '解く'}
                  </button>
                </li>
              ))}
            </ul>
          </section>
        )}

        {showForm && (
          <div className="generation-form">
            <h2 className="unit-create__title">
              {puzzles.length > 0 ? '新しいパズルを作る' : 'パズルを作る'}
            </h2>
            <div className="course-unit__source">
              <h3>出題する資料</h3>
              {unit.sourceUrls.map((url) => (
                <a key={url} href={url} target="_blank" rel="noreferrer">
                  {unit.title}（Scrapbox）
                </a>
              ))}
            </div>

            <DifficultyToggle
              value={difficulty}
              onChange={(d) => {
                setChosenByHand(true)
                setDifficulty(d)
              }}
              disabled={isGenerating}
            />
            {recommendation && (
              <p className="course-unit__recommend">
                おすすめ: <strong>{DIFFICULTY_LABELS[recommendation.difficulty]}</strong>
                <span className="course-unit__recommend-detail">
                  （この単元の語の習熟度の平均 {Math.round(recommendation.averageMastery * 100)}%・解いたことのある語{' '}
                  {recommendation.seenCount}/{recommendation.total}語。単元の語を分かるほど難しい難易度をおすすめします）
                </span>
              </p>
            )}

            {puzzles.length > 0 && (
              <p className="course-unit__note">
                新しく作っても、上の以前のパズルとこれまでの解答の記録はそのまま残ります。
              </p>
            )}

            {(formError || generationError) && (
              <div className="error-message">{formError || generationError}</div>
            )}

            <div className="submit-section">
              <button
                type="button"
                className="generate-button"
                onClick={() => void handleGenerate()}
                disabled={isGenerating}
              >
                {puzzles.length > 0 ? '新しいパズルを作成' : 'パズルを作成'}
              </button>
            </div>
          </div>
        )}
      </main>

      {showForm && (
        <footer className="page-footer">
          <Link to="/course">学習コースへ戻る</Link>
        </footer>
      )}
    </div>
  )
}

export default CourseUnitPage
