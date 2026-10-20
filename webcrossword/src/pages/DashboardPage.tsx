/**
 * 学習到達度ダッシュボード
 *
 * V1（時系列積み上げ）＋ V3（ヒートマップ）を表示する。
 * 実データが無い間はダミーデータで検証できるよう、空ならシード投入する。
 * テーブル表示（relief rule）で色以外の識別チャネルも提供する。
 */
import { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useLearningStore } from '../store/learningStore';
import { COURSE_SIZE } from '../types/learning';
import {
  buildMasteryTimeline,
  buildHeatmap,
  type ZoneCounts,
} from '../utils/analytics';
import { ZONE_ORDER, ZONE_META, zoneColorVar } from '../utils/zones';
import { MasteryTimelineChart } from '../components/dashboard/MasteryTimelineChart';
import { ZoneHeatmap } from '../components/dashboard/ZoneHeatmap';
import { ZoneLegend } from '../components/dashboard/ZoneLegend';
import {
  makeDummyLecturesAndConcepts,
  makeDummyAttempts,
} from '../data/dummyLearning';
import '../styles/Dashboard.css';

function DashboardPage() {
  const {
    lectures,
    concepts,
    attempts,
    masteryByConcept,
    loaded,
    init,
    seed,
    recordAttempt,
    reset,
  } = useLearningStore();

  const [showTable, setShowTable] = useState(false);
  const [seeding, setSeeding] = useState(false);

  // 初回ロード
  useEffect(() => {
    if (!loaded) void init();
  }, [loaded, init]);

  // コースの回（第1〜15回）とその概念だけを対象にする
  // （自由生成の残りがダッシュボードを汚さないように）。
  const courseLectures = useMemo(
    () => lectures.filter((l) => l.index >= 1 && l.index <= COURSE_SIZE),
    [lectures],
  );
  const courseConcepts = useMemo(() => {
    const ids = new Set(courseLectures.map((l) => l.id));
    return concepts.filter((c) => ids.has(c.lectureId));
  }, [courseLectures, concepts]);
  const courseAttempts = useMemo(() => {
    const ids = new Set(courseLectures.map((l) => l.id));
    return attempts.filter((a) => ids.has(a.lectureId));
  }, [courseLectures, attempts]);

  const timeline = useMemo(
    () => buildMasteryTimeline(courseAttempts, courseConcepts),
    [courseAttempts, courseConcepts],
  );
  const heatmap = useMemo(
    () => buildHeatmap(courseLectures, courseConcepts, masteryByConcept),
    [courseLectures, courseConcepts, masteryByConcept],
  );

  const totalCounts: ZoneCounts =
    timeline.length > 0
      ? timeline[timeline.length - 1].counts
      : { known: 0, boundary: 0, unknown: 0 };
  const total = totalCounts.known + totalCounts.boundary + totalCounts.unknown || 1;

  // ダミーデータ投入（検証用）
  const loadDummy = async () => {
    setSeeding(true);
    const { lectures: ls, concepts: cs } = makeDummyLecturesAndConcepts();
    await seed(ls, cs);
    const dummyAttempts = makeDummyAttempts(cs, 4);
    for (const a of dummyAttempts) {
      await recordAttempt({
        conceptId: a.conceptId,
        lectureId: a.lectureId,
        timestamp: a.timestamp,
        correct: a.correct,
        mistakeCount: a.mistakeCount,
        usedAdditionalHint: a.usedAdditionalHint,
        revealedAnswer: a.revealedAnswer,
        solveTimeMs: a.solveTimeMs,
        crossingRatio: a.crossingRatio,
      });
    }
    setSeeding(false);
  };

  const hasData = concepts.length > 0;

  return (
    <div className="page-container dashboard">
      <header className="page-header">
        <h1>学習到達度ダッシュボード</h1>
        <p>クロスワードの解答データから、既知・境界・未知の3領域で到達度を可視化します</p>
      </header>

      <main className="main-content">
        {!hasData ? (
          <div className="dashboard__empty">
            <p>まだ学習データがありません。</p>
            <button className="dashboard__btn" onClick={loadDummy} disabled={seeding}>
              {seeding ? '投入中…' : 'ダミーデータで試す'}
            </button>
            <p className="dashboard__hint">
              ※ 実際の講義資料が揃うまでの検証用。成長が見えるサンプルを生成します。
            </p>
          </div>
        ) : (
          <>
            {/* サマリ（3領域の現在の内訳） */}
            <section className="dashboard__summary">
              {ZONE_ORDER.map((z) => (
                <div key={z} className="stat-tile">
                  <div
                    className="stat-tile__bar"
                    style={{ background: zoneColorVar(z) }}
                    aria-hidden="true"
                  />
                  <div className="stat-tile__label">{ZONE_META[z].label}</div>
                  <div className="stat-tile__value">{totalCounts[z]}</div>
                  <div className="stat-tile__sub">
                    {Math.round((totalCounts[z] / total) * 100)}%
                  </div>
                </div>
              ))}
            </section>

            <div className="dashboard__controls">
              <ZoneLegend />
              <div className="dashboard__control-btns">
                <button
                  className="dashboard__btn dashboard__btn--ghost"
                  onClick={() => setShowTable((v) => !v)}
                  aria-pressed={showTable}
                >
                  {showTable ? 'グラフ表示' : 'テーブル表示'}
                </button>
                <button
                  className="dashboard__btn dashboard__btn--ghost"
                  onClick={() => void reset()}
                >
                  データを消す
                </button>
              </div>
            </div>

            {!showTable ? (
              <>
                <section className="dashboard__panel">
                  <h2>到達度の推移</h2>
                  <MasteryTimelineChart data={timeline} />
                </section>

                <section className="dashboard__panel">
                  <h2>講義×概念のヒートマップ</h2>
                  <ZoneHeatmap rows={heatmap} />
                </section>
              </>
            ) : (
              <section className="dashboard__panel">
                <h2>データテーブル</h2>
                <table className="dashboard__table">
                  <thead>
                    <tr>
                      <th>日付</th>
                      {ZONE_ORDER.map((z) => (
                        <th key={z}>{ZONE_META[z].label}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {timeline.map((p) => (
                      <tr key={p.t}>
                        <td>{p.label}</td>
                        {ZONE_ORDER.map((z) => (
                          <td key={z}>{p.counts[z]}</td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </section>
            )}
          </>
        )}
      </main>

      <footer className="page-footer">
        <Link to="/course">学習コース</Link>
        {' | '}
        <Link to="/">自由生成へ</Link>
      </footer>
    </div>
  );
}

export default DashboardPage;
