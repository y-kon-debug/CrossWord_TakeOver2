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
import { ACTIVE_COURSE, isCourseLectureId, unitLabel } from '../courses';
import {
  buildMasteryTimeline,
  buildHeatmap,
  buildDayDetail,
  diffCounts,
  type ZoneCounts,
} from '../utils/analytics';
import { ZONE_ORDER, ZONE_META, zoneColorVar } from '../utils/zones';
import { MasteryTimelineChart } from '../components/dashboard/MasteryTimelineChart';
import { DayDetailPanel } from '../components/dashboard/DayDetailPanel';
import { MasteryGuide } from '../components/dashboard/MasteryGuide';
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

  // コースの単元とその概念だけを対象にする
  // （自由生成や以前の形式の記録がダッシュボードを汚さないように）。
  const courseLectures = useMemo(
    () =>
      lectures
        .filter((l) => isCourseLectureId(ACTIVE_COURSE, l.id))
        .sort((a, b) => a.index - b.index),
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

  // 「その日の変動」で見る日。未選択なら最新の活動日。
  // timeline の各点の t はその日の終わりなので、0:00 に戻して日として扱う。
  const activeDays = useMemo(
    () =>
      courseAttempts.length === 0
        ? []
        : timeline.map((p) => {
            const d = new Date(p.t);
            d.setHours(0, 0, 0, 0);
            return { day: d.getTime(), label: p.label };
          }),
    [timeline, courseAttempts.length],
  );
  const [selectedDay, setSelectedDay] = useState<number | null>(null);
  const shownDay =
    selectedDay != null && activeDays.some((d) => d.day === selectedDay)
      ? selectedDay
      : activeDays.length > 0
        ? activeDays[activeDays.length - 1].day
        : null;
  const dayDetail = useMemo(
    () => (shownDay == null ? null : buildDayDetail(courseAttempts, courseConcepts, shownDay)),
    [shownDay, courseAttempts, courseConcepts],
  );
  const lectureLabelOf = (lectureId: string) => {
    const l = courseLectures.find((x) => x.id === lectureId);
    return l ? unitLabel(l.index, l.title) : '';
  };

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

  const hasData = courseConcepts.length > 0;

  return (
    <div className="page-container dashboard">
      <header className="page-header">
        <h1>学習到達度ダッシュボード（{ACTIVE_COURSE.title}）</h1>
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
                  <MasteryTimelineChart
                    data={timeline}
                    onSelect={activeDays.length > 0 ? (i) => setSelectedDay(activeDays[i].day) : undefined}
                    selectedIndex={activeDays.findIndex((d) => d.day === shownDay)}
                  />
                </section>

                {dayDetail && (
                  <DayDetailPanel
                    detail={dayDetail}
                    days={activeDays}
                    onSelectDay={setSelectedDay}
                    lectureLabelOf={lectureLabelOf}
                  />
                )}

                <section className="dashboard__panel">
                  <h2>単元×概念のヒートマップ</h2>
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
                        <th key={z}>{ZONE_META[z].label}（前回比）</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {timeline.map((p, i) => {
                      // 前回 = 1つ前の活動日の終わり。最初の日は全概念が未知の状態と比べる。
                      const prev =
                        i > 0
                          ? timeline[i - 1].counts
                          : { known: 0, boundary: 0, unknown: courseConcepts.length };
                      const d = diffCounts(prev, p.counts);
                      return (
                        <tr key={p.t}>
                          <td>{p.label}</td>
                          {ZONE_ORDER.map((z) => (
                            <td key={z}>
                              {p.counts[z]}（{d[z] > 0 ? `+${d[z]}` : d[z] < 0 ? d[z] : '±0'}）
                            </td>
                          ))}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </section>
            )}

            {/* 補足説明なので、グラフ・表の後ろ（ページの一番下）に置く */}
            <MasteryGuide />
          </>
        )}
      </main>

      <footer className="page-footer">
        <Link to="/course">学習コース</Link>
        {' | '}
        <Link to="/settings">設定</Link>
      </footer>
    </div>
  );
}

export default DashboardPage;
