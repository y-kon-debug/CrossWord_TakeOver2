/**
 * 3領域の凡例。色だけに頼らないための識別チャネル（relief rule）。
 * ≥2系列では常に凡例を出す、という dataviz の原則に対応。
 */
import { ZONE_ORDER, ZONE_META, zoneColorVar } from '../../utils/zones';

export function ZoneLegend() {
  return (
    <ul className="zone-legend" aria-label="領域の凡例">
      {ZONE_ORDER.map((z) => (
        <li key={z} className="zone-legend__item">
          <span
            className="zone-legend__swatch"
            style={{ background: zoneColorVar(z) }}
            aria-hidden="true"
          />
          {ZONE_META[z].label}
        </li>
      ))}
    </ul>
  );
}
