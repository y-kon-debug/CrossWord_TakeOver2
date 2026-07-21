/**
 * V3: 講義(行)×概念(セル)のヒートマップ（振り返りの入口）
 *
 * どの回・どの概念が手薄かを一覧する。セル色=領域。
 * 色だけに頼らないよう、セルにツールチップ(title)と行末サマリを添える。
 * CSS Grid ではなく素朴な div セルで、行=講義・列=概念を並べる。
 */
import type { HeatmapRow } from '../../utils/analytics';
import { zoneColorVar, zoneLabel } from '../../utils/zones';

interface Props {
  rows: HeatmapRow[];
}

export function ZoneHeatmap({ rows }: Props) {
  if (rows.length === 0) return <p className="chart-empty">データがありません。</p>;

  return (
    <div className="heatmap" role="table" aria-label="講義×概念の到達度ヒートマップ">
      {rows.map((row) => (
        <div key={row.lecture.id} className="heatmap__row" role="row">
          <div className="heatmap__rowlabel" role="rowheader" title={row.lecture.title}>
            <span className="heatmap__rowindex">{row.lecture.index}</span>
            <span className="heatmap__rowtitle">{row.lecture.title}</span>
          </div>
          <div className="heatmap__cells">
            {row.cells.map((cell) => (
              <div
                key={cell.concept.id}
                role="cell"
                className={`heatmap__cell${cell.attempted ? '' : ' heatmap__cell--empty'}`}
                style={{ background: zoneColorVar(cell.zone) }}
                title={`${cell.concept.term}｜${zoneLabel(cell.zone)}${
                  cell.attempted ? `（習熟 ${Math.round(cell.mastery * 100)}%）` : '（未挑戦）'
                }`}
              >
                <span className="heatmap__cellterm">{cell.concept.term}</span>
              </div>
            ))}
          </div>
          <div className="heatmap__rowsummary" role="cell">
            既知{row.counts.known}・境界{row.counts.boundary}・未知{row.counts.unknown}
          </div>
        </div>
      ))}
    </div>
  );
}
