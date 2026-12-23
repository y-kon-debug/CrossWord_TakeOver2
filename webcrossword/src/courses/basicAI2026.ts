/**
 * 人工知能基礎（2026年後期・はこだて未来大学）のコース定義
 *
 * 資料: Scrapbox プロジェクト BasicAI2026（公開）。
 * 単元は講義ページ1つを1単元とし、「講義資料とスケジュール」ページに出てくる順に並べる。
 * 1つのページを2週にわたって扱った回があるため、授業日（sessions）は複数になることがある。
 */
import { scrapboxPageUrl, type CourseDefinition, type CourseTerm, type CourseUnit } from './types';
// 出題語リスト（単元 slug → 語）。確認用の表は docs/出題語リスト_人工知能基礎2026.md
import termList from './terms/basicai2026.json';

const PROJECT = 'BasicAI2026';
const TERMS = termList.units as Record<string, CourseTerm[]>;

const unit = (slug: string, title: string, sessions: string[]): CourseUnit => ({
  slug,
  title,
  sourceUrls: [scrapboxPageUrl(PROJECT, title)],
  sessions,
  terms: TERMS[slug],
});

export const BASIC_AI_2026: CourseDefinition = {
  id: 'basicai2026',
  title: '人工知能基礎',
  term: '2026年度 後期',
  language: 'ja',
  homeUrl: `https://scrapbox.io/${PROJECT}/`,
  units: [
    unit('intro', 'イントロダクション：昨今の生成AIの話題から', ['9/25']),
    unit('what-is-ai', '人工知能とは何か？', ['10/2']),
    unit('agent', '知的エージェントとしての人工知能', ['10/9', '10/23']),
    unit('search-basics', '探索の基本', ['10/9', '10/23']),
    unit('informed-search', '知識を用いた探索', ['10/23', '10/30']),
    unit('game-search', '探索：ゲームの理論', ['11/6', '11/13']),
    unit('dynamic-programming', '動的計画法', ['11/13', '11/20']),
    unit('bayes-basics', 'ベイズ推論の基本', ['11/20', '11/27']),
    unit('bayes-applications', 'ベイズ推論の応用', ['11/27', '12/11']),
    unit('logic', '記号論理', ['12/18']),
    unit('proof-qa', '証明と質問応答', ['12/25']),
  ],
};
