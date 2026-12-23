/**
 * V1: 学習到達度の時系列積み上げ面グラフ（成長を一目で）
 *
 * 縦軸=概念数、横軸=学習日。既知を下に積み、成長で青が伸び上がる。
 * SVGを手描きし、外部チャートライブラリには依存しない。
 * ホバーで縦線＋ツールチップ（dataviz の interaction 指針）。
 */
import { useRef, useState } from 'react';
import type { TimelinePoint } from '../../utils/analytics';
import { ZONE_ORDER, ZONE_META, zoneColorVar, zoneLabel } from '../../utils/zones';

const VB_W = 720;
const VB_H = 360;
const PAD = { top: 16, right: 16, bottom: 32, left: 36 };
const INNER_W = VB_W - PAD.left - PAD.right;
const INNER_H = VB_H - PAD.top - PAD.bottom;

interface Props {
  data: TimelinePoint[];
  /** 点をクリックしたとき（その日の詳細を開く用）。無ければクリックできない */
  onSelect?: (index: number) => void;
  /** 選択中の点（縦線で示す） */
  selectedIndex?: number | null;
  ariaLabel?: string;
}

export function MasteryTimelineChart({ data, onSelect, selectedIndex, ariaLabel }: Props) {
  const svgRef = useRef<SVGSVGElement>(null);
  const [hover, setHover] = useState<number | null>(null);

  if (data.length === 0) {
    return <p className="chart-empty">データがありません。</p>;
  }

  const total =
    data[0].counts.known + data[0].counts.boundary + data[0].counts.unknown || 1;

  const n = data.length;
  const x = (i: number) => PAD.left + (n === 1 ? INNER_W / 2 : (i / (n - 1)) * INNER_W);
  const y = (v: number) => PAD.top + INNER_H - (v / total) * INNER_H;

  // 積み上げ: 下から known -> boundary -> unknown。各点の上端yを算出。
  const bands = ZONE_ORDER.map((zone, zi) => {
    const upperPts: string[] = [];
    const lowerPts: string[] = [];
    data.forEach((p, i) => {
      let base = 0;
      for (let k = 0; k < zi; k++) base += p.counts[ZONE_ORDER[k]];
      const top = base + p.counts[zone];
      upperPts.push(`${x(i)},${y(top)}`);
      lowerPts.push(`${x(i)},${y(base)}`);
    });
    const path = `M ${upperPts.join(' L ')} L ${lowerPts.reverse().join(' L ')} Z`;
    // 各バンド上端の線（2pxのサーフェス色ギャップ用）
    const topLine = `M ${upperPts.join(' L ')}`;
    return { zone, path, topLine };
  });

  // Y軸目盛り（0..total を 4分割）
  const ticks = 4;
  const yTicks = Array.from({ length: ticks + 1 }, (_, k) => Math.round((total * k) / ticks));

  const onMove = (e: React.MouseEvent<SVGSVGElement>) => {
    const svg = svgRef.current;
    if (!svg) return;
    const rect = svg.getBoundingClientRect();
    const px = ((e.clientX - rect.left) / rect.width) * VB_W;
    const ratio = (px - PAD.left) / INNER_W;
    const idx = Math.round(ratio * (n - 1));
    setHover(Math.max(0, Math.min(n - 1, idx)));
  };

  const hp = hover != null ? data[hover] : null;

  return (
    <div className="chart">
      <svg
        ref={svgRef}
        viewBox={`0 0 ${VB_W} ${VB_H}`}
        className="chart__svg"
        role="img"
        aria-label={ariaLabel ?? '学習到達度の時系列推移'}
        onMouseMove={onMove}
        onMouseLeave={() => setHover(null)}
        onClick={() => onSelect && hover != null && onSelect(hover)}
        style={onSelect ? { cursor: 'pointer' } : undefined}
      >
        {/* グリッド + Y軸ラベル */}
        {yTicks.map((v) => (
          <g key={v}>
            <line
              x1={PAD.left}
              x2={PAD.left + INNER_W}
              y1={y(v)}
              y2={y(v)}
              className="chart__grid"
            />
            <text x={PAD.left - 6} y={y(v) + 4} className="chart__ytick" textAnchor="end">
              {v}
            </text>
          </g>
        ))}

        {/* 積み上げバンド */}
        {bands.map((b) => (
          <path key={b.zone} d={b.path} fill={zoneColorVar(b.zone)} />
        ))}
        {/* バンド境界の2pxサーフェスギャップ */}
        {bands.map((b) => (
          <path
            key={`line-${b.zone}`}
            d={b.topLine}
            className="chart__band-gap"
            fill="none"
          />
        ))}

        {/* X軸ラベル（多い場合は間引く） */}
        {data.map((p, i) => {
          const step = Math.ceil(n / 8);
          if (i % step !== 0 && i !== n - 1) return null;
          return (
            <text key={i} x={x(i)} y={VB_H - 10} className="chart__xtick" textAnchor="middle">
              {p.label}
            </text>
          );
        })}

        {/* 選択中の点 */}
        {selectedIndex != null && selectedIndex >= 0 && selectedIndex < n && (
          <line
            x1={x(selectedIndex)}
            x2={x(selectedIndex)}
            y1={PAD.top}
            y2={PAD.top + INNER_H}
            className="chart__selected"
          />
        )}

        {/* ホバー縦線 */}
        {hp && (
          <line
            x1={x(hover!)}
            x2={x(hover!)}
            y1={PAD.top}
            y2={PAD.top + INNER_H}
            className="chart__crosshair"
          />
        )}
      </svg>

      {/* ツールチップ */}
      {hp && (
        <div className="chart__tooltip" role="status">
          <div className="chart__tooltip-title">{hp.label}</div>
          {ZONE_ORDER.map((z) => (
            <div key={z} className="chart__tooltip-row">
              <span
                className="chart__tooltip-swatch"
                style={{ background: zoneColorVar(z) }}
                aria-hidden="true"
              />
              {zoneLabel(z)}: <strong>{hp.counts[z]}</strong>
            </div>
          ))}
        </div>
      )}

      {/* 直接ラベル（最新時点の内訳）: 色以外の識別チャネル */}
      <div className="chart__direct-labels">
        {ZONE_ORDER.map((z) => (
          <span key={z} className="chart__direct-label">
            <span
              className="chart__direct-swatch"
              style={{ background: zoneColorVar(z) }}
              aria-hidden="true"
            />
            {ZONE_META[z].label} {data[n - 1].counts[z]}
          </span>
        ))}
      </div>
    </div>
  );
}
