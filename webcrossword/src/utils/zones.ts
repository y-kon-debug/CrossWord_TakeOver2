/**
 * 3領域（既知・境界・未知）の表示メタ情報を一元管理する。
 *
 * 配色は dataviz スキルの検証済みパレットに基づく:
 *   既知 known    = 青  #2a78d6 / dark #3987e5（達成）
 *   境界 boundary = 黄  #eda100 / dark #c98500（ZPD・進行中）
 *   未知 unknown  = 灰  #898781（未到達＝背景へ退く）
 * CVD分離は良好(ΔE 68.4)。黄はコントラストが低いため、色だけに頼らず
 * 凡例・直接ラベル・テーブル表示（relief rule）で識別性を補う。
 */

import type { MasteryZone } from '../types/learning';

export interface ZoneMeta {
  id: MasteryZone;
  label: string; // 日本語表示名
  /** 積み上げ順（下=0）。既知を下に置き、成長で青が伸び上がる。 */
  stackOrder: number;
  cssVar: string; // 色を参照するCSS変数名
}

export const ZONE_META: Record<MasteryZone, ZoneMeta> = {
  known: { id: 'known', label: '既知', stackOrder: 0, cssVar: '--zone-known' },
  boundary: { id: 'boundary', label: '境界', stackOrder: 1, cssVar: '--zone-boundary' },
  unknown: { id: 'unknown', label: '未知', stackOrder: 2, cssVar: '--zone-unknown' },
};

/** 積み上げ・凡例で使う表示順（下→上 / 左→右）。 */
export const ZONE_ORDER: MasteryZone[] = ['known', 'boundary', 'unknown'];

export const zoneColorVar = (zone: MasteryZone): string =>
  `var(${ZONE_META[zone].cssVar})`;

export const zoneLabel = (zone: MasteryZone): string => ZONE_META[zone].label;
