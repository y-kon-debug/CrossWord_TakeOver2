/**
 * 「到達度は何をしたら変わるか」の説明。
 * 数値は MASTERY_CONFIG から読むので、点数の付け方を変えても説明がずれない。
 */
import { MASTERY_CONFIG as C } from '../../utils/mastery';
import { zoneColorVar } from '../../utils/zones';
import type { MasteryZone } from '../../types/learning';

const f2 = (n: number) => n.toFixed(2);
/** 0.6 → 「6割」 */
const wari = (n: number) => `${Math.round(n * 10)}割`;
/** 到達度の混ぜ方（新しい点数 × α ＋ それまで × (1−α)） */
const mix = (prev: number, score: number) => C.emaAlpha * score + (1 - C.emaAlpha) * prev;
const zoneOf = (m: number): string => (m >= C.knownThreshold ? '既知' : m >= C.boundaryThreshold ? '境界' : '未知');

function Swatch({ zone }: { zone: MasteryZone }) {
  return <span className="zone-chip__swatch" style={{ background: zoneColorVar(zone) }} aria-hidden="true" />;
}

export function MasteryGuide() {
  // 例は設定値から計算する
  const afterReveal = mix(0, 0); // 初めて答えを見た → 0
  const sameDay = mix(afterReveal, C.afterRevealCap); // 見た当日にリセットして正解
  const retry1 = mix(afterReveal, 1);
  const retry2 = mix(retry1, 1);
  const forgot = mix(0.9, 0);
  const secPerChar = C.msPerCharBudget / 1000;

  return (
    <details className="dashboard__panel mastery-guide">
      <summary>
        <h2>到達度は何をしたら変わる？</h2>
      </summary>

      <h3>3つの領域</h3>
      <p>語ごとに到達度（0.00〜1.00）を持ち、その値で3つに分けます。まだ解いていない語は未知です。</p>
      <ul className="mastery-guide__zones">
        <li>
          <Swatch zone="known" /> <strong>既知</strong>：{f2(C.knownThreshold)} 以上
        </li>
        <li>
          <Swatch zone="boundary" /> <strong>境界</strong>：{f2(C.boundaryThreshold)} 以上 {f2(C.knownThreshold)} 未満
        </li>
        <li>
          <Swatch zone="unknown" /> <strong>未知</strong>：{f2(C.boundaryThreshold)} 未満
        </li>
      </ul>

      <h3>いつ記録されるか</h3>
      <p>
        「チェック」を押したとき・全マスを正しく埋めたとき・パズルの画面を離れたとき（戻る、ほかのページへ移る、タブを閉じる、別のアプリに切り替える）に、マスが全部埋まっている語を1回分として記録します。
        「答えを表示」を押したときは、まだ正しく埋まっていなかった語を、その場で1回分（0点）として記録します（マスが空いていても記録します。その後に答えを書き写しても、もう1回とは数えません）。
        記録はすぐにダッシュボードに反映されます。別の端末やタブで解いた分は、この画面に戻ってきたとき（ページを開き直す・タブやアプリを切り替えて戻る）に取り込みます。
        前回の記録から中身が変わっていない語は記録しません（同じ答えを何度チェックしても増えません）。
      </p>

      <h3>1回の点数</h3>
      <table className="dashboard__table mastery-guide__table">
        <thead>
          <tr>
            <th>したこと</th>
            <th>点数</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>自力で正解</td>
            <td>1.00 から始めて、下の減点を引く</td>
          </tr>
          <tr>
            <td>追加ヒントを見た</td>
            <td>−{f2(C.hintPenalty)}</td>
          </tr>
          <tr>
            <td>チェックで間違っていた（その語を埋めてチェックしたら違っていた）</td>
            <td>
              1回につき −{f2(C.mistakePenalty)}（{C.maxCountedMistakes}回まで。最大 −
              {f2(C.mistakePenalty * C.maxCountedMistakes)}）
            </td>
          </tr>
          <tr>
            <td>時間がかかった（その語に最初に入力してから、その語のマスを全部埋めるまで）</td>
            <td>
              1文字 {secPerChar} 秒（4文字なら {secPerChar * 4} 秒）を超えると減り始め、その2倍の時間で最大 −
              {f2(C.maxTimePenalty)}
            </td>
          </tr>
          <tr>
            <td>「答えを表示」で見た／間違ったまま</td>
            <td>0.00</td>
          </tr>
          <tr>
            <td>答えを見た語を、リセットして見た当日のうちに解き直して正解</td>
            <td>
              上の計算の点数。ただし {f2(C.afterRevealCap)} まで（見た直後は覚えたてなので、翌日以降の正解から普通に数えます）
            </td>
          </tr>
        </tbody>
      </table>

      <h3>到達度への反映</h3>
      <p>
        新しい点数を {wari(C.emaAlpha)}、それまでの到達度を {wari(1 - C.emaAlpha)}
        の重みで混ぜます。初めて解いた語は、その回の点数がそのまま到達度になります。1回の結果で一気には変わらず、くり返すほど確かになります。
      </p>
      <ul className="mastery-guide__examples">
        <li>
          答えを見た語（{f2(afterReveal)}・{zoneOf(afterReveal)}）を、リセットしてその日のうちに正解 → {f2(sameDay)}（
          {zoneOf(sameDay)}）
        </li>
        <li>
          答えを見た語（{f2(afterReveal)}・{zoneOf(afterReveal)}）を、後日自力で正解 → {f2(retry1)}（{zoneOf(retry1)}）→
          もう一度正解 → {f2(retry2)}（{zoneOf(retry2)}）
        </li>
        <li>
          既知だった語（0.90）で答えを見る → {f2(forgot)}（{zoneOf(forgot)}）
        </li>
      </ul>
      <p className="mastery-guide__note">
        「その日の変動」の表では、語ごとにその日の最後の解答の点数の計算（追加ヒント・チェックでの間違い・時間・上限・0点の理由）と、その解答で到達度がどう計算されたかを確かめられます。
      </p>
    </details>
  );
}
