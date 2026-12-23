/**
 * 科目コースの定義
 *
 * コースは「どの科目を・どの単元に分けて・各単元をどの資料から出題するか」を表すデータ。
 * 画面や学習記録はこの定義を読むだけにして、科目ごとの違いはデータ側に閉じ込める。
 * 別の科目を扱うときは、定義を1つ追加して ACTIVE_COURSE を差し替えればよい。
 */
import type { Lecture } from '../types/learning';

/**
 * 出題語リストの1語。単元の理解度を測る語として、あらかじめ選んで固定したもの。
 * - term: 資料本文に出てくる表記（ヒントの文脈を探すのに使う）
 * - reading: 盤面に入る答え（カタカナ）
 * - level: basic=単元の中心となる語、advanced=発展・周辺の語（難易度の調整に使う）
 */
export interface CourseTerm {
  term: string;
  reading: string;
  level: 'basic' | 'advanced';
}

/** コースの1単元（=1つの講義資料ページ）。 */
export interface CourseUnit {
  /** 単元の安定ID。記録（Attempt・ログ）に残るので、公開後は変えない。 */
  slug: string;
  /** 単元名（資料のページ名）。 */
  title: string;
  /** 出題に使う資料のURL。 */
  sourceUrls: string[];
  /** その単元を扱った授業日（表示用。例: "10/9"）。 */
  sessions?: string[];
  /**
   * 出題語リスト。あれば生成はこの語から盤面を作る。
   * 無い単元（や、資料から語が見つからないとき）は、資料の語の出現頻度（TF-IDF）で選ぶ。
   */
  terms?: CourseTerm[];
}

export interface CourseDefinition {
  /** コースの安定ID。単元の記録IDの頭に付く。公開後は変えない。 */
  id: string;
  /** 科目名。 */
  title: string;
  /** 開講期など（表示用）。 */
  term?: string;
  /** 資料の言語。生成時の言語として使う。 */
  language: 'ja' | 'en';
  /** 科目の資料トップのURL（表示用）。 */
  homeUrl?: string;
  /** 単元（並び順がそのまま単元番号になる）。 */
  units: CourseUnit[];
}

/** 単元の学習記録上のID（例: "basicai2026:search-basics"）。 */
export const unitLectureId = (course: CourseDefinition, unit: CourseUnit): string =>
  `${course.id}:${unit.slug}`;

/** コースの単元を、学習記録の Lecture（未生成の状態）として並べる。 */
export function courseLectures(course: CourseDefinition): Lecture[] {
  return course.units.map((unit, i) => ({
    id: unitLectureId(course, unit),
    index: i + 1,
    title: unit.title,
    puzzleId: null,
  }));
}

/** slug から単元と単元番号を引く。 */
export function findUnitBySlug(
  course: CourseDefinition,
  slug: string,
): { unit: CourseUnit; index: number } | undefined {
  const i = course.units.findIndex((u) => u.slug === slug);
  return i < 0 ? undefined : { unit: course.units[i], index: i + 1 };
}

/** 学習記録の lectureId から単元を引く（コース外の記録なら undefined）。 */
export function findUnitByLectureId(
  course: CourseDefinition,
  lectureId: string,
): { unit: CourseUnit; index: number } | undefined {
  const i = course.units.findIndex((u) => unitLectureId(course, u) === lectureId);
  return i < 0 ? undefined : { unit: course.units[i], index: i + 1 };
}

/** その lectureId がコースの単元か。 */
export const isCourseLectureId = (course: CourseDefinition, lectureId: string): boolean =>
  findUnitByLectureId(course, lectureId) !== undefined;

/** 単元の表示名（例: "第3単元 探索の基本"）。 */
export const unitLabel = (index: number, title: string): string => `第${index}単元 ${title}`;

/** Scrapbox のページURL。 */
export const scrapboxPageUrl = (project: string, title: string): string =>
  `https://scrapbox.io/${project}/${encodeURIComponent(title.replace(/ /g, '_'))}`;
