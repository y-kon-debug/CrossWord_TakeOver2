/**
 * その日の変動: 選んだ1日のあいだに、既知・境界・未知の内訳がどう動いたかを見る。
 *
 * - その日の始め → 終わりの内訳と増減（前日比）
 * - 解答ごとの内訳の推移（積み上げ面グラフ。横軸は解答した時刻）
 * - その日に解いた概念の変化（上がった / 下がった / 変わらない）
 */
import type { DayDetail, ConceptChange } from '../../utils/analytics';
import { diffCounts } from '../../utils/analytics';
import { ZONE_ORDER, ZONE_META, zoneColorVar, zoneLabel } from '../../utils/zones';
import type { MasteryZone } from '../../types/learning';
import { MasteryTimelineChart } from './MasteryTimelineChart';

interface Props {
  detail: DayDetail;
  /** 活動のあった日の一覧（選択肢） */
  days: { day: number; label: string }[];
  onSelectDay: (day: number) => void;
  /** conceptId → 講義の表示名（「第1回」など） */
  lectureLabelOf: (lectureId: string) => string;
}

const signed = (n: number) => (n > 0 ? `+${n}` : n < 0 ? `${n}` : '±0');

function ZoneChip({ zone }: { zone: MasteryZone }) {
  return (
    <span className="zone-chip">
      <span className="zone-chip__swatch" style={{ background: zoneColorVar(zone) }} aria-hidden="true" />
      {zoneLabel(zone)}
    </span>
  );
}

const DIRECTION_LABEL: Record<ConceptChange['direction'], string> = {
  1: '上がった',
  [-1]: '下がった',
  0: '変わらない',
};

export function DayDetailPanel({ detail, days, onSelectDay, lectureLabelOf }: Props) {
  const diff = diffCounts(detail.start, detail.end);
  const solvedCount = detail.steps.length - 1;
  const up = detail.changes.filter((c) => c.direction === 1).length;
  const down = detail.changes.filter((c) => c.direction === -1).length;

  return (
    <section className="dashboard__panel">
      <div className="day-detail__head">
        <h2>その日の変動</h2>
        <label className="day-detail__picker">
          日付
          <select value={detail.day} onChange={(e) => onSelectDay(Number(e.target.value))}>
            {days.map((d) => (
              <option key={d.day} value={d.day}>
                {d.label}
              </option>
            ))}
          </select>
        </label>
      </div>
      <p className="day-detail__lead">
        {`${detail.label} は ${solvedCount} 件の解答を記録し、${detail.changes.length} 語を解きました`}
        {`（領域が上がった ${up} 語・下がった ${down} 語）。`}
        上の「到達度の推移」で日をクリックしても切り替えられます。点数の付け方はページ下の「到達度は何をしたら変わる？」にあります。
      </p>

      {/* その日の始め → 終わり */}
      <div className="day-detail__tiles">
        {ZONE_ORDER.map((z) => (
          <div key={z} className="stat-tile">
            <div className="stat-tile__bar" style={{ background: zoneColorVar(z) }} aria-hidden="true" />
            <div className="stat-tile__label">{ZONE_META[z].label}</div>
            <div className="stat-tile__value">
              {detail.end[z]}
              <span className={`day-detail__diff day-detail__diff--${diff[z] === 0 ? 'zero' : 'nonzero'}`}>
                {signed(diff[z])}
              </span>
            </div>
            <div className="stat-tile__sub">その日の始め {detail.start[z]}</div>
          </div>
        ))}
      </div>

      {/* 解答ごとの推移 */}
      <h3 className="day-detail__subhead">1日のなかの推移（解答を記録した時刻ごと）</h3>
      <MasteryTimelineChart data={detail.steps} ariaLabel={`${detail.label} の1日のなかの推移`} />

      {/* その日に解いた概念 */}
      <h3 className="day-detail__subhead">この日に解いた語</h3>
      {detail.changes.length === 0 ? (
        <p className="chart-empty">この日に解いた語はありません。</p>
      ) : (
        <div className="day-detail__scroll">
          <table className="dashboard__table day-detail__table">
            <thead>
              <tr>
                <th>語</th>
                <th>講義</th>
                <th>変化</th>
                <th>始め → 終わり</th>
                <th>到達度</th>
                <th>最後の解答の点数と理由</th>
                <th>解いた回数</th>
              </tr>
            </thead>
            <tbody>
              {detail.changes.map((c) => (
                <tr key={c.concept.id} className={`day-detail__row--${c.direction === 1 ? 'up' : c.direction === -1 ? 'down' : 'same'}`}>
                  <td>{c.concept.term}</td>
                  <td>{lectureLabelOf(c.concept.lectureId)}</td>
                  <td>{DIRECTION_LABEL[c.direction]}</td>
                  <td>
                    <ZoneChip zone={c.fromZone} /> → <ZoneChip zone={c.toZone} />
                  </td>
                  <td>
                    {c.fromMastery.toFixed(2)} → {c.toMastery.toFixed(2)}
                    <span className="score-explain">最後の解答で：{c.lastStepText}</span>
                  </td>
                  <td>
                    <strong>{c.lastScore.score.toFixed(2)}</strong>
                    {c.lastScoreLines.map((line) => (
                      <span key={line} className="score-explain">
                        {line}
                      </span>
                    ))}
                  </td>
                  <td>{c.attemptsToday}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}
