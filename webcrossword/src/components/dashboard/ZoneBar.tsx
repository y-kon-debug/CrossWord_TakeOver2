/** 既知・境界・未知の割合を1本の横棒で表す（コース画面・単元画面で使う）。 */
import type { ZoneCounts } from '../../utils/analytics'
import { ZONE_ORDER, ZONE_META, zoneColorVar } from '../../utils/zones'

export function ZoneBar({ counts }: { counts: ZoneCounts }) {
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
